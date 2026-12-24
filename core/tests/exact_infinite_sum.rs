//! 無限級数の値（計画 `docs/plan-exact-areas.md` の SR1 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

fn run(src: &str) -> (Outcome, String) {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    (r.outcome, r.latex)
}

fn latex(src: &str) -> String {
    match run(src) {
        (Outcome::Found(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

#[test]
fn values() {
    assert_eq!(latex("@sum(k,1,∞) 1/(k(k+1))"), "1");
    assert_eq!(latex("@sum(k,0,∞) k/2^k"), "2");
    assert_eq!(latex("@sum(k,0,∞) 1/k!"), "e");
    assert_eq!(latex("@sum(k,1,∞) 1/k^2"), r"\frac{\pi^{2}}{6}");
    assert_eq!(latex("@sum(k,1,∞) (-1)^(k+1)/k"), r"\ln 2");
    assert_eq!(latex("@sum(k,1,∞) 1/(2k-1)^2"), r"\frac{\pi^{2}}{8}");
    assert_eq!(latex("@sum(k,0,∞) (-1)^k/(2k+1)"), r"\frac{\pi}{4}");
    assert_eq!(latex("@sum(k,0,∞) (-1)^k/(2k+1)^2"), "G");
    assert_eq!(latex("@sum(k,1,∞) 1/k^3"), r"\zeta(3)");
    assert_eq!(latex("@sum(k,0,∞) k^2/3^k"), r"\frac{3}{2}");
    assert_eq!(latex("@sum(k,1,∞) 1/(k(k+2))"), r"\frac{3}{4}");
    assert_eq!(latex("@sum(k,1,∞) 1/(2^k k)"), r"\ln 2");
    assert_eq!(latex("@sum(k,0,∞) 1/(2k+1)!"), r"\frac{e}{2}-\frac{1}{2e}");
    assert_eq!(latex("@sum(k,1,∞) k/(k+1)!"), "1");
    // 1/3・1/6 のずれ（ガウスのディガンマ関数の値）: Σ 1/((3k+1)(3k+2)) = π/(3√3)
    assert_eq!(latex("@sum(k,0,∞) 1/((3k+1)(3k+2))"), r"\frac{\sqrt{3}\pi}{9}");
}

#[test]
fn divergence() {
    let not_exist = |src: &str| matches!(run(src).0, Outcome::NotExist(_));
    assert!(not_exist("@sum(k,1,∞) 1/k"));
    assert!(not_exist("@sum(k,1,∞) k/(k^2+1)"));
    assert!(not_exist("@sum(k,0,∞) (-1)^k"));
    assert!(not_exist("@sum(k,0,∞) 2^k/k^5"));
    // 1/(k ln k) との比べ（文書 41 の CG3）
    assert!(not_exist("@sum(k,2,∞) 1/(k ln(k))"));
    // 判定できない形・値の無い項のある級数は「存在しない」と言わない
    assert!(matches!(run("@sum(k,2,∞) 1/(k (ln(k))^2)").0, Outcome::NotFound(_)));
    assert!(matches!(run("@sum(k,1,∞) sin(k)/k^(1/2)").0, Outcome::NotFound(_)));
}

/// 項が 0 の級数（Σ 0・Σ 0·k・Σ (k − k)・スライダーが 0 の Σ a/k）の値は 0。係数 0 を確かめずに残り（= 1）の有理関数の和にして、
/// 「項が 0 に近づかないので発散します」と言う（有限の和 Σ_{k=1}^{10} 0 は 0）
#[test]
fn zero_terms_sum_to_zero() {
    for src in ["@sum(k,1,∞) 0", "@sum(k,1,∞) 0*k", "@sum(k,1,∞) (k-k)", "@sum(k,1,∞) 0/k^2", "@sum(k,1,∞) 0*2^k"] {
        let (o, l) = run(src);
        assert!(matches!(o, Outcome::Found(_)) && l == "0", "{src}: {o:?} {l}");
    }
}

// ---- BF0 の不具合予想の確かめで再現したもの（GitHub の issue の番号つき。2026-12-16） ----

/// 下端が負の等比級数: k < 0 の項も足す（Σ_{k≥−1} 2^{−k} = 4、Σ_{k≥−3} 2^{−k} = 16）
#[test]
fn geometric_with_negative_lower_end() {
    assert_eq!(latex("@sum(k,-1,∞) 2^(-k)"), "4");
    assert_eq!(latex("@sum(k,-3,∞) 2^(-k)"), "16");
    // 多項式 × 等比（Σ_{k≥0} k/3^k = 3/4 に k = −2, −1 の −18 − 3）・分数の部分（前から負の下端を通していた）
    assert_eq!(latex("@sum(k,-2,∞) k 3^(-k)"), r"-\frac{81}{4}");
    assert_eq!(latex("@sum(k,-2,∞) 2^(-k)/(k+5)"), r"32\ln 2-20");
}

/// 下端が大きい級数で、手間の上限を見ないループに入らない（どの答えでもよいので、10 秒以内に返る）。
/// 今は止まらない（1/k! は 2 分で終わらず、k 2^{−k} はメモリーが増え続ける）ので、計算は別のスレッドで流し、10 秒で答えが無ければ失敗にする。
/// 計算そのものは止められないので、失敗したときは、そのスレッドがテストの実行ファイルの終わりまで動き続ける
/// （順に流し、1 つ目で失敗すれば 2 つ目からは始めない）
#[test]
fn large_lower_end_returns_quickly() {
    for src in ["@sum(k,10^5,∞) 1/k!", "@sum(k,10^9,∞) k 2^(-k)", "@sum(k,5000,∞) 1/(2k)!"] {
        let (tx, rx) = std::sync::mpsc::channel();
        let s = src.to_string();
        std::thread::spawn(move || {
            let _ = tx.send(format!("{:?}", run(&s).0).chars().take(80).collect::<String>());
        });
        let r = rx.recv_timeout(std::time::Duration::from_secs(10));
        assert!(r.is_ok(), "{src}: 10 秒で返らない");
    }
}

/// ずれが負の有理数の 1/(k + a)^j（j ≥ 2）: ζ(2, −1/2) = 4 + π²/2
#[test]
fn hurwitz_with_negative_shift() {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate("@sum(k,0,∞) 1/(k-1/2)^2", &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    let (re, _) = r.approx.unwrap();
    assert!((re - (4.0 + std::f64::consts::PI.powi(2) / 2.0)).abs() <= 1e-12, "{re}");
    // ζ(3, −3/2) = (−3/2)^{−3} + (−1/2)^{−3} + ζ(3, 1/2) = 7ζ(3) − 224/27（mpmath で確かめた）
    assert_eq!(latex("@sum(k,0,∞) 1/(k-3/2)^3"), r"7\zeta(3)-\frac{224}{27}");
    assert_eq!(latex("@sum(k,-2,∞) 1/(k+1/2)^2"), r"\frac{40}{9}+\frac{\pi^{2}}{2}");
}

/// 下端までの頭の和を分数のまま足す道（#328）で、値が変わらない（mpmath で確かめた）
#[test]
fn factorial_heads_with_rational_x() {
    assert_eq!(latex("@sum(k,3,∞) 2^k/k!"), "e^{2}-5");
    assert_eq!(latex("@sum(k,2,∞) (-1/2)^k k/(k+1)!"), r"3e^{-\frac{1}{2}}-\frac{7}{4}");
    assert_eq!(latex("@sum(k,4,∞) 3^(-k) k^2/k!"), r"\frac{4e^{\frac{1}{3}}}{9}-\frac{11}{18}");
    assert_eq!(latex("@sum(k,10,∞) 1/k!"), r"e-\frac{98641}{36288}");
    assert_eq!(latex("@sum(k,5,∞) 1/(2k)!"), r"\frac{1}{2e}-\frac{6913}{4480}+\frac{e}{2}");
}
