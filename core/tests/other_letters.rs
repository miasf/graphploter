//! z でない文字の複素積分と、y の項の無い 2 階の微分方程式 (pu')' = f の厳密な解（文書 36 の RG9）。答えは手計算（コメントに式）。

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use std::f64::consts::PI;

fn close(row: &str, want: (f64, f64)) {
    let v = graph_core::equation::eval_constant_complex(row, &Params::new()).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!((v.re - want.0).hypot(v.im - want.1) < 1e-8, "{row}: {v} ≠ {want:?}");
}

#[test]
fn contours_in_any_letter() {
    let e = 1f64.exp();
    for v in ["z", "w", "u", "{zeta}"] {
        let d = v.trim_matches(['{', '}']);
        let over = |path: &str, body: &str| format!("@intset(({v}),{path}; {{d_{d}}})({body})").replace('#', v);
        close(&over("abs(#)=1", "1/ #"), (0.0, 2.0 * PI));
        close(&over("abs(#)=1", "# ^2"), (0.0, 0.0));
        // 極 ±i の留数は打ち消し合い、上の極だけを囲めば π
        close(&over("abs(#)=2", "1/(# ^2+1)"), (0.0, 0.0));
        close(&over("abs(# -i)=1", "1/(# ^2+1)"), (PI, 0.0));
        close(&over("abs(#)=2", "e^#/(# -1)"), (0.0, 2.0 * PI * e));
        close(&over("abs(#)=1", "1/(# -3)"), (0.0, 0.0));
        // 折れ線 0 → 1 → 1 + i: (1 + i)²/2 = i
        close(&format!("@intset([0,1,1+i]; {{d_{d}}})({v})"), (0.0, 1.0));
        let r = evaluate(&over("abs(#)=1", "1/ #"), &Params::new());
        assert!(matches!(r.outcome, Outcome::Found(_)) && r.latex.contains("\\pi"), "{v}: {:?} {}", r.outcome, r.latex);
    }
}

/// 特殊解の式を、点で比べる
fn solution(row: &str) -> graph_core::exact::Report {
    evaluate(row, &Params::new())
}

#[test]
fn second_order_without_the_function_itself() {
    let l2 = 2f64.ln();
    let rows: [(&str, fn(f64, f64) -> f64, &[f64]); 7] = [
        // ((1 + x)u')' = 0: u = ln(1 + x)/ln 2
        ("((1+x)u')'=0, u(0)=0, u(1)=1", |x, l| (1.0 + x).ln() / l, &[0.25, 0.7]),
        // u = x − ln(1 + x)/ln 2
        ("((1+x)u')'=1, u(0)=0, u(1)=0", |x, l| x - (1.0 + x).ln() / l, &[0.25, 0.7]),
        ("((1+x)y')'=1, y(0)=0, y(1)=0", |x, l| x - (1.0 + x).ln() / l, &[0.25, 0.7]),
        // u' = c/(1 + x²): u = 4 arctan(x)/π
        ("((1+x^(2))u')'=0, u(0)=0, u(1)=1", |x, _| 4.0 * x.atan() / PI, &[0.25, 0.7]),
        // −(eˣu')' = 1: u' = (c − x)e^(−x)、u = (x + 1 − c)e^(−x) − 1 + c、u(1) = 0 → c = (1 − 2/e)/(1 − 1/e)
        ("-(e^(x)u')'=1, u(0)=0, u(1)=0", |x, _| {
            let q = (-1f64).exp();
            let c = (1.0 - 2.0 * q) / (1.0 - q);
            (x + 1.0 - c) * (-x).exp() - 1.0 + c
        }, &[0.25, 0.7]),
        // 同じ点の初期値: (1 + x)u' = 2 → u = 2 ln(1 + x) + 3
        ("((1+x)u')'=0, u(0)=3, u'(0)=2", |x, _| 3.0 + 2.0 * (1.0 + x).ln(), &[0.25, 2.0]),
        // 前からのオイラー型
        ("(xu')'=1, u(1)=0, u(2)=0", |x, l| x - 1.0 - x.ln() / l, &[1.25, 1.7]),
    ];
    for (row, want, at) in rows {
        let r = solution(row);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: {:?}", r.outcome);
        for &x in at {
            let mut p = Params::new();
            p.insert("x".into(), num_complex::Complex64::new(x, 0.0));
            let text = r.engine.replace('x', &format!("({x})")).replace(&format!("e({x})p"), "exp");
            let v = graph_core::equation::eval_constant_with(&text, &p).unwrap_or_else(|e| panic!("{row}: {} {e}", r.engine)).0;
            assert!((v - want(x, l2)).abs() < 1e-9, "{row} x = {x}: {v} ≠ {}（{}）", want(x, l2), r.latex);
        }
    }
}

/// 係数が 0 になる所をまたぐ条件では、特殊解を言わない（一般解だけ）
#[test]
fn conditions_across_a_singular_point() {
    for row in ["((1-2x)u')'=1, u(0)=0, u(1)=0", "((x-1)(x-2)u')'=0, u(0)=0, u(3)=1", "(xu')'=1, u(-1)=0, u(1)=0"] {
        let r = solution(row);
        assert!(r.latex.is_empty() || r.latex.contains("C_1") && !r.latex.contains("一般解"), "{row}: {}", r.latex);
    }
    // 積分が知っている関数で表せないもの
    let r = solution("(e^(-x^(2))/(1+x)u')'=0, u(0)=0, u(1)=1");
    assert!(!matches!(r.outcome, Outcome::Found(_)), "{}", r.latex);
}
