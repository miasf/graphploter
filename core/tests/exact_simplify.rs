//! 簡約の探索（`core/src/exact/simplify.rs`。計画 `docs/plan-exact-core.md` の EX9 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::assume::{Assumptions, Condition, Props};
use graph_core::exact::simplify::{self, Prefer, TRANSFORMS};
use graph_core::exact::term::{add, call, mul, neg, pow, Term};
use graph_core::exact::{ball, convert_source, diff, evaluate, latex, Budget, Outcome, DEFAULT_WORK};
use graph_core::functions::Func;

fn sym(s: &str) -> Term {
    Term::Sym(s.into())
}

fn tex(t: &Term) -> String {
    latex::to_latex(t, &latex::Style::default())
}

/// 式の文字列を厳密値の道の式に（定義なし）
fn term(src: &str) -> Term {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    convert_source(src, &params).0.unwrap_or_else(|e| panic!("{src}: {e:?}")).term
}

fn budget() -> Budget {
    Budget::new(graph_core::exact::simplify_budget(DEFAULT_WORK))
}

fn simp(t: &Term, a: &Assumptions, prefer: Prefer) -> simplify::Simplified {
    simplify::simplify_full(t, a, prefer, &budget())
}

fn report(src: &str) -> graph_core::exact::Report {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    evaluate(src, &params)
}

/// 決まった種の乱数の有理数（-7〜7 の分子、1〜5 の分母）
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn rat(&mut self, positive: bool) -> Term {
        let n = if positive { 1 + (self.next() % 7) as i64 } else { (self.next() % 15) as i64 - 7 };
        let d = 1 + self.next() % 5;
        Term::rat(n, d)
    }
}

/// 2 つの式が、乱数の点（両方が計算できる点）で同じ値。確かめられた点の数を返す
fn same_at_random_points(t: &Term, u: &Term, vars: &[&str], seed: u64, positive: bool) -> usize {
    let mut rng = Lcg(seed);
    let mut ok = 0;
    for _ in 0..12 {
        let (mut x, mut y) = (t.clone(), u.clone());
        let mut defined = true;
        for v in vars {
            let r = rng.rat(positive);
            match (diff::subst_checked(&x, v, &r), diff::subst_checked(&y, v, &r)) {
                (Ok(p), Ok(q)) => {
                    x = p;
                    y = q;
                }
                _ => defined = false,
            }
        }
        if !defined || x.has_division_by_zero() || y.has_division_by_zero() {
            continue;
        }
        let (Ok(bx), Ok(by)) = (ball::value(&x, 128), ball::value(&y, 128)) else { continue };
        let d = ball::add(&bx, &ball::neg(&by));
        assert!(d.contains_zero(), "{} と {} の値が違う（{:?} と {:?}）", tex(t), tex(u), bx.to_f64(), by.to_f64());
        ok += 1;
    }
    ok
}

#[test]
fn cancels_with_a_condition() {
    // (x² − 1)/(x − 1) = x + 1（x ≠ 1 のとき）
    let t = term("(x^2-1)/(x-1)");
    let s = simp(&t, &Assumptions::new().with("x", Props::REAL), Prefer::Any);
    assert!(s.changed);
    assert_eq!(tex(&s.term), "x+1");
    assert_eq!(s.conditions, vec![Condition::Ne(sym("x"), Term::int(1))]);
    // 画面の道（式の行）: 答えの後に条件
    let r = report("y=(x^2-1)/(x-1)");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, "x+1\\quad\\text{（}x\\ne 1\\text{ のとき）}");
    assert_eq!(r.input_latex, "y=x+1");
    assert_eq!(r.conditions.len(), 1);
}

#[test]
fn condition_is_dropped_when_the_factor_never_vanishes() {
    // (x⁴ − 1)/(x² + 1) = x² − 1（x が実数なら x² + 1 ≠ 0 は言わなくてよい）
    let t = term("(x^4-1)/(x^2+1)");
    let s = simp(&t, &Assumptions::new().with("x", Props::REAL), Prefer::Any);
    assert_eq!(tex(&s.term), "x^{2}-1");
    assert!(s.conditions.is_empty(), "{:?}", s.conditions);
}

#[test]
fn pythagorean_identity() {
    // 正規化していない sin²x + cos²x も、作り直して 1
    let x = sym("x");
    let raw = Term::Add(vec![Term::Pow(Box::new(Term::Fn(Func::Sin, vec![x.clone()])), Box::new(Term::int(2))), Term::Pow(Box::new(Term::Fn(Func::Cos, vec![x])), Box::new(Term::int(2)))]);
    let s = simp(&raw, &Assumptions::new(), Prefer::Any);
    assert_eq!(s.term, Term::one());
    assert_eq!(tex(&simplify::simplify(&term("sin(x)^2+cos(x)^2"), &Assumptions::new(), Prefer::Any, &budget())), "1");
}

#[test]
fn adds_fractions() {
    // 1/x + 1/(x + 1) = (2x + 1)/(x(x + 1))
    let t = term("1/x+1/(x+1)");
    let s = simp(&t, &Assumptions::new(), Prefer::Any);
    assert_eq!(tex(&s.term), "\\frac{2x+1}{x\\left(x+1\\right)}");
    assert!(s.conditions.is_empty());
    assert!(same_at_random_points(&t, &s.term, &["x"], 1, false) >= 8);
}

#[test]
fn combines_logarithms() {
    // ln 2 + ln 3 = ln 6
    let r = report("ln(2)+ln(3)");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, "\\ln 6");
    assert!((r.approx.unwrap().0 - 6f64.ln()).abs() < 1e-14);
    assert_eq!(r.engine, "ln(6)");
    // 差は商に、同じ係数の負の項は 1 つに
    assert_eq!(report("ln(3)-ln(2)").latex, "\\ln\\left(\\frac{3}{2}\\right)");
    assert_eq!(report("-ln(2)-ln(5)").latex, "-\\ln 10");
    // 係数の違う対数はまとめない（2ln 2 − 1、2ln|x − 2| − ln|x − 1| のまま）
    assert_eq!(report("2ln(2)-1").latex, "2\\ln 2-1");
    let t = term("2ln(abs(x-2))-ln(abs(x-1))");
    assert!(!simp(&t, &Assumptions::new(), Prefer::Any).changed);
    // 真数の符号が分からなければまとめない。正と分かればまとめる
    let t = term("ln(x)+ln(y)");
    assert!(!simp(&t, &Assumptions::new(), Prefer::Any).changed);
    let pos = Assumptions::new().with("x", Props::POSITIVE).with("y", Props::POSITIVE);
    assert_eq!(tex(&simp(&t, &pos, Prefer::Any).term), "\\ln\\left(xy\\right)");
    // 絶対値どうしはいつもまとめてよい: ½ln|x − 1| − ½ln|x + 1| = ½ln|(x − 1)/(x + 1)|
    let t = term("ln(abs(x-1))/2-ln(abs(x+1))/2");
    let s = simp(&t, &Assumptions::new(), Prefer::Any);
    assert_eq!(tex(&s.term), "\\frac{1}{2}\\ln\\left|\\frac{x-1}{x+1}\\right|");
    assert!(same_at_random_points(&t, &s.term, &["x"], 2, false) >= 8);
}

#[test]
fn rationalizes_radicals() {
    // (√6 + √2)/√2 = √3 + 1
    let r = report("(sqrt(6)+sqrt(2))/sqrt(2)");
    assert!(matches!(r.outcome, Outcome::Found(_)));
    assert_eq!(r.latex, "1+\\sqrt{3}");
    let s = simp(&term("(sqrt(6)+sqrt(2))/sqrt(2)"), &Assumptions::new(), Prefer::Any);
    assert_eq!(tex(&s.term), "1+\\sqrt{3}");
}

#[test]
fn double_angle_only_reduces() {
    // 2 sin x cos x = sin 2x、cos²x − sin²x = cos 2x。sin 2x を 2 sin x cos x にはしない
    assert_eq!(tex(&simplify::simplify(&term("2sin(x)cos(x)"), &Assumptions::new(), Prefer::Any, &budget())), "\\sin 2x");
    assert_eq!(tex(&simplify::simplify(&term("cos(x)^2-sin(x)^2"), &Assumptions::new(), Prefer::Any, &budget())), "\\cos 2x");
    assert!(!simp(&term("sin(2x)"), &Assumptions::new(), Prefer::Any).changed);
    // 数の答えも: 2 sin 1 cos 1 − sin 2 = 0（前は推定で 0）
    let r = report("2sin(1)cos(1)-sin(2)");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, "0");
}

#[test]
fn prefer_changes_the_shape() {
    let a = Assumptions::new();
    assert_eq!(tex(&simplify::simplify(&term("(x+1)^2"), &a, Prefer::Expanded, &budget())), "x^{2}+2x+1");
    assert_eq!(tex(&simplify::simplify(&term("x^2+2x+1"), &a, Prefer::Factored, &budget())), "\\left(x+1\\right)^{2}");
    assert_eq!(tex(&simplify::simplify(&term("(2x+1)/(x(x+1))"), &a, Prefer::PartialFractions, &budget())), "\\frac{1}{x}+\\frac{1}{x+1}");
    // 希望が無ければ短い方（(x + 1)² はそのまま）
    assert!(!simp(&term("(x+1)^2"), &a, Prefer::Any).changed);
}

#[test]
fn keeps_good_forms() {
    // もう 2.6 の形の答えは変えない（簡約で正しい形が崩れない）
    let a = Assumptions::new();
    for src in ["x^3/3", "x ln(x)-x", "(x^2-2x+2)e^x", "x/2+sin(2x)/4", "e/2-1/(2e)", "pi^2/6", "2ln(abs(x-2))-ln(abs(x-1))", "x sqrt(1-x^2)/2+asin(x)/2", "(x^2+1)^(3/2)/3", "x atan(x)-ln(x^2+1)/2"] {
        let t = term(src);
        let s = simp(&t, &a, Prefer::Any);
        assert!(!s.changed, "{src}: {} → {}", tex(&t), tex(&s.term));
    }
}

#[test]
fn each_transform_keeps_the_value() {
    // 変形ごとに、乱数の点で値が同じ（約分で消えた点は、両方が計算できる点だけで比べる）
    let pos = Assumptions::new().with("x", Props::POSITIVE).with("y", Props::POSITIVE);
    let exprs = [
        "(x^2-1)/(x-1)",
        "1/x+1/(x+1)",
        "1/(x^2-1)",
        "x/(x^2-3x+2)",
        "(x^3-x)/(x^2+2x+1)",
        "(x+1)^3-x^3",
        "x^4-1",
        "x^2+2x+1",
        "(x+y)^2-(x-y)^2",
        "1/x-1/y",
        "2sin(x)cos(x)+cos(x)^2-sin(x)^2",
        "3sin(x+1)cos(x+1)",
        "ln(x)+ln(y)",
        "ln(x y^2)",
        "ln(abs(x-1))-ln(abs(x+1))",
        "ln(2)+ln(3)-ln(5)",
        "sqrt(x^2)",
        "1/(1+sqrt(2))+x",
        "sqrt(3+2sqrt(2))x",
        "(x^2+x)/(x^2-x)",
    ];
    // 正規化していない式（正規化の作り直し・根号の変形は、正規化済みの式では何もしないので）
    let sqrt2 = Term::Pow(Box::new(Term::int(2)), Box::new(Term::rat(1, 2)));
    let raw = [
        ("raw 1/(1+√2)", Term::Pow(Box::new(Term::Add(vec![sqrt2.clone(), Term::int(1)])), Box::new(Term::int(-1)))),
        ("raw √(3+2√2)", Term::Pow(Box::new(Term::Add(vec![Term::Mul(vec![Term::int(2), sqrt2.clone()]), Term::int(3)])), Box::new(Term::rat(1, 2)))),
        ("raw x·x", Term::Mul(vec![sym("x"), sym("x")])),
    ];
    let mut cases: Vec<(String, Term)> = exprs.iter().map(|s| (s.to_string(), term(s))).collect();
    cases.extend(raw.into_iter().map(|(s, t)| (s.to_string(), t)));
    let mut applied = std::collections::BTreeMap::<&str, usize>::new();
    for (k, (src, t)) in cases.iter().enumerate() {
        let src = src.as_str();
        let mut vars = Vec::new();
        for v in ["x", "y"] {
            if src.contains(v) {
                vars.push(v);
            }
        }
        // 対数の式は、文字を正として変形し、正の点で比べる（ln(xy) = ln x + ln y は正のときだけ）
        let positive = src.contains("ln(x");
        let a = if positive {
            pos.clone()
        } else if src.starts_with("sqrt(x") {
            Assumptions::new().with("x", Props::REAL)
        } else {
            Assumptions::new()
        };
        for name in TRANSFORMS {
            let Some(u) = simplify::transform(name, t, &a) else { continue };
            *applied.entry(name).or_default() += 1;
            let n = same_at_random_points(t, &u, &vars, 7 + k as u64, positive);
            assert!(vars.is_empty() || n >= 4, "{name}: {src} → {} の確かめられた点が {n}", tex(&u));
            if vars.is_empty() {
                let d = add(vec![t.clone(), neg(u.clone())]);
                assert_eq!(ball::is_zero(&d, &mut Vec::new()), Some(true), "{name}: {src} → {}", tex(&u));
            }
        }
    }
    // どの変形も、どこかで 1 回は当たった
    for name in TRANSFORMS {
        assert!(applied.get(name).copied().unwrap_or(0) > 0, "{name} が一度も当たらない: {applied:?}");
    }
}

#[test]
fn rejects_value_changing_candidates() {
    // 確かめ（same_value）は、値の違う式を通さない
    let a = Assumptions::new().with("x", Props::REAL);
    let x = sym("x");
    assert!(!simplify::same_value(&pow(pow(x.clone(), Term::int(2)), Term::rat(1, 2)), &x, &a));
    assert!(simplify::same_value(&mul(vec![Term::int(2), call(Func::Sin, vec![x.clone()]), call(Func::Cos, vec![x.clone()])]), &call(Func::Sin, vec![mul(vec![Term::int(2), x.clone()])]), &a));
    assert!(!simplify::same_value(&call(Func::Ln, vec![Term::int(6)]), &call(Func::Ln, vec![Term::int(5)]), &a));
}

#[test]
fn simplify_stays_within_its_budget() {
    // 1 問の簡約の手間が予算の 30% 以内（予算を使い切っても止まる）。時間も測って出す
    let a = Assumptions::new().with("x", Props::REAL);
    let mut worst = 0u64;
    let mut slowest = 0f64;
    for src in ["(x^2-1)/(x-1)", "1/x+1/(x+1)", "ln(abs(x-1))/2-ln(abs(x+1))/2", "(x^6-1)/(x^4-1)+1/(x^2+x+1)", "((x+1)^8-(x-1)^8)/x", "1/(x-1)+1/(x-2)+1/(x-3)+1/(x-4)+1/(x-5)"] {
        let t = term(src);
        let t0 = std::time::Instant::now();
        let s = simp(&t, &a, Prefer::Any);
        let dt = t0.elapsed().as_secs_f64();
        println!("{src}: {} 仕事 {} 時間 {:.2} ms", tex(&s.term), s.work, dt * 1e3);
        worst = worst.max(s.work);
        slowest = slowest.max(dt);
    }
    assert!(worst <= graph_core::exact::simplify_budget(DEFAULT_WORK), "仕事 {worst}");
    // 小さな予算でも止まって、元の式か、確かめた式を返す
    let t = term("((x+1)^8-(x-1)^8)/x");
    let s = simplify::simplify_full(&t, &a, Prefer::Any, &Budget::new(50));
    assert!(!s.changed || simplify::same_value(&t, &s.term, &a));
    println!("一番遅い 1 問: {:.2} ms", slowest * 1e3);
}
