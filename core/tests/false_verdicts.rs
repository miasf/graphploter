//! 誤って確定していた「真」「偽」（文書 33 の「誤った真偽の直し 1」）。1 行が「答え | 定義 ; 文」。答えは手計算で、
//!
//! - `真`・`偽`: その答えになる
//! - `≠真`・`≠偽`: 本当の答えは逆。逆の答えか「決められません」ならよい（誤って確定しない）
//!
//! 初項 `a1=3` はスライダー（画面と同じ）、ほかの定義は行として置く
#[path = "common/sets.rs"]
mod sets;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn check(table: &str) {
    let rows: Vec<&str> = table.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || loop {
                    let Some(line) = rows.get(next.fetch_add(1, Ordering::SeqCst)) else { break };
                    let (want, text) = line.split_once(" | ").expect("答え | 文");
                    let mut parts: Vec<&str> = text.split(" ; ").collect();
                    let row = parts.pop().unwrap();
                    let mut ctx = sets::Sets::new().set("line=true");
                    for p in parts {
                        ctx = match p.split_once('=').and_then(|(n, v)| Some((n, v.parse::<f64>().ok()?))) {
                            Some((n, v)) => ctx.slider(n, v),
                            None => ctx.def(p),
                        };
                    }
                    let got = ctx.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
                    let is = |t: &str| got.contains(&format!("（{t}）"));
                    let ok = match want.strip_prefix('≠') {
                        // 「決められません」という断りは、真とも偽とも言っていない
                        Some(t) => !is(t) && (!got.starts_with("誤り") || got.contains("決められません")),
                        None => is(want),
                    };
                    if !ok {
                        wrong.lock().unwrap().push(format!("{want} のはず: {text}\n    {got}"));
                    }
                })
                .unwrap();
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// A3: 関数の引数に、同じ x で動く別の値が入っていれば、引数は 1 次式ではない（x − ⌊x⌋ は 0 以上 1 未満、x − |x| は 0 以下）
#[test]
fn an_argument_with_another_moving_value_is_not_linear() {
    check(
        "≠真 | @exists(x) exp(x-floor(x)) = 100
         偽 | @exists(x) sin(x-floor(x)) = -1
         ≠真 | @exists(x) sin(x-floor(x)) <= -1/2
         ≠真 | @exists(x∈ℚ) sin(x-floor(x)) <= -1/2
         ≠真 | @exists(x) cos(x-floor(x)) <= -1/2
         偽 | @exists(x) exp(x-sqrt(x^2)) = 5
         偽 | @exists(x) atan(x-sqrt(x^2+1)) = 1
         偽 | @exists(x) atan(x-sqrt(x^2+1)) > 0
         偽 | @exists(x) tanh(x-floor(x)) = -1/2
         偽 | @exists(x) sinh(x-floor(x)) = -3
         偽 | @forall(y) @exists(x) sinh(x-floor(x)) = y
         ≠真 | @exists(n∈ℤ) sin(n/2-floor(n/2)) <= -1/2
         ≠真 | @exists(n∈ℤ) sin(n/3-floor(n/3)) <= -1/2
         ≠偽 | @forall(x) sin(x-floor(x)) >= 0
         ≠偽 | @forall(x) exp(x-floor(x)) ≠ 100
         ≠真 | @supof(⦃sin(x-floor(x))∣x∈ℝ⦄)=1
         ≠真 | @infof(⦃sin(x-floor(x))∣x∈ℝ⦄)=-1
         ≠真 | @maxof(⦃sin(x-floor(x))∣x∈ℝ⦄)=1
         ≠偽 | @supof(⦃exp(x-floor(x))∣x∈ℝ⦄)=e
         偽 | @forall(y∈(0,∞)) @exists(x) y=exp(x-abs(x))
         偽 | @forall(y∈(0,∞)) @exists(x) y=exp(x-sqrt(x^2))",
    );
    // 外側の変数だけの値なら、今までどおり
    check(
        "真 | @forall(a) @exists(x) sin(x+a)=1
         真 | @forall(a) @exists(x) sin(x+floor(a))=1
         真 | @forall(a∈[0,∞)) @exists(x) exp(x-sqrt(a))=5
         真 | @exists(x) sin(x) = 1/3
         真 | @exists(n∈ℤ) sin(n) <= -1/2",
    );
}

/// A4: 読めない条件（n!・arcsin・gcd）があるとき、解の数を多くも少なくも数えない
#[test]
fn exactly_one_is_not_claimed_over_an_unread_condition() {
    check(
        "≠偽 | @unique(n∈ℕ) n! = 6
         ≠偽 | @unique(n∈ℕ) n! = 24
         ≠偽 | @unique(n∈ℕ) n! = 1
         ≠偽 | @unique(n∈ℕ) (gcd(n,6) = n∧n>3)
         ≠偽 | @unique(x) (x^2=1 ∧ arcsin(x)>0)
         ≠偽 | @unique(x) (x^2=9 ∧ x!=6)
         ≠真 | ¬@unique(n∈ℕ) n! = 6
         ≠真 | @unique(x) (x=1 ∨ arcsin(x)=0)
         ≠真 | @unique(x) (x=1 ∨ x!=6)
         ≠真 | @unique(x) (x=1 ∨ gamma(x)=1)
         ≠真 | @unique(x) (x=2 ∨ gcd(x,4)=x)
         ≠偽 | ¬@unique(x) (x=1 ∨ x!=6)
         偽 | @unique(x) (x^2=1 ∨ arcsin(x)=0)
         偽 | @unique(x) (x^2=-1 ∧ arcsin(x)>0)
         真 | @unique(x) x^3=8
         真 | @unique(x) (x>0∧x^2=2)
         偽 | @unique(x) x^2=4
         偽 | @unique(x) x^2=-4
         真 | @unique(n∈ℕ) n^2=4
         偽 | @unique(n∈ℤ) n^2=4
         真 | ¬@unique(x) x^2=4
         偽 | ¬@unique(x) x^3=8",
    );
}

/// A6: 右辺の階乗の番号。a_n = n! なので 42·6! = 30240 < 8! = 40320
#[test]
fn induction_reads_the_factorials_inside_the_recurrence() {
    check(
        "偽 | a1=1 ; a_(n+1)=a_(n)+n*n! ; @forall(n∈ℕ) 42a_(n) >= (n+2)!
         偽 | b1=1 ; b_(k+1)=b_(k)+k*k! ; @forall(m∈ℕ) 30b_(m) >= (m+2)!
         偽 | a1=1 ; a_(n+1)=a_(n)+n*(n+2)! ; @forall(n∈ℕ) 30*a_(n)+5>(n+3)!
         真 | a1=1 ; a_(n+1)=a_(n)+n*n! ; @forall(n∈ℕ) a_(n) = n!
         真 | a1=1 ; a_(n+1)=(n+1)*a_(n) ; @forall(n∈ℕ) a_(n) = n!
         真 | @forall(n∈ℕ) @sum(k,1,n) k*k! = (n+1)!-1",
    );
}

/// A7: 途中の項を別に決めた数列（a_8 = −5 から先は −4, −3, …）
#[test]
fn induction_checks_every_pinned_term() {
    check(
        "偽 | a1=1 ; a8=-5 ; a_(n+1)=a_(n)+1 ; @forall(n∈ℕ) a_(n) >= 1
         偽 | a1=1 ; a20=0 ; a_(n+1)=a_(n)+1 ; @forall(n∈ℕ) a_(n) >= 1
         偽 | b1=2 ; b9=1 ; b_(n+1)=2b_(n) ; @forall(n∈ℕ) b_(n) = 2^n
         真 | a1=1 ; a3=7 ; a_(n+1)=a_(n)+1 ; @forall(n∈ℕ) a_(n) >= 1
         真 | a1=1 ; a30=2 ; a_(n+1)=a_(n)+1 ; @forall(n∈ℕ) a_(n) >= 1
         真 | a1=1 ; a_(n+1)=a_(n)+1 ; @forall(n∈ℕ) a_(n) >= 1",
    );
}

/// A8: 値の無い式は、どの数の集合にも入らない
#[test]
fn an_undefined_value_is_in_no_set() {
    check(
        "真 | @forall(x) 1/x∈ℝ⇒x≠0
         真 | @forall(x) sqrt(x)∈ℝ⇒x>=0
         真 | @forall(x) ln(x)∈ℝ⇒x>0
         偽 | @forall(x) 1/x ∈ ℝ
         偽 | @forall(x) sqrt(x) ∈ ℝ
         偽 | @forall(x) 1/x∈(-∞,∞)
         偽 | @forall(x) x/x ∈ ℤ
         偽 | @forall(n∈ℤ) n/n ∈ ℤ
         偽 | @forall(n∈ℤ) n/n ∈ ℚ
         偽 | @exists(x) sqrt(-1-x^2) ∈ ℝ
         偽 | @exists(x) ln(-1-x^2)∈ℝ
         ≠偽 | @exists(x) (-2)^x∈ℝ
         真 | @forall(x) x^2∈ℝ
         真 | @forall(x∈(0,∞)) 1/x∈ℝ
         真 | @forall(x) sin(x)∈ℝ
         真 | @forall(x) sqrt(x^2+1)∈ℝ
         真 | @forall(x) ln(x^2+1)∈ℝ
         真 | @forall(n∈ℤ) n^2∈ℤ
         真 | @forall(q∈ℚ) q/2∈ℚ",
    );
}

/// A9: (−1)^x は、x が整数のときだけ ±1（x = 1/2 では i）
#[test]
fn minus_one_to_a_real_power_is_not_a_sign() {
    check(
        "≠真 | @forall(x) (-1)^x <= 1
         ≠真 | @forall(x) abs((-1)^x) = 1
         ≠真 | @forall(q∈ℚ) (-1)^q <= 1
         ≠真 | @forall(x) (-1)^(2x) >= -1
         ≠真 | @forall(n∈ℤ) (-1)^(n/2) <= 1
         真 | @forall(n∈ℤ) (-1)^n <= 1
         真 | @forall(n∈ℕ) abs((-1)^n) = 1
         真 | @forall(n∈ℤ) (-1)^(2n) = 1
         真 | @forall(n∈ℤ) abs((-1)^(n(n+1)/2)) = 1
         真 | @forall(x) (-1)^floor(x) <= 1",
    );
}

/// A11: π の倍数は、ちょうどのときだけ
#[test]
fn almost_a_multiple_of_pi_is_not_a_multiple() {
    check(
        "≠真 | @forall(x) sin(x+0.00000000001π) = sin(x)
         ≠真 | @forall(x) cos(x-1.0000000000001π)=-cos(x)
         ≠真 | @forall(x) sin(x+0.5000000000001π)=cos(x)
         真 | @forall(x) cos(x-π)=-cos(x)
         真 | @forall(x) sin(x+π/2)=cos(x)
         真 | @forall(x) sin(x+0.5π)=cos(x)
         真 | @forall(x) sin(x+2/3π)=sin(x)*(-1/2)+cos(x)*sqrt(3)/2",
    );
}

/// A1: 発散する数列は、どんな数にも近づかない
#[test]
fn a_diverging_sequence_tends_to_no_number() {
    check(
        "偽 | @tends((n),(0))
         偽 | @tends((n^2),(5))
         偽 | @tends((2^n),(1))
         偽 | @tends((n!),(0))
         偽 | @tends((n),(-∞))
         偽 | @tends((-n),(∞))
         偽 | @tends((n*x),(0),x,1,2)
         真 | @tends((n),(∞))
         真 | @tends((-n),(-∞))
         真 | @tends((1/n),(0))
         真 | @tends((sin(n*π)),(0))
         真 | @tends((cos(2n*π)),(1))
         真 | @tends((sin(3*π*n)),(0))
         偽 | @tends((cos(n*π)),(1))
         偽 | @tends((sin(n*π/2)),(0))
         真 | @tends((cos(n*π+π/2)),(0))
         ≠偽 | @tends((n/(n+10^8)),(1))
         ≠偽 | @tends((3n/(n+10^9)),(3))",
    );
}

/// A2: 山が端へ動く列。sup は順に 1/2・1/e・n/e・→1/e・1/4・1/e
#[test]
fn a_moving_peak_is_not_uniform_convergence() {
    check(
        "偽 | @unif(((n*x)/(1+n^2*x^2)),(0),x,0,1)
         偽 | @unif((n*x*exp(-n*x)),(0),x,0,1)
         偽 | @unif((n^2*x*exp(-n*x)),(0),x,0,1)
         偽 | @unif((n*x*(1-x)^n),(0),x,0,1)
         偽 | @unif((x^n*(1-x^n)),(0),x,0,1)
         偽 | @unif((n*abs(x-1/3)*exp(-n*abs(x-1/3))),(0),x,0,1)
         偽 | @unif((x^n),(0),x,0,1)
         ≠偽 | @unif((x^n*(1-x)),(0),x,0,1)
         ≠偽 | @unif((sin(n*x)/n),(0),x,0,1)
         ≠偽 | @unif((x/n),(0),x,0,1)",
    );
    // 端と停留点の値の極限で決まれば真。決まらない形は、点の見本だけで「真」とは言わない
    let read = |row: &str| sets::Sets::new().read(row).unwrap();
    assert!(read("@unif((x/n),(0),x,0,1)").starts_with("成り立つ（真）"));
    assert!(read("@unif((sqrt(x^2+1/n)-x),(0),x,0,1)").starts_with("成り立つ（真）"));
    let k = read("@unif((ln(1+x^2/n)),(0),x,0,1)");
    assert!(k.starts_with("調べた点では成り立つ") && !k.contains("（真）"), "{k}");
}

/// A5: 2^53 を超える整数・桁の長い小数・漸化式の項
#[test]
fn numbers_beyond_f64_are_not_rounded_into_an_answer() {
    check(
        "真 | @forall(x) x+2^64=x+18446744073709551616
         ≠真 | @forall(x) x+2^64=x+18446744073709551617
         真 | @forall(x) x+3^40=x+12157665459056928801
         真 | @forall(x) x+30!=x+265252859812191058636308480000000
         ≠真 | @forall(x) x+12345678901234567891=x+12345678901234567890
         ≠真 | @forall(x) x*0+1.00000000000000001=1
         ≠真 | @forall(x) exp(x)+12345678901234567891=exp(x)+12345678901234567890
         ≠真 | @exists(x) exp(x)*0+1.00000000000000001=1
         ≠偽 | @forall(x) sin(x)*0+1.00000000000000001>1
         ≠真 | @forall(x) x*0+0.1234567890123456789=0.12345678901234567
         真 | @exists(n∈ℤ∩[9007199254740992,9007199254740994]) n=2^53+1
         真 | a1=3 ; a_(n+1)=3a_(n) ; @forall(x) x+a_(34)=x+3^34
         真 | a1=3 ; a_(n+1)=3a_(n) ; @forall(x) x+a_(40)=x+3^40
         真 | b1=1 ; b_(k+1)=(k+1)*b_(k) ; @forall(x) x+b_(25)=x+25!
         真 | a1=3 ; a_(n+1)=3a_(n) ; @forall(x) x+@sum(k,1,40) a_(k)=x+(3^41-3)/2
         ≠偽 | a1=3 ; a_(n+1)=2a_(n)+3^n ; @forall(n∈ℕ) 30*a_(n)+5>10*a_(n+1)
         真 | @forall(x) x+2^64=x+2^64
         真 | @forall(x) x+2^50=x+1125899906842624
         真 | @forall(x) x+0.1+0.2=x+0.3",
    );
}

/// A10: 量化の無い行。あふれた ∞ どうし・余り・大きい整数
#[test]
fn claims_compare_large_values_exactly() {
    check(
        "偽 | 10^400=10^500
         偽 | 200!=300!
         ≠真 | e^1000=e^1001
         真 | 10^400<10^500
         真 | 200!<300!
         ≠偽 | e^1000<e^1001
         真 | 10^400=10^400
         真 | mod(3^100,7)=4
         真 | mod(10^20+1,3)=2
         真 | mod(2^200,5)=1
         偽 | 2^64=18446744073709551617
         真 | 2^64=18446744073709551616
         偽 | 12345678901234567891=12345678901234567890
         偽 | 9007199254740993=9007199254740992
         偽 | e^(π*sqrt(163))=262537412640768744
         真 | e^(π*sqrt(163))<262537412640768744
         真 | 2^10=1024
         真 | mod(17,5)=2",
    );
}

/// A13: 小数があっても、大小も = も書いてあるとおりに（2026-12-26 に利用者が決めた。丸めた値なら ≈）
#[test]
fn an_order_with_decimals_is_strict() {
    check(
        "真 | 0.9999999999<1
         真 | 1.0000000001>1
         偽 | 1.0000000001<=1
         偽 | 1<1
         真 | 0.1+0.2<=0.3
         真 | @int(x,0,1) x^2<0.3333333334
         真 | sqrt(2)<1.4142135624
         偽 | 1.0000000001=1
         真 | 1.0000000001≈1
         偽 | sqrt(2)=1.4142135624
         真 | sqrt(2)≈1.4142135624
         真 | sqrt(2)≠1.4142135624
         偽 | @sum(n,1,∞) 1/n^2=1.644934066
         真 | @sum(n,1,∞) 1/n^2≈1.644934066
         真 | @sum(n,1,∞) 1/4^n*0.75=0.25
         ≠真 | @tends((10^(-9)),(0))
         ≠真 | @tends((1/n+10^(-7)),(0))
         ≠真 | @asymp(x,∞,(1.0000001x),(x))
         真 | @asymp(x,∞,(x+1),(x))",
    );
}

/// A12: 右の条件の許す差・取らない端
#[test]
fn inclusion_does_not_reject_a_point_inside_the_margin() {
    check(
        "≠偽 | ⦃(x,y)∣x=y⦄⊂⦃(x,y)∣abs(x-y)<10^(-12)⦄
         ≠偽 | [0,1]×[0,1]⊂⦃(x,y)∣x+y<2.0000000001⦄
         ≠偽 | ⦃(x,y)∣x^2+y^2=1⦄⊂⦃(x,y)∣x^2+y^2<1.0000000001⦄
         ≠偽 | ⦃(x,y)∣x^2+y^2=1⦄⊂⦃(x,y)∣x^2+y^2>0.9999999999⦄
         ≠偽 | ⦃(x,y)∣x^2+y^2=1⦄⊂⦃(x,y)∣x^2+y^2≠1.0000000001⦄
         偽 | ⦃(x,y)∣x^2+y^2=1⦄⊂⦃(x,y)∣x^2+y^2<1⦄
         偽 | ⦃(x,y)∣x^2+y^2=1⦄⊂⦃(x,y)∣x^2+y^2=1.0000000001⦄
         偽 | [0,1]×[0,1]⊂⦃(x,y)∣x+y<2⦄
         真 | ⦃atan(t)∣t∈ℝ⦄=(-π/2,π/2)
         偽 | ⦃atan(t)∣t∈ℝ⦄=[-π/2,π/2]
         真 | ⦃t/(1+abs(t))∣t∈ℝ⦄=(-1,1)
         ≠偽 | ⦃mod(t,2)∣t∈ℝ⦄=[0,2)
         ≠真 | ⦃mod(t,2)∣t∈ℝ⦄=[0,2]
         ≠偽 | ⦃t-floor(t)∣t∈ℝ⦄⊂[0,1]
         ≠偽 | ⦃t-floor(t)∣t∈ℝ⦄=[0,1)
         ≠偽 | ⦃2t-floor(2t)∣t∈ℝ⦄=[0,1)
         ≠真 | ⦃t-floor(t)∣t∈ℝ⦄=[0,1]
         ≠真 | ⦃x∣x^2<=2⦄=[-1.41421356237309,1.41421356237309]
         真 | ⦃x∣x^2<=2⦄=[-sqrt(2),sqrt(2)]
         偽 | ⦃x∣x^2<=2⦄⊂⦃x∣x^2<2⦄",
    );
}

/// 開けない積分のある文も、待たされずに答える（前は、入れてみる数ごとに数値で積分して終わらなかった）
#[test]
fn an_integral_that_cannot_be_opened_does_not_stall() {
    let read = |row: &str| sets::Sets::new().read(row).unwrap();
    let k = read("@forall(m∈ℕ) @forall(n∈ℕ) @int(t,0,1) exp(sin(m*t)*cos(n*t^2))>0");
    // e^{sin·cos} ≥ 1/e なので、真。区間の計算で決まるか、決められないと言う
    assert!((k.contains("決められません") || k.contains("（真）")) && !k.contains("（偽）"), "{k}");
    // 三角関数の積は開ける（文書 33）。m = −n なら、sin t · sin(−t) の積分は −π
    let k = read("@forall(m∈ℤ) @forall(n∈ℤ) m≠n⇒@int(t,0,2π) sin(m*t)sin(n*t)=0");
    assert!(k.contains("（偽）") && k.contains("m = 1、n = -1"), "{k}");
}

/// 有理数の変数だけの係数の 1 次方程式は、係数が 0 でなければ有理数の解を持つ
#[test]
fn a_linear_equation_over_the_rationals() {
    check(
        "真 | @forall(a∈ℚ∖(⦃0⦄)) @exists(b∈ℚ) a*b=1
         真 | @forall(a∈ℚ) @forall(b∈ℚ) a≠b⇒@exists(c∈ℚ) a*c-b*c=a+b
         偽 | @forall(a∈ℚ) @exists(b∈ℚ) a*b=1
         偽 | @forall(a∈ℚ∖(⦃0⦄)) @exists(b∈ℚ) a*b=1∧b>0
         偽 | @forall(a∈ℚ∖(⦃0⦄)) @exists(b∈ℤ) a*b=1
         ≠真 | @forall(a∈ℝ∖(⦃0⦄)) @exists(b∈ℚ) a*b=1",
    );
}
