//! 値があふれる点・値が限りなく大きくなる点のある範囲の、最大・最小・上限。
//! あふれた点を捨てて残りで選ぶと、$\max_{[-10,10]}\lvert x^{500}\rvert$ が $10^{308}$ ほどの有限の数、
//! $x^n\rightrightarrows0$ が「成り立つ」になっていた

#[path = "common/view.rs"]
mod view;
use view::Sheet;

#[test]
fn no_finite_value_when_samples_overflow() {
    for row in [
        "@max(x,-10,10) abs(x^500)",
        "@min(x,-10,10) x^501",
        "@max(x,0,1000) e^x",
        "@max(x,0,1000) x^400e^(-x)",
        "@max(x,-1,1) 1/abs(x)",
        "@max(x,-1,1) 1/x^2",
        "@min(x,0,1) ln(x)",
        "@sup(x∈[-10,10]) abs(x^500)",
    ] {
        let err = Sheet::new(&[row]).set("line", true).error(0);
        assert!(err.contains("計算できない所があります"), "{row}: {err}");
    }
}

/// 有限で大きい最大は、今までどおり
#[test]
fn large_finite_maxima_stay() {
    for (row, value) in [
        ("@max(x,-1,1) 10^13cos(x)", 1e13),
        ("@max(x,-1,1) 1/(x^2+10^(-20))", 1e20),
        ("@max(x,0,100) e^x", 100f64.exp()),
        ("@max(x,0,30) x^10e^(-x)", 1e10 * (-10f64).exp()),
        ("@max(x,0,1) sin(x)/x", 1.0),
        ("@max(x,-10,10) x^2", 100.0),
    ] {
        let got = Sheet::new(&[&format!("y={row}")]).graph(0, &[0.0])[0];
        assert!((got - value).abs() <= 1e-9 * value, "{row}: {got}");
    }
}

#[test]
fn uniform_convergence_is_not_claimed_from_overflow() {
    for (rule, truth) in [("x^n", "偽"), ("e^(n x)", "偽"), ("x/n", "真")] {
        let kind = Sheet::new(&[&format!("f_(n)(x)={rule}"), "@unif((f_(n)),(0))"]).set("line", true).kind(1);
        assert!(kind.contains(&format!("（{truth}）")), "{rule}: {kind}");
    }
}

/// 計算が時間で途中になっても、「決められません」で終わらない（続きを描くと、答えが出る）
#[test]
fn an_unfinished_slice_is_not_an_answer() {
    let sheet = Sheet::new(&["f_(n)(x)=x^n", "@unif((f_(n)),(0))"]).set("line", true);
    let mut told = Vec::new();
    for _ in 0..60 {
        let kind = graph_core::timing::with_test_clock(5.0, || sheet.read(1)).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"));
        assert!(!kind.contains("決められません"), "{kind}");
        let done = kind.contains("（偽）");
        told.push(kind);
        if done {
            break;
        }
    }
    assert!(told.last().is_some_and(|k| k.contains("（偽）")), "{told:?}");
}
