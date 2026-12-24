//! 数論の関数（文書 36 の RG3）: φ・μ・Λ・σ_k・d・ω・Ω・素数の個数・ルジャンドルとヤコビの記号。答えは手計算。
//! 式は計算エンジンの文（`latexToText` の出力）

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

fn evaluate(defs: &[&str], params: &[(&str, f64)], row: &str) -> graph_core::exact::Report {
    let params: Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut rows = [row.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
    graph_core::exact::evaluate(&rows[0], &params)
}

#[track_caller]
fn exact(defs: &[&str], params: &[(&str, f64)], row: &str) -> String {
    let r = evaluate(defs, params, row);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: {:?}", r.outcome);
    r.latex
}

/// 1 文字の書き方と、長い名前
#[test]
fn letters_and_names() {
    for (row, want) in [
        ("phi (12)", "4"),
        ("phi (1)", "1"),
        ("mu (6)", "1"),
        ("mu (30)", "-1"),
        ("mu (12)", "0"),
        ("{Lambda} (8)", r"\ln2"),
        ("{Lambda} (12)", "0"),
        ("{sigma}_2(12)", "210"),
        ("sigma (12)", "28"),
        ("d(12)", "6"),
        ("{omega} (12)", "2"),
        ("{Omega} (12)", "3"),
        ("moebius (30)", "-1"),
        ("mangoldt (9)", r"\ln3"),
        ("divisorSigma (0,12)", "6"),
        ("divisorSigma (-1,6)", "2"),
        ("primepi (100)", "25"),
        ("primepi (10.5)", "4"),
        ("legendreSymbol (3,7)", "-1"),
        ("legendreSymbol (2,7)", "1"),
        ("legendreSymbol (14,7)", "0"),
        ("jacobiSymbol (2,15)", "1"),
        ("phi (2*3)+1", "3"),
        ("phi (12)^(2)", "16"),
        // 2 つの関数の入れ子 φ(φ(12)) = φ(4)
        ("phi ( phi (12))", "2"),
    ] {
        assert_eq!(exact(&[], &[], row).replace(' ', ""), want.replace(' ', ""), "{row}");
    }
    assert_eq!(exact(&[], &[("k", 3.0)], "{sigma}_(k)(4)"), "73");
    assert_eq!(exact(&[], &[("n", 10.0)], "phi (n)"), "4");
}

/// 大きい数も厳密に: φ(2^64) = 2^63、σ(2^64) = 2^65 − 1
#[test]
fn beyond_doubles() {
    assert_eq!(exact(&[], &[], "phi (2^(64))"), "9223372036854775808");
    assert_eq!(exact(&[], &[], "sigma (2^(64))"), "36893488147419103231");
}

/// 値の無い引数（0・負の数・整数でない数・素数でない分母）に値を出さない
#[test]
fn undefined_arguments() {
    for row in ["phi (0)", "mu (0)", "mu (-6)", "d(0)", "legendreSymbol (2,15)", "legendreSymbol (1,2)", "jacobiSymbol (3,8)", "moebius (2.5)"] {
        assert!(!matches!(evaluate(&[], &[], row).outcome, Outcome::Found(_)), "{row}");
        if let Ok(v) = graph_core::equation::eval_constant(row) {
            assert!(v.is_nan(), "{row}: {v}");
        }
    }
}

/// 教科書の定義の行と同じ答え。値を 1 つずらした・条件を変えた偽の文も
#[test]
fn definitions_agree() {
    let s = Sets::new();
    truths(&s, &[
        ("@sumset(d; d∣12) phi (d)=12", true),
        ("@sumset(d; d∣12) phi (d)=11", false),
        ("@sumset(d; d∣12) mu (d)=0", true),
        ("@sumset(d; d∣1) mu (d)=1", true),
        ("@sumset(d; d∣12) mu (d)=1", false),
        ("@sumset(d; d∣12) mu (d)((12)/(d))= phi (12)", true),
        ("@sumset(d; d∣12) mu (((12)/(d)))d= phi (12)", true),
        ("@sumset(d; d∣12) mu (d)d= phi (12)", false),
        ("@sumset(d; d∣60) d^(2)= {sigma}_2(60)", true),
        ("@sumset(d; d∣60) d^(2)= {sigma}_3(60)", false),
        ("@sumset(d; d∣60) 1=d(60)", true),
        ("@sumset(k; 1<=k<=60, gcd (k,60)=1) 1= phi (60)", true),
        ("@sumset(k; 1<=k<60, gcd (k,60)=2) 1= phi (60)", false),
        ("@sumset(p; p<=30) 1= primepi (30)", true),
        ("@sumset(p; p<29) 1= primepi (30)", false),
        // 乗法的: φ(4·9) = φ(4)φ(9)、φ(4·6) ≠ φ(4)φ(6)
        ("phi (4*9)= phi (4) phi (9)", true),
        ("phi (4*6)= phi (4) phi (6)", false),
        // 相互法則 (3/7)(7/3) = (−1)^{(3−1)/2 (7−1)/2}
        (" legendreSymbol (3,7) legendreSymbol (7,3)=(-1)^(1*3)", true),
        (" legendreSymbol (5,7) legendreSymbol (7,5)=-1", false),
        // オイラーの規準 (3/7) ≡ 3³ (mod 7)、(3/7) ≡ 3² (mod 7) は偽
        ("mod(( legendreSymbol (3,7))-(3^(3)),7)=0", true),
        ("mod(( legendreSymbol (3,7))-(3^(2)),7)=0", false),
    ]);
}

/// 同じ名前の行・スライダー・測度があれば、そちら。整数の式でない引数は、今までどおりの掛け算（決めていない名前の誤り）
#[test]
fn own_names_come_first() {
    assert_eq!(exact(&["phi (n)=n+1"], &[], "phi (12)"), "13");
    assert_eq!(exact(&[], &[("phi", 0.5)], "phi (12)"), "6");
    assert_eq!(exact(&[], &[("mu", 2.0)], "mu (6)"), "12");
    assert_eq!(exact(&[], &[("d", 3.0)], "d(12)"), "36");
    assert_eq!(exact(&[], &[("sigma", 2.0)], "sigma (12)"), "24");
    assert_eq!(exact(&[], &[("sigma2", 2.0)], "{sigma}_2(12)"), "24");
    assert_eq!(exact(&["d(n)=n+5"], &[], "d(4)"), "9");
    // 同じ行で数の文字に使っていれば、掛け算: Σ_{d∣6} d·7 = 12·7
    assert_eq!(exact(&[], &[], "@sumset(d; d∣6) d(6+1)"), "84");
    // 添字の文字が届くのは、その和の中だけ
    assert_eq!(exact(&[], &[], "@sumset(d; d∣6) 1+d(6)"), "8");
    assert_eq!(exact(&[], &[], "@sumset(d; d∣6) (d+1)(d)"), "62");
    let s = Sets::new();
    truths(&s, &[("d(6)= @sumset(d; d∣6) 1", true), ("d(6)= @sumset(d; d∣6) d(1)", false)]);
    for row in ["y= phi (x)", "y=d(x+1)", "y= {omega} (t)", "d(1.5)", "y= mu (x)"] {
        let e = s.read(row).expect_err(row);
        assert!(e.contains("使えません"), "{row}: {e}");
    }
    // 名前の無い読み方は、行の下に書く
    graph_core::ellipsis::take_readings();
    s.read("phi (12)").unwrap();
    let got: Vec<String> = graph_core::ellipsis::take_readings().into_iter().map(|r| r.latex).collect();
    assert!(got.iter().any(|t| t.starts_with(r"\varphi\ ") && t.contains("オイラーの φ 関数")), "{got:?}");
    s.read("{Omega} (12)").unwrap();
    let got: Vec<String> = graph_core::ellipsis::take_readings().into_iter().map(|r| r.latex).collect();
    assert!(got.iter().any(|t| t.starts_with(r"\Omega\ ")), "{got:?}");
}
