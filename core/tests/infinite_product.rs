//! ∞ までの Π（数値と厳密値）と、座標の入る Σ の打ち切り（計画 `docs/plan-exact-areas.md` の LM5 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

fn exact(src: &str) -> (Outcome, String) {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    (r.outcome, r.latex)
}

fn latex(src: &str) -> String {
    match exact(src) {
        (Outcome::Found(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

fn value(src: &str) -> Result<f64, String> {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    graph_core::equation::eval_constant(src)
}

#[test]
fn wallis_product() {
    // 数値: π/2 と 10⁻¹⁰ 以内（項 − 1 = 1/(4k² − 1) を厳密値の道で作り、ln(1 + h) で足す）
    let v = value("@prod(k,1,∞) (4k^2/(4k^2-1))").unwrap();
    assert!((v - std::f64::consts::FRAC_PI_2).abs() < 1e-10, "{v}");
    // 厳密値
    assert_eq!(latex("@prod(k,1,∞) (4k^2/(4k^2-1))"), r"\frac{\pi}{2}");
    assert_eq!(latex("@prod(k,1,∞) ((2k)^2/((2k-1)(2k+1)))"), r"\frac{\pi}{2}");
}

#[test]
fn telescoping_products() {
    for src in ["@prod(k,1,∞) (1-1/(k+1)^2)", "@prod(k,2,∞) (1-1/k^2)"] {
        let v = value(src).unwrap();
        assert!((v - 0.5).abs() < 1e-10, "{src}: {v}");
        assert_eq!(latex(src), r"\frac{1}{2}", "{src}");
    }
    let v = value("@prod(k,2,∞) ((k^3-1)/(k^3+1))").unwrap();
    assert!((v - 2.0 / 3.0).abs() < 1e-10, "{v}");
    // ガンマの値の表に無い引数でも、差が整数の組は有理数に: Π_{k≥1} (k + 1/3)(k + 5/3)/((k + 2/3)(k + 4/3)) = Γ(5/3)Γ(7/3)/(Γ(4/3)Γ(8/3))
    // = (2/3)·Γ(2/3)·(4/3)(1/3)Γ(1/3) / ((1/3)Γ(1/3)·(5/3)(2/3)Γ(2/3)) = 4/5
    assert_eq!(latex("@prod(k,1,∞) ((k+1/3)(k+5/3)/((k+2/3)(k+4/3)))"), r"\frac{4}{5}");
    // 既約な 2 次の因数も、ずらすと重なれば消える: (k³ − 1)/(k³ + 1) の k² + k + 1 と k² − k + 1 = (k − 1)² + (k − 1) + 1
    assert_eq!(latex("@prod(k,2,∞) ((k^3-1)/(k^3+1))"), r"\frac{2}{3}");
    // 相補の公式 Γ(x)Γ(1 − x) = π/sin πx: Π(1 − 1/(9k²)) = sin(π/3)/(π/3)
    assert_eq!(latex("@prod(k,1,∞) (1-1/(9k^2))"), r"\frac{3\sqrt{3}}{2\pi}");
    // 消えない 2 次の因数（Π(1 + 1/k²) = sinh π / π）は根の組の相補の公式で（文書 19 の EL13。下の second_degree_factors）
    assert_eq!(latex("@prod(k,1,∞) (1+1/k^2)"), r"\frac{\sinh\left(\pi\right)}{\pi}");
    let v = value("@prod(k,1,∞) (1+1/k^2)").unwrap();
    assert!((v - std::f64::consts::PI.sinh() / std::f64::consts::PI).abs() < 1e-12, "{v}");
}

/// 厳密値と数値の両方（`exact::evaluate` は数値の道と照らし合わせてから出す）
fn both(src: &str, want_latex: &str, want: f64) {
    assert_eq!(latex(src), want_latex, "{src}");
    let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((v - want).abs() < 1e-12 * want.abs().max(1.0), "{src}: {v}（正解 {want}）");
}

#[test]
fn second_degree_factors() {
    // 文書 19 の EL13（D25 の 1）: 既約な 2 次の因数 (k + h)² − Q を根の組 Γ(n + δ)Γ(n − δ) にして相補の公式へ。正解は mpmath
    // Q < 0（根が複素数）は sinh・cosh: Γ(1 + i)Γ(1 − i) = π/sinh π
    both("@prod(k,1,∞) (1+1/k^3)", r"\frac{\cosh\left(\frac{\sqrt{3}\pi}{2}\right)}{\pi}", 2.428189792098870);
    both("@prod(k,1,∞) (1+1/(4k^2))", r"\frac{2\sinh\left(\frac{\pi}{2}\right)}{\pi}", 1.465052383336635);
    both("@prod(k,1,∞) ((k^2+1)/(k^2+4))", r"\frac{2\sinh\left(\pi\right)}{\sinh\left(2\pi\right)}", 0.08626673833405441);
    // 半整数の中心（k² + k + 1 = (k + 1/2)² + 3/4）は π/cosh
    both("@prod(k,0,∞) (1+1/(k^2+k+1))", r"\frac{\cosh\left(\frac{\sqrt{7}\pi}{2}\right)}{\cosh\left(\frac{\sqrt{3}\pi}{2}\right)}", 4.183544651403315);
    // Q > 0（根が無理数）は sin
    both("@prod(k,2,∞) (1-2/k^2)", r"-\frac{\sqrt{2}\sin\left(\sqrt{2}\pi\right)}{2\pi}", 0.21695429437747637);
    // 下端が中心より下（ずらしは割り算の側）
    let v = 9.368765849148098;
    let src = "@prod(k,-2,∞) (1+1/(k^2+1))";
    assert!(matches!(exact(src).0, Outcome::Found(_)), "{:?}", exact(src).0);
    assert!((value(src).unwrap() - v).abs() < 1e-11);
    let src = "@prod(k,-2,∞) (1+1/(k^2+k+1))";
    assert!(matches!(exact(src).0, Outcome::Found(_)), "{:?}", exact(src).0);
    assert!((value(src).unwrap() - 11.15611907040884).abs() < 1e-11);
    // 根の組が相補の形にならない（k の係数が整数でない）・3 次以上の既約な因数は、今のまま見つからない
    assert!(matches!(exact("@prod(k,1,∞) (1+1/(k^2+k/2+1))").0, Outcome::NotFound(_)));
    assert!(matches!(exact("@prod(k,1,∞) (1+1/k^4)").0, Outcome::NotFound(_)));
}

#[test]
fn parameter_in_the_product() {
    // 文書 19 の EL13（D25 の 2）: 文字 c の入る Π_{k≥a}(1 − c²/(k + β)²)。スライダーの行は値が入るので上の道で、
    // 文字のまま残るのは極限・座標の中（照らし合わせの相手は EL11 の後）。ここは厳密値の道を直接呼ぶ
    use graph_core::exact::num::Int;
    use graph_core::exact::term::{add, mul, pow, Term};
    let c = Term::Sym("c".into());
    let k = || Term::Sym("k".into());
    let st = graph_core::exact::latex::Style { decimal: false, input: false };
    let form = |shift: Term| add(vec![Term::one(), mul(vec![Term::int(-1), pow(c.clone(), Term::int(2)), pow(add(vec![k(), shift]), Term::int(-2))])]);
    let t = graph_core::exact::infinite_prod::infinite_prod(&form(Term::zero()), "k", &Int::from(1)).unwrap();
    assert_eq!(graph_core::exact::latex::to_latex(&t, &st), r"\frac{\sin\left(\pi c\right)}{\pi c}");
    // β = 1/2 は cos
    let t = graph_core::exact::infinite_prod::infinite_prod(&form(Term::rat(1, 2)), "k", &Int::from(0)).unwrap();
    assert_eq!(graph_core::exact::latex::to_latex(&t, &st), r"\cos\left(\pi c\right)");
    // 下端 2: sin(πc)/(πc(1 − c²))
    let t = graph_core::exact::infinite_prod::infinite_prod(&form(Term::zero()), "k", &Int::from(2)).unwrap();
    let v = graph_core::exact::ball::value(&graph_core::exact::diff::subst(&t, "c", &Term::rat(37, 100)), 64).unwrap().to_f64();
    assert!((v.0 - 0.9147741185798378).abs() < 1e-14 && v.1 == 0.0, "{v:?}");
    // 分母が 0 になる k（β = −1 で k = 1）
    assert!(graph_core::exact::infinite_prod::infinite_prod(&form(Term::int(-1)), "k", &Int::from(1)).is_err());
    // スライダー a = 0.37: Γ(1 + a)Γ(1 − a) の相補の公式で sin
    let params: Params = [("a".to_string(), num_complex::Complex64::new(0.37, 0.0))].into_iter().collect();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate("@prod(k,1,∞) (1-a^2/k^2)", &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"\frac{100\sin\left(\frac{63\pi}{100}\right)}{37\pi}");
    assert!((r.approx.unwrap().0 - 0.7895415417462580).abs() < 1e-14);
}

#[test]
fn exponent_forms_and_halving() {
    // 文書 19 の EL13（D25 の 3・4）
    // 指数の形 Π c^{f(k)} = c^{Σf(k)}
    assert_eq!(latex("@prod(k,1,∞) e^(1/k^3)"), r"e^{\zeta(3)}");
    assert_eq!(latex("@prod(k,1,∞) (1+1/k^2)e^(1/k^2)"), r"\frac{e^{\frac{\pi^{2}}{6}}\sinh\left(\pi\right)}{\pi}");
    // 指数の和が発散すれば積も発散。ほかの因子と組で別々に発散するもの（Π(1 + 1/k)e^{−1/k} = e^{−γ}）は見つからない
    assert!(matches!(exact("@prod(k,1,∞) 2^(1/k)").0, Outcome::NotExist(_)));
    assert!(matches!(exact("@prod(k,1,∞) (1+1/k)e^(-1/k)").0, Outcome::NotFound(_)));
    // 2 倍の打ち消し: Π_{k≥a} cos(c/2^k) = sin(c/2^{a−1})/(c/2^{a−1})、Π_{k≥a}(1 + y^{2^k}) = 1/(1 − y^{2^a})
    assert_eq!(latex("@prod(k,1,∞) cos(1/2^k)"), r"\sin 1");
    both("@prod(k,3,∞) cos(pi/2^k)", r"\frac{2\sqrt{2}}{\pi}", 0.9003163161571061);
    both("@prod(k,1,∞) (1+(1/3)^(2^k))", r"\frac{9}{8}", 1.125);
    both("@prod(k,0,∞) (1+(-1/2)^(2^k))", r"\frac{2}{3}", 2.0 / 3.0);
    // 閉じた形の無い積は見つからないまま
    assert!(matches!(exact("@prod(k,1,∞) (1-2^(-k))").0, Outcome::NotFound(_)));
}

#[test]
fn divergent_products() {
    // 項が 1 + 1/k: 対数の和が発散する
    let e = value("@prod(k,1,∞) (1+1/k)").unwrap_err();
    assert!(e.contains("発散"), "{e}");
    assert!(matches!(exact("@prod(k,1,∞) (1+1/k)").0, Outcome::NotExist(_)));
    // 項が 1 に近づかない
    let e = value("@prod(k,1,∞) (1/2)").unwrap_err();
    assert!(e.contains("1 に近づかない"), "{e}");
    assert!(matches!(exact("@prod(k,1,∞) ((k+1)/(2k))").0, Outcome::NotExist(_)));
    // 0 に発散する（1 − 1/k、k ≥ 2）: 値は 0
    assert_eq!(value("@prod(k,2,∞) (1-1/k)").unwrap(), 0.0);
    assert!(matches!(exact("@prod(k,2,∞) (1-1/k)").0, Outcome::NotExist(_)));
    // 項が 0 になる k がある: 0
    assert_eq!(value("@prod(k,1,∞) (1-1/k^2)").unwrap(), 0.0);
    assert_eq!(latex("@prod(k,1,∞) (1-1/k^2)"), "0");
}

#[test]
fn signs_and_other_terms() {
    // k = 0 の項だけが負（−3）: Π_{k≥0} (k − 1/2)(k + 3/2)/(k + 1/2)² = Γ(1/2)²/(Γ(−1/2)Γ(3/2)) = π/(−2√π · √π/2) = −1
    let v = value("@prod(k,0,∞) ((k-1/2)(k+3/2)/(k+1/2)^2)").unwrap();
    assert!((v + 1.0).abs() < 1e-10, "{v}");
    assert_eq!(latex("@prod(k,0,∞) ((k-1/2)(k+3/2)/(k+1/2)^2)"), "-1");
    // 有理関数でない項（数値だけ）: Π (1 + 1/2^k) は 1 + h の形（k ≥ 1024 で 2^k があふれる前に積は決まる）
    let v = value("@prod(k,1,∞) (1+1/2^k)").unwrap();
    assert!((v - 2.384231029031371).abs() < 1e-12, "{v}");
    // 項 − 1 の式が作れない cos(1/k): 部分和の外挿（和公式の ∫ は大きな x で項が 1 に丸まって定まらない）
    let v = value("@prod(k,1,∞) cos(1/k)").unwrap();
    assert!((v - 0.388536153335).abs() < 1e-10, "{v}");
    // 有限の Π は今までどおり
    assert_eq!(value("@prod(k,1,5) k").unwrap(), 120.0);
}

/// Σ xᵏ/k! を x ∈ [−20, 20] で描く: e^x と相対 10⁻⁹ 以内（x ≥ 0）。x < 0 は交代級数の打ち消し合いで、f64 の和は
/// 10⁻¹⁶·e^{|x|} ほどの誤差を持つので（x = −20 で e^x = 2·10⁻⁹ に 5·10⁻⁸）、表示範囲の大きさ e²⁰ に対して 10⁻⁹ 以内を確かめる
#[test]
fn exponential_series_on_wide_view() {
    graph_core::mesh::set_fixed_timing(true);
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    expand::set_view_x(-20.0, 20.0);
    expand::set_view_box([-20.0, 20.0, -20.0, 20.0, -20.0, 20.0]);
    let e = graph_core::parser::parse("@sum(k,0,∞) x^k/k!").unwrap();
    let s = expand::expand(&e, &params).unwrap();
    let prog = graph_core::eval::Program::compile_with(&s, &["x"], &params).unwrap();
    let xs: Vec<f64> = (0..=400).map(|i| -20.0 + 0.1 * i as f64).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs], &mut out);
    let scale = 20f64.exp();
    for (x, v) in xs.iter().zip(&out) {
        let want = x.exp();
        let err = (v.re - want).abs();
        if *x >= 0.0 {
            assert!(err <= 1e-9 * want, "x = {x}: {} と {want}", v.re);
        }
        assert!(err <= 1e-9 * scale, "x = {x}: {} と {want}", v.re);
    }
    let notes = expand::notes().join(" ");
    assert!(notes.contains("までの和") && notes.contains("表示範囲の外では、まだ収束していないかもしれません"), "{notes}");
    expand::set_view_box([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0]);
}

// ---- 文書 19 の EL10 で直した不具合（GitHub の issue の番号つき。2026-12-16） ----

/// 条件収束する交代の積を「Π が ∞ に発散します」と言う（文書 19 の 1.4 で見つけた。2026-12-15）。
/// $\prod_{k\ge1}\left(1+\frac{(-1)^{k+1}}{k}\right) = 1$（部分積は 2, 1, 4/3, 1, …）、$\prod_{k\ge1}\left(1+\frac{(-1)^{k+1}}{2k-1}\right) = \sqrt2$（Wolfram）。
/// 項の対数の和の加速が決まらず、発散の判定で見る遠くの 3 点 $k = a + 2^{14}, a + 2^{17}, a + 2^{20}$ が全部同じ偶奇なので、対数が全部正に見える
#[test]
fn alternating_conditionally_convergent_products() {
    for (src, want) in [
        ("@prod(k,1,∞) (1+(((-1)^(k+1))/(k)))", 1.0),
        ("@prod(k,1,∞) (1+(((-1)^(k+1))/(2k-1)))", std::f64::consts::SQRT_2),
        ("@prod(k,2,∞) (1+(-1)^k/k)", 1.0),
    ] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-10, "{src}: {v}（正解 {want}）");
    }
}

/// f64 で項が 1 に丸まると、項が 1 に近づくと見て、途中までの積を値にする（文書 19 の 1.4 で見つけた。2026-12-15）。
/// $(1+2^{-k})^{2^k} \to e$ なので積は発散する（Wolfram）が、$k \ge 53$ で $1 + 2^{-k}$ が 1 に丸まり、2.53×10²² を出す
#[test]
fn terms_rounding_to_one_do_not_converge() {
    let src = "@prod(k,1,∞) (1+2^(-k))^(2^(k))";
    match value(src) {
        Ok(v) => panic!("{src}: 値 {v} を出した（項が e に近づくので発散）"),
        Err(e) => assert!(e.contains("1 に近づかない"), "{src}: {e}"),
    }
}

/// 項を計算してから対数を取るので、$e^{1/k^2}$ の対数 $\frac{1}{k^2}$ が大きな $k$ で下の桁を失い、「Π が収束しないようです」になる
/// （文書 19 の 1.4 で見つけた。2026-12-15）。$\prod_{k\ge1} e^{1/k^2} = e^{\pi^2/6}$、$\prod_{k\ge1} k^{1/k^2} = e^{-\zeta'(2)}$（Wolfram）
#[test]
fn products_of_exponential_terms() {
    for (src, want) in [
        ("@prod(k,1,∞) e^(1/k^(2))", 5.180668317897116),
        ("@prod(k,1,∞) k^(1/k^(2))", 2.553712682748209),
    ] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-10 * want, "{src}: {v}（正解 {want}）");
    }
}

/// 比べ: 同じ値を対数の和で書いた Σ は今も出る（$\sum_{k\ge1}\frac{1}{k^2} = \frac{\pi^2}{6}$、$\sum_{k\ge1}\frac{\ln k}{k^2} = -\zeta'(2)$）
#[test]
fn exponential_terms_as_log_sums() {
    for (src, want) in [
        ("@sum(k,1,∞) 1/k^(2)", std::f64::consts::PI * std::f64::consts::PI / 6.0),
        ("@sum(k,1,∞) ((ln k)/(k^(2)))", 0.9375482543158437),
    ] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-10 * want, "{src}: {v}（正解 {want}）");
    }
}

/// 文書 19 の EL10 で足した確かめ: 項の対数を式で作る積・周期 3 の符号・0 に発散する交代の積・部分積の極限（正解は mpmath）
#[test]
fn log_terms_periods_and_partial_products() {
    for (src, want, tol) in [
        // (1 + 1/k)e^{−1/k} = e^{−γ}・√(1 + 1/k²) = √(sinh π / π)・((k + 1)/k)^{1/k}
        ("@prod(k,1,∞) (1+1/k) e^(-1/k)", 0.5614594835668852, 1e-12),
        ("@prod(k,1,∞) sqrt(1+1/k^2)", 1.917310071525985, 1e-12),
        ("@prod(k,1,∞) ((k+1)/k)^(1/k)", 3.517487255902370, 1e-12),
        ("@prod(k,1,∞) 2^(1/2^k)", 2.0, 1e-15),
        // 符号が周期 3（cos(2πk/3) = −½, −½, 1）: 3 項ずつまとめる
        ("@prod(k,1,∞) (1+cos(2 pi k/3)/k)", 0.4117512746717157, 1e-12),
        // 部分積の累積（X2 の積の版）
        ("@lim(n,∞) @prod(k,1,n) (1+(((-1)^(k+1))/(k)))", 1.0, 1e-10),
    ] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < tol, "{src}: {v}（正解 {want}）");
    }
    // 交代の積でも、対数の 2 次の項 −x²/2 = −1/(2k) の和が −∞ に発散すれば 0 に発散（2 項ずつまとめた対数で判定する）
    assert_eq!(value("@prod(k,2,∞) (1+(-1)^k/sqrt(k))").unwrap(), 0.0);
    // 項の対数は式で作っても、cos(1/k)（分けられない項）は今までの道（項を計算してから ln）のまま（EL10 の前の値と 10⁻¹² 以内。
    // Windows ではビットまで同じだった。libm の違いがあるのでビットでは比べない）
    let v = value("@prod(k,1,∞) cos(1/k)").unwrap();
    assert!((v - 0.38853615333767033).abs() < 1e-12, "{v}");
}

#[test]
fn alternating_product_with_fractional_power() {
    // 2 項ずつまとめた対数が j^(-3/2) で減る（整数でないべき）。部分和の ε 算法（文書 19 の EL15）。
    // 正解は Wolfram（2 項ずつまとめた対数の NSum、WorkingPrecision 40）の 0.63666565164743168（issue の 0.6395543182326603 は誤り。
    // 2^23 項の部分積は 0.636883 で、まだ減っている）
    let v = value("@prod(k,2,∞) (1+(-1)^k/k^(0.75))").unwrap();
    assert!((v - 0.636_665_651_647_431_7).abs() < 1e-8, "{v}");
}

// ---- 文書 19 の EL15: 条件収束の注・複素数の項 ----

/// 値と、そのとき出た説明の注
fn value_and_notes(src: &str) -> (Result<f64, String>, String) {
    let v = value(src);
    (v, expand::notes().join(" "))
}

/// 条件収束（Σ|a_k − 1| が発散）の積だけに注を 1 行（D21）。絶対収束の積・符号が一定の積には出さない
#[test]
fn conditional_convergence_note() {
    const NOTE: &str = "条件収束（項の順を変えると値が変わります）";
    for src in ["@prod(k,1,∞) (1+(-1)^(k+1)/k)", "@prod(k,1,∞) (1+(-1)^(k+1)/(2k-1))", "@prod(k,2,∞) (1+(-1)^k/k^(0.75))"] {
        let (v, notes) = value_and_notes(src);
        assert!(v.is_ok() && notes.contains(NOTE), "{src}: {v:?} {notes}");
    }
    for src in ["@prod(k,1,∞) (4k^2/(4k^2-1))", "@prod(k,1,∞) (1+(-1)^k/k^2)", "@prod(k,1,∞) cos(1/k)", "@prod(k,1,∞) e^(1/k^2)"] {
        let (v, notes) = value_and_notes(src);
        assert!(v.is_ok() && !notes.contains("条件収束"), "{src}: {v:?} {notes}");
    }
    // #292 の道（ε 算法）は誤差が大きめなので、その注も
    let (_, notes) = value_and_notes("@prod(k,2,∞) (1+(-1)^k/k^(0.75))");
    assert!(notes.contains("部分積を外挿した値"), "{notes}");
}

/// まとめた対数が整数でないべきで減る、ほかの交代の積（ε 算法。正解は Wolfram と、2^22 項までの部分和の ε 算法）
#[test]
fn alternating_products_with_other_fractional_powers() {
    let v = value("@prod(k,2,∞) (1+(-1)^k/k^(0.9))").unwrap();
    assert!((v - 0.901_747_542_008_797_1).abs() < 1e-9, "{v}");
    let v = value("@prod(k,1,∞) (1+cos(2pi k/3)/k^(0.7))").unwrap();
    assert!((v - 0.292_711_783_346_56).abs() < 1e-9, "{v}");
    // 発散する交代の積に、ε 算法の見かけの値を出さない（まとめた対数は −1/j ほど・−j^{−0.8} ほど）
    for src in ["@prod(k,2,∞) (1+(-1)^k/k^(0.5))", "@prod(k,2,∞) (1+(-1)^k/k^(0.4))"] {
        let (v, notes) = value_and_notes(src);
        assert!(v == Ok(0.0) && notes.contains("0 に発散"), "{src}: {v:?} {notes}");
    }
}

/// 複素数の項（D26）: 値は複素数。偏角の和が収束しない積は振動の誤り。項が実数の式で実数にならない積は今の誤り
#[test]
fn complex_terms() {
    let complex = |src: &str| {
        let _d = expand::install(expand::Defs::parse("", &Params::new()));
        graph_core::equation::eval_constant_complex(src, &Params::new())
    };
    let z = complex("@prod(k,1,∞) (1+i/k^2)").unwrap();
    assert!((z.re - 0.214_257_246_691_411_7).abs() < 1e-10 && (z.im - 1.456_521_355_189_301).abs() < 1e-10, "{z}");
    // Wolfram: Π_j (1 + i/(4j+1))(1 − 1/(4j+2))(1 − i/(4j+3))(1 + 1/(4j+4))
    let z = complex("@prod(k,1,∞) (1+i^k/k)").unwrap();
    assert!((z.re - 0.714_431_357_845_839_5).abs() < 1e-10 && (z.im - 0.468_519_942_654_289_8).abs() < 1e-10, "{z}");
    // Σ: 実部と虚部を別々に。i^k / k = −Ln(1 − i)
    let z = complex("@sum(k,1,∞) i/k^2").unwrap();
    assert!(z.re == 0.0 && (z.im - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-10, "{z}");
    let z = complex("@sum(k,1,∞) i^k/k").unwrap();
    assert!((z.re + std::f64::consts::LN_2 / 2.0).abs() < 1e-10 && (z.im - std::f64::consts::FRAC_PI_4).abs() < 1e-10, "{z}");
    let e = complex("@prod(k,1,∞) (1+i/k)").unwrap_err();
    assert!(e.contains("振動") && e.contains("1.91731"), "{e}");
    // 複素数のパラメータ
    let mut params = Params::new();
    params.insert("c".into(), num_complex::Complex64::new(0.0, 1.0));
    let _d = expand::install(expand::Defs::parse("", &params));
    let z = graph_core::equation::eval_constant_complex("@prod(k,1,∞) (1+c/k^2)", &params).unwrap();
    assert!((z.re - 0.214_257_246_691_411_7).abs() < 1e-10, "{z}");
    // i を書かない実数の式は今までどおり
    assert_eq!(value("@prod(k,1,∞) (1+(-2)^(1/k))").unwrap_err(), "Π の項が実数の値になりません");
    assert_eq!(value("@sum(k,1,∞) (-2)^(1/k)/k^2").unwrap_err(), "Σ の項が実数の値になりません");
}

#[test]
#[ignore = "#296: 項が 1 に近づかない積の誤りの文"]
fn terms_not_tending_to_one_say_so() {
    for src in ["@prod(k,1,∞) 1/(1-(-1.2)^k)", "@prod(k,1,∞) (1+2^k)"] {
        let e = value(src).unwrap_err();
        assert!(e.contains("1 に近づかない"), "{src}: {e}");
    }
}

// ---- BF0 の不具合予想の確かめで再現したもの（GitHub の issue の番号つき。2026-12-16） ----

/// ∞ までの Σ の数値（`sum_to_infinity_with` の 1.）で、ちょうど 0 の項が 8 つ続いたところで足すのをやめない
#[test]
#[ignore = "#324: ∞ の Σ・Π の数値が、0 の項が 8 つ続くと足すのをやめる"]
fn zero_terms_do_not_stop_the_sum() {
    for (src, want) in [
        ("@sum(k,1,∞) floor(k/9)/2^k", 2.0 / 511.0),
        ("@sum(k,0,∞) nCr(k,8) 2^(-k)", 2.0),
        // Σ_{m≥0} 1/(9m + 1)²
        ("@sum(k,1,∞) (floor((k+8)/9)-floor((k+7)/9))/k^2", 1.017443102950517),
        // Π_{m≥1}(1 + 1/(10m)²) = sinh(π/10)/(π/10)
        ("@prod(k,1,∞) (1+(floor(k/10)-floor((k-1)/10))/k^2)", 1.016530705924548),
    ] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() <= 1e-9 * want, "{src}: {v}（正しくは {want}）");
    }
}

/// 項の大きさが 0 でない値に近づく交代級数（発散）に、CVZ のアーベル和の値を出さない
#[test]
#[ignore = "#326: 項が 0 に近づかない交代級数の Σ に値を出す"]
fn alternating_terms_not_tending_to_zero_diverge() {
    for src in ["@sum(k,1,∞) (-1)^k (1/100+1/sqrt(k))", "@sum(k,1,∞) (-1)^k (1/k+1/100)"] {
        assert!(value(src).is_err(), "{src}: {:?}", value(src));
    }
}
