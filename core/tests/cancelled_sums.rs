//! 打ち消し合う和を関数にして値を入れたとき、f64 の丸めの残りを答えにしない
#[path = "common/sets.rs"]
mod sets;

const G: &str = "g(x)=@sum(k,0,n)((-1)^k*nCr(n,k)*x^k)";

fn exact(def: &str, n: f64, row: &str) -> String {
    let r = graph_core::exact_eval(row, def, "n", &[n, 0.0], "", 0.0);
    assert!(!r.latex().is_empty(), "{def} n={n} {row}: {}", r.reason());
    r.latex()
}

#[test]
fn a_cancelling_sum_as_a_function_has_its_exact_value() {
    for n in [8.0, 40.0, 56.0, 70.0, 80.0, 100.0] {
        assert_eq!(exact(G, n, "g(1)"), "0", "n = {n}");
        assert_eq!(exact(G, n, "g(2)"), "1", "n = {n}");
        // 0 でない値も
        assert_eq!(exact(G, n, "g(0)"), "1", "n = {n}");
        assert_eq!(exact(G, n, "g(3)"), exact("a=1", n, "2^n"), "n = {n}");
    }
    assert_eq!(exact(G, 7.0, "g(2)"), "-1");
    assert_eq!(exact(G, 40.0, "g(0.9)"), format!("0.{}1", "0".repeat(39)));
    assert_eq!(exact(G, 70.0, "g(1/2)"), exact("a=1", 70.0, "2^(-70)"));
}

#[test]
fn the_value_of_the_row_is_not_the_rounding_left_over() {
    // 値の行（厳密値を出さない設定でも出る数）
    for n in [40.0, 56.0, 70.0, 100.0] {
        let at = |row: &str| sets::Sets::new().def(G).slider("n", n).mesh(row).values();
        assert_eq!(at("g(1)")[5], 0.0, "n = {n}");
        let (v, want) = (at("g(1/2)")[5], 2f64.powf(-n));
        assert!((v - want).abs() <= 1e-12 * want, "n = {n}: {v:e} / {want:e}");
    }
}

#[test]
fn a_curve_that_lost_its_digits_is_not_drawn_silently() {
    // 見えている所の丸めが画面より大きい（x = 1 のそばで 10¹⁴）: 項の数が多くても、黙って描かない
    for (n, drawn) in [(8.0, true), (30.0, true), (70.0, false), (100.0, false)] {
        let r = sets::Sets::new().def(G).slider("n", n).read("y=g(x)");
        assert_eq!(r.is_ok(), drawn, "n = {n}: {r:?}");
    }
    // 項が多いだけで打ち消さない和は、今までどおり
    sets::Sets::new().def("h(x)=@sum(k,0,100)(x^k/k!)").read("y=h(x)").unwrap();
}

#[test]
fn a_claim_about_a_cancelling_sum_is_judged_with_fractions() {
    let say = |n: f64, row: &str| sets::Sets::new().def(G).slider("n", n).read(row).unwrap_or_else(|e| e);
    for n in [8.0, 40.0, 70.0, 100.0] {
        for (yes, no) in [("g(1/2)=2^(-n)", "g(1/2)=0"), ("g(1)=0", "g(1)=2^(-n)"), ("g(1/2)>0", "g(1/2)<0"), ("g(3)=2^n", "g(3)=2^n+1"), ("2^(-n)>0", "2^(-n)=0"), ("2^(-n)≠0", "2^(-n)≤0")] {
            let (t, f) = (say(n, yes), say(n, no));
            assert!(t.contains("（真）"), "n = {n} {yes}: {t}");
            assert!(f.contains("（偽）"), "n = {n} {no}: {f}");
        }
    }
}
