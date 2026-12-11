//! 元の問題の高い精度の数値（計画 `docs/plan-exact-core.md` の EX10）。
//!
//! - 完了の条件の 8 問が 60 桁一致し、1 問 1 秒以内（リリースのビルドで測る）
//! - 真の値が分かっている問題で「見積もった誤差 ≥ 実際の誤差」
//! - 発散する和・振動する積分・遅すぎる極限で値を出さない
//! - 照らし合わせ（計画の 2.4）が高い精度の相手を使い、f64 の基準（$10^{-8}$）では見逃す近い値の誤りを捨てる

use graph_core::exact::ball::{self, Ball, Mag};
use graph_core::exact::hiprec::{self, Fail, HiValue};
use graph_core::exact::{check, Budget, Outcome};
use std::time::Instant;

fn params() -> graph_core::eval::Params {
    graph_core::eval::Params::new()
}

/// 問題を数値の道で計算する（定義なし。予算は 1 問の既定の量）
fn hi(source: &str) -> Result<HiValue, Fail> {
    hi_work(source).0
}

/// [`hi`] と、使った仕事の量
fn hi_work(source: &str) -> (Result<HiValue, Fail>, u64) {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let budget = Budget::new(graph_core::exact::DEFAULT_WORK);
    let r = hiprec::evaluate_full(source, &p, hiprec::DIGITS, &budget);
    (r, budget.used())
}

/// 真の値（エンジンの文字列の式を厳密値の道で作り、400 ビットで計算する）
fn truth(expr: &str) -> Ball {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let (t, _) = graph_core::exact::evaluate_term(expr, &p).unwrap_or_else(|e| panic!("{expr}: {e:?}"));
    ball::value(&t, 400).unwrap()
}

/// 実際の誤差 |B − 真の値|
fn actual_error(v: &HiValue, t: &Ball) -> Mag {
    let b = Ball::new(v.re.clone(), v.im.clone(), Mag::ZERO, 400);
    ball::add(&b, &ball::neg(t)).mag().add(t.rad)
}

fn log10(m: Mag) -> f64 {
    m.log2() * std::f64::consts::LOG10_2
}

/// 値が出たら、見積もった誤差 ≥ 実際の誤差 と、信用できる桁の分だけ合っていることを確かめる。出た桁を返す
fn check_estimate(source: &str, want: &str) -> Option<u32> {
    let t0 = Instant::now();
    let (r, work) = hi_work(source);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let v = match r {
        Ok(v) => v,
        Err(e) => {
            println!("{source}: 値なし（{e:?}、{ms:.0} ms、仕事 {work}）");
            return None;
        }
    };
    let t = truth(want);
    let err = actual_error(&v, &t);
    println!("{source}: {} 桁、見積もり 10^{:.1}、実際 10^{:.1}（{ms:.0} ms、仕事 {work}）", v.digits, log10(v.err), log10(err));
    assert!(!v.err.lt(&err), "{source}: 見積もった誤差 10^{:.1} が実際の誤差 10^{:.1} より小さい", log10(v.err), log10(err));
    let scale = if t.mag().lt(&Mag::from_f64(1.0)) { Mag::from_f64(1.0) } else { t.mag() };
    assert!(log10(err) - log10(scale) <= -(v.digits as f64) + 1e-9, "{source}: 信用できる桁 {} が合っていない", v.digits);
    Some(v.digits)
}

/// 完了の条件: 8 問が 60 桁一致し、1 問 1 秒以内
#[test]
fn completion_problems_agree_to_60_digits() {
    let cases = [
        ("@int(x,0,∞) e^(-x^2)", "sqrt(π)/2"),
        ("@int(x,0,1) arctan(x)/x", "catalan"),
        ("@int(x,0,1) 1/sqrt(x)", "2"),
        ("@sum(k,1,∞) 1/k^2", "π^2/6"),
        ("@sum(k,1,∞) (-1)^(k+1)/k", "ln(2)"),
        ("@sum(k,1,∞) 1/k^3", "zeta(3)"),
        ("@lim(n,∞) ((@sum(k,1,n) 1/k) - ln(n))", "eulergamma"),
        ("@lim(n,∞) (1+1/n)^n", "e"),
    ];
    for (src, want) in cases {
        let t0 = Instant::now();
        let (r, work) = hi_work(src);
        let v = r.unwrap_or_else(|e| panic!("{src}: 値が出ない（{e:?}）"));
        let secs = t0.elapsed().as_secs_f64();
        let t = truth(want);
        let err = actual_error(&v, &t);
        println!("{src}: {} 桁、見積もり 10^{:.1}、実際 10^{:.1}、{:.0} ms、仕事 {work}", v.digits, log10(v.err), log10(err), secs * 1e3);
        assert!(v.digits >= 60, "{src}: {} 桁しかない", v.digits);
        assert!(log10(err) < -60.0, "{src}: 60 桁一致しない（実際の誤差 10^{:.1}）", log10(err));
        assert!(!v.err.lt(&err), "{src}: 見積もった誤差が実際の誤差より小さい");
        // 時間の条件は、静かなときだけ（feature timing。CLAUDE.md の「知っている揺れ」）
        if !cfg!(debug_assertions) && cfg!(feature = "timing") {
            assert!(secs < 1.0, "{src}: {secs:.2} 秒かかった");
        }
    }
}

/// 真の値が分かっている問題で、見積もった誤差 ≥ 実際の誤差（値が出た問題ぜんぶ）。主な問題は値が出ること
#[test]
fn estimates_cover_actual_errors() {
    let must = [
        // 積分（端の特異点・両端の特異点・無限区間・逆向き・振動しながら減る）
        ("@int(x,0,1) ln(x)", "-1"),
        ("@int(x,-1,1) 1/sqrt(1-x^2)", "π"),
        ("@int(x,0,1) 1/sqrt(1-x)", "2"),
        ("@int(x,-∞,∞) 1/(1+x^2)", "π"),
        ("@int(x,0,∞) x/(e^x-1)", "π^2/6"),
        ("@int(x,0,∞) e^(-x) sin(x)", "1/2"),
        ("@int(x,0,π) sin(x)", "2"),
        ("@int(x,1,2) 1/x", "ln(2)"),
        ("@int(x,0,1) sqrt(1-x^2)", "π/4"),
        ("@int(x,1,0) x^2", "-1/3"),
        ("@int(x,-∞,0) e^x", "1"),
        // 無限区間: 指数のように減る中身の形（x = a + e^{t − e^{−t}}・x = sinh t）と、だめなときの exp-sinh・sinh-sinh
        ("@int(x,1,∞) 1/x^2", "1"),
        ("@int(x,-∞,∞) e^(-x^2)", "sqrt(π)"),
        ("@int(x,0,∞) x^2 e^(-x)", "2"),
        ("@int(x,0,∞) e^(-x/20)", "20"),
        ("@int(x,-∞,-1) 1/x^4", "1/3"),
        ("@int(x,0,π/2) sqrt(tan(x))", "π/sqrt(2)"),
        ("@int(x,0,1) x^x", "@sum(k,1,70) -(-k)^(-k)"),
        // 和（等比・交代・ゆっくり減る）
        ("@sum(k,1,∞) 1/k^4", "π^4/90"),
        ("@sum(k,0,∞) (-1)^k/(2k+1)", "π/4"),
        ("@sum(k,0,∞) 1/k!", "e"),
        ("@sum(k,0,∞) k/2^k", "2"),
        ("@sum(k,1,∞) 1/(k(k+1))", "1"),
        ("@sum(k,1,∞) cos(kπ)/k^2", "-π^2/12"),
        ("@sum(k,0,∞) (-1)^k/(2k+1)^2", "catalan"),
        ("@sum(k,1,∞) 1/(2k-1)^2", "π^2/8"),
        ("@sum(k,1,∞) 1/(2^k k)", "ln(2)"),
        ("@sum(k,2,∞) 1/(k^2-1)", "3/4"),
        // 極限（0 へ・∞ へ・片側・数列）
        ("@lim(x,0) (1-cos(x))/x^2", "1/2"),
        ("@lim(x,0) sin(x)/x", "1"),
        ("@lim(x,∞) (1+2/x)^x", "e^2"),
        ("@lim(x,∞) x^100/e^x", "0"),
        ("@lim(x,∞) (sqrt(x^2+x)-x)", "1/2"),
        ("@seqlim(n,∞) sin(nπ)", "0"),
        ("@lim(n,∞) cos(nπ)^2", "1"),
        ("@lim(x,0) (2^x-1)/x", "ln(2)"),
        ("@lim(x,∞) (1-1/x)^x", "1/e"),
        ("@lim(x,-∞) (1+1/x)^x", "e"),
        ("@lim(x,1) (x^2-1)/(x-1)", "2"),
        ("@lim(x,0) (tan(x)-sin(x))/x^3", "1/2"),
        // 組み合わせ（記法の外の四則・記法の中の記法）
        ("1 + @int(x,0,1) x^2", "4/3"),
        ("@int(x,0,1) @sum(k,0,5) x^k", "49/20"),
    ];
    let mut missing = Vec::new();
    for (src, want) in must {
        match check_estimate(src, want) {
            Some(d) if d >= hiprec::MIN_DIGITS => {}
            _ => missing.push(src),
        }
    }
    // 値が出なくてよい問題（遅い収束・対数の項）。出たなら見積もりは正しいこと
    for (src, want) in [("@lim(x,0,1) x^x", "1"), ("@lim(x,0,1) x ln(x)", "0"), ("@lim(x,∞) x^(1/x)", "1")] {
        let _ = check_estimate(src, want);
    }
    assert!(missing.is_empty(), "値が出なかった: {missing:?}");
}

/// 発散・振動・遅すぎる収束では値を出さない
#[test]
fn divergent_problems_give_no_value() {
    for src in [
        "@sum(k,1,∞) 1/k",
        "@sum(k,2,∞) 1/(k ln(k))",
        "@sum(k,0,∞) (-1)^k",
        "@sum(k,0,∞) (-1)^k (1 + 1/(k+1))",
        "@sum(k,1,∞) k",
        "@sum(k,0,∞) 2^k",
        "@int(x,0,1) 1/x",
        "@int(x,1,∞) 1/x",
        "@int(x,-1,1) 1/x",
        "@int(x,0,∞) sin(x)/x",
        "@lim(x,0) sin(1/x)",
        "@lim(x,0) abs(x)/x",
        "@lim(x,0) 1/x",
        // ゆっくり発散・振動する（x = e^t・e^{e^t} と置き換えても t や sin t）
        "@lim(x,∞) ln(x)",
        "@lim(x,∞) ln(ln(x))",
        "@lim(x,∞) sin(ln(x))",
        "@lim(x,∞) sin(ln(ln(x)))",
    ] {
        let r = hi(src);
        println!("{src}: {r:?}");
        match r {
            Ok(v) => assert!(v.digits < hiprec::MIN_DIGITS, "{src}: 値を出した（{} 桁、{:?}）", v.digits, v.to_f64()),
            Err(_) => {}
        }
    }
}

/// 対数の速さでしか近づかない ∞ での極限は、x = e^t・e^{e^t} と置き換えた式で近づける（文書 8 の LM2。前は ln ln x / ln x に値を出さなかった）
#[test]
fn slow_limits_by_moving_up() {
    for (src, want) in [
        ("@lim(x,∞) ln(ln(x))/ln(x)", 0.0),
        ("@lim(x,∞) ln(x)^2/sqrt(x)", 0.0),
        ("@seqlim(n,∞) n^(1/n)", 1.0),
        ("@seqlim(n,∞) (n!)^(1/n)/n", (-1.0f64).exp()),
    ] {
        let v = hi(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
        assert!(v.digits >= hiprec::MIN_DIGITS, "{src}: {} 桁", v.digits);
        assert!((v.to_f64().0 - want).abs() < 1e-15, "{src}: {:?}", v.to_f64());
    }
}

/// 積分・∞ までの和・極限を含まない式（厳密値の道と同じ計算）と、数値の道の無い記法は値を出さない
#[test]
fn no_value_without_numeric_notation() {
    for src in ["1/3+1/6", "@sum(k,1,10) 1/k", "@at(@diff(x) x^3, x, 2)", "@int(x) x^2", "sqrt(2)"] {
        assert!(matches!(hi(src), Err(Fail::Unsupported(_))), "{src}: {:?}", hi(src));
    }
    // 定義した関数の中の記法は、まだ数値で計算しない
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("g(a)=@int(x,0,a) x^2", &p));
    assert!(hiprec::evaluate_full("g(1)", &p, 60, &Budget::new(graph_core::exact::DEFAULT_WORK)).is_err());
    // 定義した関数を中身に使うのはよい
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("f(x)=x^2", &p));
    let v = hiprec::evaluate_full("@int(x,0,1) f(x)", &p, 60, &Budget::new(graph_core::exact::DEFAULT_WORK)).unwrap();
    assert!((v.to_f64().0 - 1.0 / 3.0).abs() < 1e-15);
}

/// 予算が足りなければ時間切れ（同じ入力なら同じ所で止まる）
#[test]
fn budget_stops_the_computation() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let r = hiprec::evaluate_full("@int(x,0,1) arctan(x)/x", &p, 60, &Budget::new(10_000));
    assert_eq!(r.unwrap_err(), Fail::TimeUp);
}

/// 照らし合わせ: 高い精度の相手は、f64 の基準（10^{−8}）では通ってしまう近い値の誤りを捨てる
#[test]
fn hiprec_partner_rejects_close_wrong_answers() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let src = "@sum(k,1,∞) 1/k^2";
    let v = hiprec::evaluate(src, &p, hiprec::DIGITS, &Budget::new(graph_core::exact::DEFAULT_WORK)).unwrap();
    let right = graph_core::exact::evaluate_term("π^2/6", &p).unwrap().0;
    let close = graph_core::exact::evaluate_term("π^2/6 + 10^(-12)", &p).unwrap().0;
    let wrong = graph_core::exact::evaluate_term("π^2/7", &p).unwrap().0;
    assert_eq!(check::against_hiprec(&right, &v), check::Check::Agree);
    assert!(matches!(check::against_hiprec(&close, &v), check::Check::Disagree { .. }));
    assert!(matches!(check::against_hiprec(&wrong, &v), check::Check::Disagree { .. }));
    // f64 の相手では、近い値の誤りが通ってしまう（だから高い精度の相手を先に使う）
    assert_eq!(check::with_tolerance(check::F64_TOLERANCE, || check::against_f64(&close, src, &p)), check::Check::Agree);
}

/// 厳密値の道の答えを、高い精度の数値と照らし合わせて出す（今の f64 の道では相手が無かった問題も出る）
#[test]
fn evaluate_uses_hiprec_partner() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    for (src, latex) in [
        ("@seqlim(n,∞) sin(nπ)", "0"),
        ("@sum(k,1,∞) 1/k^2", "\\frac{\\pi^{2}}{6}"),
        ("@int(x,0,1) arctan(x)/x", "G"),
    ] {
        let r = graph_core::exact::evaluate(src, &p);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
        assert_eq!(r.latex, latex, "{src}");
        assert!(r.rules.iter().any(|s| s.contains("高い精度")), "{src}: {:?}", r.rules);
    }
    // 微分は数値の道が無いので、今までどおり f64 の道と照らし合わせる
    let r = graph_core::exact::evaluate("@at(@diff(x) x^3 sin(x), x, π/3)", &p);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert!(!r.rules.iter().any(|s| s.contains("高い精度")), "{:?}", r.rules);
}

/// とても大きい・小さい指数（WASM の 32 ビットの指数があふれない。EX10 で ball::exp に足した）
#[test]
fn exp_of_huge_arguments() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let t = graph_core::exact::evaluate_term("-2^40", &p).unwrap().0;
    let x = ball::value(&t, 128).unwrap();
    let e = ball::exp(&x).unwrap();
    assert!(e.contains_zero());
    assert!(e.rad.log2() < -1e12);
    assert!(ball::exp(&ball::neg(&x)).is_err());
}

/// 中身が速く振動する極限で、高い精度の数値が仕事の量の上限で止まる（20 秒以内に答えるか値を出さない）
#[test]
fn fast_oscillating_limit_stops_within_budget() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let t = Instant::now();
        let r = hi("@lim(x,∞) sin(e^x)/x");
        let _ = tx.send((r.map(|v| v.to_f64()), t.elapsed()));
    });
    match rx.recv_timeout(std::time::Duration::from_secs(20)) {
        Ok((r, took)) => {
            assert!(took.as_secs() < 20, "{took:?}");
            // 値を出すなら 0（#275 の後は、巨大な点の sin を [−1, 1] として値を出さない）
            if let Ok((re, im)) = r {
                assert!(re.abs() < 1e-20 && im == 0.0, "{re} {im}");
            }
        }
        Err(_) => panic!("@lim(x,∞) sin(e^x)/x の高い精度の数値が 20 秒たっても返らない"),
    }
}
