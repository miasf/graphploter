//! 有理関数の積分（計画 `docs/plan-exact-areas.md` の IG1 の完了の条件）。
//!
//! どの答えも、微分して元の有理関数に戻ることを記号で（`check_symbolic`: 根号の係数の有理関数の差がちょうど 0）と
//! 数値で（`check_numeric`: いくつかの点で原始関数の値の中心差分と元の値が一致）確かめる

use graph_core::eval::Params;
use graph_core::exact::num::{Int, Rat};
use graph_core::exact::poly::Poly;
use graph_core::exact::rational_int::{check_numeric, check_symbolic, integrate_rational, RationalIntegral, Symbolic};
use graph_core::exact::{evaluate, Budget, Outcome};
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

fn p(c: &[i64]) -> Poly {
    Poly::new(c.iter().map(|&a| Rat::from(Int::from(a))).collect())
}

/// 積分して、記号と数値で確かめる
fn verified(num: &Poly, den: &Poly) -> RationalIntegral {
    timed(num, den).0
}

/// [`verified`] と、積分・記号の確かめ・数値の確かめの時間（秒）
fn timed(num: &Poly, den: &Poly) -> (RationalIntegral, [f64; 3]) {
    let t0 = std::time::Instant::now();
    let r = integrate_rational(num, den, "x", &Budget::new(5_000_000)).unwrap_or_else(|e| panic!("{num:?}/{den:?}: {e:?}"));
    let t1 = std::time::Instant::now();
    assert_eq!(check_symbolic(&r.term, &r.sums, num, den, "x"), Symbolic::Zero, "{num:?}/{den:?} → {:?} {:?}", r.term, r.sums);
    let t2 = std::time::Instant::now();
    check_numeric(&r.term, &r.sums, num, den, "x").unwrap_or_else(|e| panic!("{num:?}/{den:?} → {:?} {:?}: {e}", r.term, r.sums));
    let t3 = std::time::Instant::now();
    (r, [(t1 - t0).as_secs_f64(), (t2 - t1).as_secs_f64(), (t3 - t2).as_secs_f64()])
}

#[test]
fn completion_examples() {
    // ∫ x/(x² − 3x + 2) = 2 ln|x − 2| − ln|x − 1|
    assert_eq!(latex("@int(x) x/(x^2-3x+2)"), r"2\ln\left|x-2\right|-\ln\left|x-1\right|+C");
    verified(&p(&[0, 1]), &p(&[2, -3, 1]));
    // ∫ 1/(x³ + 1) = ⅓ ln|x + 1| − ⅙ ln(x² − x + 1) + (1/√3) arctan((2x − 1)/√3)
    let l = latex("@int(x) 1/(x^3+1)");
    for piece in [r"\ln\left|x+1\right|", r"\ln\left(x^{2}-x+1\right)", r"\arctan", r"2x-1", r"\sqrt{3}"] {
        assert!(l.contains(piece), "{l} に {piece} がありません");
    }
    verified(&p(&[1]), &p(&[1, 0, 0, 1]));
    // ∫ 1/(x⁴ + 1) は実数の形（ln と arctan。根の和・虚数を使わない）
    let l = latex("@int(x) 1/(x^4+1)");
    assert!(l.contains(r"\arctan") && l.contains(r"\ln") && l.contains(r"\sqrt{2}"), "{l}");
    assert!(!l.contains(r"\sum") && !l.replace(r"\right", "").contains('i'), "{l}");
    let r = verified(&p(&[1]), &p(&[1, 0, 0, 0, 1]));
    assert!(r.sums.is_empty());
}

#[test]
fn hermite_and_school_forms() {
    // 多項式の部分と部分分数: x⁴/(x² − 1) = x² + 1 + 1/(x² − 1)
    let l = latex("@int(x) x^4/(x^2-1)");
    assert!(l.contains(r"\frac{x^{3}}{3}") && l.contains(r"\ln"), "{l}");
    verified(&p(&[0, 0, 0, 0, 1]), &p(&[-1, 0, 1]));
    // Hermite の簡約: ∫ 1/(x² + 1)² = x/(2(x² + 1)) + ½ arctan x
    let l = latex("@int(x) 1/(x^2+1)^2");
    assert!(l.contains(r"\arctan x") && l.contains(r"x^{2}+1"), "{l}");
    verified(&p(&[1]), &p(&[1, 0, 2, 0, 1]));
    // 3 乗: ∫ 1/(x² + 1)³
    verified(&p(&[1]), &p(&[1, 0, 1]).pow(3));
    // 実根が無理数の 2 次式: ∫ 1/(x² − 2) = (√2/4) ln|x − √2| − (√2/4) ln|x + √2|
    let l = latex("@int(x) 1/(x^2-2)");
    assert!(l.contains(r"\sqrt{2}") && l.contains(r"\ln"), "{l}");
    verified(&p(&[1]), &p(&[-2, 0, 1]));
    // 留数が有理数の既約な 3 次: ∫ x²/(x³ − 2) = ⅓ ln|x³ − 2|
    assert_eq!(latex("@int(x) x^2/(x^3-2)"), r"\frac{\ln\left|x^{3}-2\right|}{3}+C");
    // 4 次の既約な分母で、留数が 2 次の無理数: ∫ x/(x⁴ + 1) = ½ arctan x²
    let l = latex("@int(x) x/(x^4+1)");
    assert!(l.contains(r"\arctan") && !l.contains(r"\sum"), "{l}");
    verified(&p(&[0, 1]), &p(&[1, 0, 0, 0, 1]));
    // ∫ 1/(x⁴ − 10x² + 1)（根は ±√2 ± √3）
    verified(&p(&[1]), &p(&[1, 0, -10, 0, 1]));
    // ∫ 1/(x⁶ + 1)（x⁴ − x² + 1 の根は Q(i, √3) の中）
    let r = verified(&p(&[1]), &p(&[1, 0, 0, 0, 0, 0, 1]));
    assert!(r.sums.is_empty());
}

#[test]
fn root_sums() {
    // 留数を根号で書けない: ∫ 1/(x³ + x + 1) は分母の根の和
    let l = latex("@int(x) 1/(x^3+x+1)");
    assert_eq!(l, r"\sum_{\omega^{3}+\omega+1=0}\frac{\ln\left(x-\omega\right)}{3\omega^{2}+1}+C");
    let r = verified(&p(&[1]), &p(&[1, 1, 0, 1]));
    assert_eq!(r.sums.len(), 1);
    // 式で書ける部分と根の和が混ざる: ∫ 1/((x − 1)(x³ + x + 1))
    let l = latex("@int(x) 1/((x-1)(x^3+x+1))");
    assert!(l.contains(r"\ln\left|x-1\right|") && l.contains(r"\sum"), "{l}");
    verified(&p(&[1]), &p(&[-1, 1]).mul(&p(&[1, 1, 0, 1])));
    // 4 次の 4 乗根: ∫ 1/(x⁴ − 2)
    verified(&p(&[1]), &p(&[-2, 0, 0, 0, 1]));
    // 重なった因数の Hermite の簡約の後の根の和: ∫ 1/(x³ + x + 1)²
    verified(&p(&[1]), &p(&[1, 1, 0, 1]).pow(2));
}

/// 乱数の有理関数（決まった種の線形合同法）
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
}

#[test]
fn random_rational_functions_differentiate_back() {
    let mut g = Lcg(20261204);
    let (mut with_sums, mut real_forms) = (0, 0);
    let mut total = [0.0f64; 3];
    let mut slow = Vec::new();
    let start = std::time::Instant::now();
    for case in 0..200 {
        // 分母: 1 次・2 次・3 次・4 次の因数を 1〜3 個、重なり 1〜3（次数 8 まで）
        let mut den = p(&[g.int(1, 3)]);
        for _ in 0..g.int(1, 3) {
            let f = match g.int(0, 5) {
                0 | 1 => p(&[g.int(-3, 3), 1]),
                2 | 3 => p(&[g.int(-3, 3), g.int(-3, 3), 1]),
                4 => p(&[g.int(-3, 3), g.int(-3, 3), g.int(-2, 2), 1]),
                _ => p(&[g.int(-3, 3), 0, g.int(-3, 3), 0, 1]),
            };
            let k = if g.int(0, 3) == 0 { g.int(2, 3) } else { 1 };
            let fk = f.pow(k as u32);
            if den.deg() + fk.deg() > 8 {
                continue;
            }
            den = den.mul(&fk);
        }
        if den.deg() < 1 {
            den = den.mul(&p(&[g.int(-3, 3), 1]));
        }
        let mut num = Poly::new((0..=g.int(0, den.deg() + 1)).map(|_| Rat::from(Int::from(g.int(-4, 4)))).collect());
        if num.is_zero() {
            num = p(&[1]);
        }
        let (r, t) = timed(&num, &den);
        for k in 0..3 {
            total[k] += t[k];
        }
        slow.push((t.iter().sum::<f64>(), case, t, format!("{num:?} / {den:?}")));
        if r.sums.is_empty() {
            real_forms += 1;
        } else {
            with_sums += 1;
        }
    }
    slow.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    eprintln!(
        "乱数の有理関数 200 個: 式で書けた {real_forms} 個、根の和を含む {with_sums} 個（{:.1} s。積分 {:.2} s・記号の確かめ {:.2} s・数値の確かめ {:.2} s）",
        start.elapsed().as_secs_f64(),
        total[0],
        total[1],
        total[2]
    );
    for (s, case, t, what) in slow.iter().take(5) {
        eprintln!("  遅い {case}: {s:.3} s {t:?} {}", &what[..what.len().min(200)]);
    }
    assert_eq!(real_forms + with_sums, 200);
}

#[test]
fn exact_forms() {
    // 画面に出る形（ふつうの教科書の形に近いこと）。違う行を全部出す
    let mut bad = Vec::new();
    for (src, want) in [
        ("@int(x) x^4/(x^2-1)", r"\frac{x^{3}}{3}+x+\frac{1}{2}\ln\left|\frac{x-1}{x+1}\right|+C"),
        ("@int(x) 1/(x^2+1)^2", r"\frac{x}{2\left(x^{2}+1\right)}+\frac{\arctan x}{2}+C"),
        // IG0: EX9 の簡約は書き出しが短いときだけ（前は \left(3x^{2}+5\right)x）
        ("@int(x) 1/(x^2+1)^3", r"\frac{3x^{3}+5x}{8\left(x^{2}+1\right)^{2}}+\frac{3\arctan x}{8}+C"),
        // IG0: 数の根号を文字の前に（前は \left(2x-1\right)\sqrt{3}、x\sqrt{2}）
        (
            "@int(x) 1/(x^3+1)",
            r"\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x-1\right)}{3}\right)}{3}-\frac{\ln\left(x^{2}-x+1\right)}{6}+\frac{\ln\left|x+1\right|}{3}+C",
        ),
        (
            "@int(x) 1/(x^4+1)",
            r"\frac{\sqrt{2}\arctan\left(\sqrt{2}x-1\right)}{4}+\frac{\sqrt{2}\arctan\left(\sqrt{2}x+1\right)}{4}-\frac{\sqrt{2}\ln\left(x^{2}-\sqrt{2}x+1\right)}{8}+\frac{\sqrt{2}\ln\left(x^{2}+\sqrt{2}x+1\right)}{8}+C",
        ),
        ("@int(x) x/(x^4+1)", r"\frac{\arctan\left(x^{2}\right)}{2}+C"),
        ("@int(x) 1/(x^2+x+1)", r"\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{3}+C"),
        ("@int(x) (2x+3)/(x^2+2x+5)", r"\frac{1}{2}\arctan\left(\frac{x+1}{2}\right)+\ln\left(x^{2}+2x+5\right)+C"),
        ("@int(x) 1/(2x^2+2x+1)", r"\arctan\left(2x+1\right)+C"),
        // IG0: 分子が分母の微分なら対数微分の形（前は部分分数の \ln\left(x^{2}+1\right)+\ln\left|x\right|）
        ("@int(x) (3x^2+1)/(x^3+x)", r"\ln\left|x^{3}+x\right|+C"),
        ("@int(x) 1/(x(x^2+1)^2)", r"\frac{1}{2\left(x^{2}+1\right)}-\frac{\ln\left(x^{2}+1\right)}{2}+\ln\left|x\right|+C"),
        // 1 次の因数の重なり: 分数を重ねない（前は \frac{-x-\frac{1}{2}}{(x-1)^2}）
        ("@int(x) (x+2)/(x-1)^3", r"-\frac{2x+1}{2\left(x-1\right)^{2}}+C"),
        ("@int(x) 1/(x^2-2)", r"\frac{\sqrt{2}\ln\left|x-\sqrt{2}\right|-\sqrt{2}\ln\left|x+\sqrt{2}\right|}{4}+C"),
        ("@int(x) x^2/(x^3+x+1)", r"\sum_{\omega^{3}+\omega+1=0}\frac{\omega^{2}\ln\left(x-\omega\right)}{3\omega^{2}+1}+C"),
        ("@int(x) 1/(x^4-2)", r"\sum_{\omega^{4}-2=0}\frac{\ln\left(x-\omega\right)}{4\omega^{3}}+C"),
    ] {
        let got = latex(src);
        if got != want {
            bad.push(format!("{src}\n  出た: {got}\n  表:   {want}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn big_coefficient_residues() {
    // 分母 3(x − 3)(x³ + x² + x − 1)(x⁴ + 3x² + 1)。x⁴ + 3x² + 1 の部分の留数の 4 次式の分解方程式の係数が 26 桁:
    // 約数の組を並べずに有理数の根を探す（前は 15 秒かかって、この部分も根の和になった）。根の和は 3 次の因数の分だけ
    let num = p(&[3, 2, -3, -1, 1, -2, 2, 3, 2, -2]);
    let den = p(&[9, -12, 21, -42, -6, -30, 3, -6, 3]);
    let t0 = std::time::Instant::now();
    let r = verified(&num, &den);
    assert!(r.sums.len() == 1 && r.sums[0].poly == p(&[-1, 1, 1, 1]), "{:?}", r.sums);
    assert!(t0.elapsed().as_secs_f64() < 5.0, "{:?}", t0.elapsed());
}
