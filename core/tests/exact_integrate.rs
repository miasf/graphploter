//! 積分（計画 `docs/plan-exact-areas.md` の IG0〜IG2 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

mod common;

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
fn antiderivatives() {
    assert_eq!(latex("@int(x) x^2 e^x"), r"\left(x^{2}-2x+2\right)e^{x}+C");
    assert_eq!(latex("@int(x) x ln(x)"), r"\frac{x^{2}\ln x}{2}-\frac{x^{2}}{4}+C");
    assert_eq!(latex("@int(x) sin(x)^3"), r"\frac{\cos^{3} x}{3}-\cos x+C");
    assert_eq!(latex("@int(x) e^x sin(x)"), r"\frac{e^{x}\left(\sin x-\cos x\right)}{2}+C");
    assert_eq!(latex("@int(x) 1/(x ln(x))"), r"\ln\left|\ln x\right|+C");
    assert_eq!(latex("@int(x) x/(x^2-3x+2)"), r"2\ln\left|x-2\right|-\ln\left|x-1\right|+C");
    // 有理関数（IG1）: 1/(x³ + 1) は ln と arctan
    let l = latex("@int(x) 1/(x^3+1)");
    assert!(l.contains(r"\arctan") && l.contains(r"\ln\left|x+1\right|"), "{l}");
    // 1/(x⁴ + 1) は有理数の上で分解できない 4 次だが、留数が Q(i, √2) の中なので ln と arctan の実数の形（IG1 の Rothstein–Trager と Rioboo。
    // 前は「見つからない」だった）
    let l = latex("@int(x) 1/(x^4+1)");
    assert!(l.contains(r"\arctan") && l.contains(r"\ln") && !l.contains(r"\sum"), "{l}");
}

/// IG0 の完了の条件の 9 つの例（文書 8）。答えの形は教科書の形（D5）
#[test]
fn ig0_examples() {
    for (src, want) in [
        ("@int(x) x^2 e^x", r"\left(x^{2}-2x+2\right)e^{x}+C"),
        ("@int(x) x ln(x)", r"\frac{x^{2}\ln x}{2}-\frac{x^{2}}{4}+C"),
        ("@int(x) sin(x)^3", r"\frac{\cos^{3} x}{3}-\cos x+C"),
        ("@int(x) e^x sin(x)", r"\frac{e^{x}\left(\sin x-\cos x\right)}{2}+C"),
        ("@int(x) sqrt(1-x^2)", r"\frac{x\sqrt{1-x^{2}}+\arcsin x}{2}+C"),
        ("@int(x) 1/sqrt(x^2+1)", r"\ln\left(x+\sqrt{x^{2}+1}\right)+C"),
        ("@int(x) x sqrt(x^2+1)", r"\frac{\left(x^{2}+1\right)^{\frac{3}{2}}}{3}+C"),
        ("@int(x) 1/(x ln(x))", r"\ln\left|\ln x\right|+C"),
        ("@int(x) 1/cos(x)", r"\ln\left|\frac{1}{\cos x}+\tan x\right|+C"),
    ] {
        assert_eq!(latex(src), want, "{src}");
    }
}

/// 規則ごとの例（置換・部分積分・三角関数のべき・Bioche・根号の置換・未定係数法・t = tan(x/2)・双曲線関数）
#[test]
fn ig0_rules() {
    for (src, want, rule) in [
        ("@int(x) x e^(x^2)", r"\frac{e^{x^{2}}}{2}+C", "置換（中身の微分が外にある）"),
        ("@int(x) e^sqrt(x)", r"2\left(\sqrt{x}-1\right)e^{\sqrt{x}}+C", "置換（中身の微分が外にある）"),
        ("@int(x) x^2 sin(x)", r"-x^{2}\cos x+2x\sin x+2\cos x+C", "部分積分"),
        ("@int(x) arcsin(x)", r"x\arcsin x+\sqrt{1-x^{2}}+C", "部分積分"),
        ("@int(x) sin(x)^2 cos(x)^3", r"\frac{\sin^{3} x}{3}-\frac{\sin^{5} x}{5}+C", "三角関数のべき"),
        ("@int(x) sin(2x) cos(3x)", r"\frac{\cos x}{2}-\frac{\cos 5x}{10}+C", "三角関数の積を和に"),
        ("@int(x) tan(x)^3", r"\frac{\tan^{2} x}{2}+\ln\left|\cos x\right|+C", "Bioche"),
        ("@int(x) 1/cos(x)^3", r"\frac{\sin x}{2\cos^{2} x}+\frac{1}{2}\ln\left|\frac{1}{\cos x}+\tan x\right|+C", "Bioche"),
        ("@int(x) 1/(2+cos(x))", r"\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}\tan\left(\frac{x}{2}\right)}{3}\right)}{3}+C", "tan(x/2)"),
        ("@int(x) x sqrt(x+1)", r"\frac{2\left(x+1\right)^{\frac{5}{2}}}{5}-\frac{2\left(x+1\right)^{\frac{3}{2}}}{3}+C", "1 次式の置換"),
        ("@int(x) x^2/sqrt(1-x^2)", r"\frac{\arcsin x-x\sqrt{1-x^{2}}}{2}+C", "未定係数法"),
        ("@int(x) 1/(x sqrt(x^2-1))", r"\arctan\left(\sqrt{x^{2}-1}\right)+C", "置換（中身の微分が外にある）"),
        ("@int(x) x/sqrt(1-x^4)", r"\frac{\arcsin\left(x^{2}\right)}{2}+C", "置換（中身の微分が外にある）"),
        ("@int(x) x^2 ln(x+1)", r"\frac{\left(x^{3}+1\right)\ln\left(x+1\right)}{3}-\frac{x^{3}}{9}+\frac{x^{2}}{6}-\frac{x}{3}+C", "部分積分"),
        ("@int(x) e^x/(1+e^(2x))", r"\arctan\left(e^{x}\right)+C", "e^(hx)"),
        ("@int(x) sinh(x)^2", r"\frac{\sinh 2x}{4}-\frac{x}{2}+C", "双曲線関数"),
        ("@int(x) cot(x)", r"\ln\left|\sin x\right|+C", "基本の関数の表"),
    ] {
        let params = Params::new();
        let _d = expand::install(expand::Defs::parse("", &params));
        let r = evaluate(src, &params);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
        assert_eq!(r.latex, want, "{src}");
        assert!(r.rules.iter().any(|n| n.contains(rule)), "{src}: 規則 {rule} が無い {:?}", r.rules);
    }
}

/// 値で確かめる点 $\frac{n}{d}$（定義域が $|x| < \frac12$・$x > \frac{25}{2}$ などでも 3 点以上が入るように）
const POINTS: &[(i64, u64)] = &[
    (3, 7), (5, 8), (4, 5), (7, 5), (11, 5), (13, 4), (-2, 3), (-9, 4),
    (1, 7), (-1, 7), (1, 3), (-3, 7), (1, 5), (2, 9),
    (9, 2), (17, 3), (13, 2), (-9, 2), (-17, 3), (31, 4), (-31, 4), (27, 2), (29, 2), (101, 4),
];

/// 例題の表（`exact_cases/antiderivatives.tsv`）の答えが全部、微分して中身に戻る: 記号で（`zero_test`）と値で（`check::antiderivative_at`）の両方。
/// 「行に追加」の文字列（エンジンの文字列）も読み直して値で確かめる
#[test]
fn ig0_table_differentiates_back() {
    use graph_core::exact::{check, convert_source, zero_test};
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/exact_cases/antiderivatives.tsv")).unwrap();
    let lines: Vec<&str> = text.lines().skip(1).collect();
    // 行ごとに (答えが見つかったか, 誤り)。行は互いに独立なので、CPU の数のスレッドに分けて調べる（1 本で 70 秒かかっていた。2026-12-16）
    let init = || {
        let params = Params::new();
        let d = expand::install(expand::Defs::parse("", &params));
        (params, d)
    };
    let rows = common::in_parallel(&lines, init, |(params, _), line| {
        let mut bad = Vec::new();
        let input = line.split('\t').next().unwrap();
        let r = evaluate(input, params);
        let Outcome::Found(g) = &r.outcome else { return (false, bad) };
        if r.latex.contains(r"\sum") {
            // 分母の根の和（IG1）は式の道では「見つからない」で、rational_int::report が記号と値で確かめて出す（exact_rational_int.rs）
            return (true, bad);
        }
        let (Ok(c), _) = convert_source(input, params) else { panic!("{input}") };
        let (f, x) = c.antiderivative.expect(input);
        // ヘヴィサイド関数の行は、微分に δ(x − a)(G(x) − G(a)) が残り、記号では 0 と示せない（値では段差の外で確かめる）
        let step = input.contains("heaviside") || input.contains("dirac");
        if !step && zero_test::derivative_is(g, &f, &x) != zero_test::Verdict::Zero {
            bad.push(format!("記号: {input} → {}", r.latex));
        }
        // 値は、定義域の狭い中身（$\sqrt{1-4x^2}$・$\frac{1}{x\sqrt{2x-25}}$）でも 3 点以上取れるように、小さい点と大きい点を足して確かめる
        let v = check::antiderivative_at(g, &f, &x, POINTS);
        if v != check::Check::Agree {
            bad.push(format!("値: {input} → {}（{v:?}）", r.latex));
        }
        match convert_source(&r.engine, params) {
            (Ok(e), _) if check::antiderivative_at(&e.term, &f, &x, POINTS) == check::Check::Agree => {}
            other => bad.push(format!("エンジンの文字列: {input} → {}（{:?}）", r.engine, other.0.map(|c| c.term))),
        }
        (true, bad)
    });
    let found = rows.iter().filter(|r| r.0).count();
    let bad: Vec<String> = rows.into_iter().flat_map(|r| r.1).collect();
    assert!(found >= 300, "見つかった答えが {found} 問しかない");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 答えの形（D5）: 表の 1/(1 ± sin)、正の中身の ln に絶対値なし、置換の多項式の項をまとめる、和を 1 本の分数線にまとめない、
/// 次数の高い順、x^k の置換で次数を下げる、根号の係数の順（IG1 の残り: √2 x、根号の和の係数）、対数の中身の分母を払う
#[test]
fn ig0_forms() {
    for (src, want) in [
        ("@int(x) 1/(1+sin(x))", r"\tan x-\frac{1}{\cos x}+C"),
        ("@int(x) (2x+1)/(x^2+x+1)", r"\ln\left(x^{2}+x+1\right)+C"),
        ("@int(x) x^2 ln(x+1)", r"\frac{\left(x^{3}+1\right)\ln\left(x+1\right)}{3}-\frac{x^{3}}{9}+\frac{x^{2}}{6}-\frac{x}{3}+C"),
        ("@int(x) sec(x)^5", r"\frac{\sin x}{4\cos^{4} x}+\frac{3\sin x}{8\cos^{2} x}+\frac{3}{8}\ln\left|\frac{1}{\cos x}+\tan x\right|+C"),
        ("@int(x) tan(x)^3 sec(x)^6", r"\frac{1}{8\cos^{8} x}-\frac{1}{6\cos^{6} x}+C"),
        ("@int(x) x^3 cos(x)", r"x^{3}\sin x+3x^{2}\cos x-6x\sin x-6\cos x+C"),
        ("@int(x) x^4/(x^10+16)", r"\frac{1}{20}\arctan\left(\frac{x^{5}}{4}\right)+C"),
        ("@int(x) x/(x^2+x-1)", r"\frac{5-\sqrt{5}}{10}\ln\left|2x-\sqrt{5}+1\right|+\frac{5+\sqrt{5}}{10}\ln\left|2x+\sqrt{5}+1\right|+C"),
        ("@int(x) (sqrt(x)+1)^8", r"\frac{\left(\sqrt{x}+1\right)^{10}}{5}-\frac{2\left(\sqrt{x}+1\right)^{9}}{9}+C"),
    ] {
        assert_eq!(latex(src), want, "{src}");
    }
    let l = latex("@int(x) 1/(x^4+1)");
    assert!(l.contains(r"\arctan\left(\sqrt{2}x-1\right)") && !l.contains(r"x\sqrt{2}"), "{l}");
    let l = latex("@int(x) 1/(x^4-10x^2+1)");
    assert!(l.starts_with(r"\frac{2\sqrt{3}-3\sqrt{2}}{48}\ln\left|x+\sqrt{2}+\sqrt{3}\right|") && !l.contains(r"\left(-"), "{l}");
}

/// 入れ子の置換で変数の名前がぶつかり、間違った答えを作って値の確かめで捨てていた（$\int\frac{dx}{\sqrt x + \sqrt{x+1}}$。今は「見つからない」）
#[test]
fn ig0_nested_substitution_is_not_rejected() {
    for src in ["@int(x) 1/(sqrt(x) + sqrt(x + 1))", "@int(x) 1/(x+sqrt(x^2+1))", "@int(x) x^2 ln(x+1)"] {
        let (o, _) = run(src);
        assert!(!matches!(o, Outcome::Rejected(_)), "{src}: {o:?}");
    }
}

/// 初等関数で書けない原始関数は「見つからない」と言う（推定を出さない）
#[test]
fn ig0_not_found() {
    for src in ["@int(x) e^(-x^2)", "@int(x) sin(x)/x", "@int(x) 1/ln(x)", "@int(x) sqrt(1+x^3)"] {
        let (o, _) = run(src);
        assert!(matches!(o, Outcome::NotFound(_)), "{src}: {o:?}");
    }
}

#[test]
fn definite() {
    assert_eq!(latex("@int(x,0,π) sin(x)^2"), r"\frac{\pi}{2}");
    assert_eq!(latex("@int(x,1,2) ln(x)"), r"2\ln 2-1");
    assert_eq!(latex("@int(x,0,∞) e^(-x^2)"), r"\frac{\sqrt{\pi}}{2}");
    assert_eq!(latex("@int(x,0,∞) x^3 e^(-x)"), "6");
    assert_eq!(latex("@int(x,-∞,∞) 1/(x^2+1)"), r"\pi");
    assert_eq!(latex("@int(x,0,1) x^2(1-x)^3"), r"\frac{1}{60}");
    assert_eq!(latex("@int(x,0,∞) 1/(1+x^4)"), r"\frac{\sqrt{2}\pi}{4}");
    assert_eq!(latex("@int(x,0,∞) e^(-x) ln(x)"), r"-\gamma");
    assert_eq!(latex("@int(x,0,π/2) sin(x)^4 cos(x)^2"), r"\frac{\pi}{32}");
    assert_eq!(latex("@int(x,0,1) 1/sqrt(x)"), "2");
    assert_eq!(latex("@int(x,0,2π) 1/(2+cos(x))"), r"\frac{2\sqrt{3}\pi}{3}");
    assert_eq!(latex("@int(x,0,∞) sin(x)/x"), r"\frac{\pi}{2}");
    assert_eq!(latex("@int(x,0,1) arctan(x)/x"), "G");
    assert_eq!(latex("@int(x,0,2) abs(x-1)"), "1");
    assert_eq!(latex("@int(x,-1,1) x^5 cos(x)"), "0");
    assert!(matches!(run("@int(x,-1,1) 1/x").0, Outcome::NotExist(_)));
    assert!(matches!(run("@int(x,1,∞) 1/x").0, Outcome::NotExist(_)));
}

/// 厳密値の定積分の値（照らし合わせに通ったものだけ）
fn definite_value(src: &str) -> f64 {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    r.approx.expect("値").0
}

/// 厳密値の道の結果（値でなく、存在しない・見つからないを見るとき）
fn definite_outcome(src: &str) -> Outcome {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    evaluate(src, &params).outcome
}

/// tan(x/2)・tan x の置換で作った原始関数は x = π・π/2 で跳ぶ。区間がそこをまたぐときは、端の値の差をそのまま使わない
#[test]
fn definite_across_tangent_substitution_jump() {
    // 値は mpmath の quad（30 桁）で確かめた。長い区間は極をいくつもまたぐ（[0, 100] は x = π + 2πn の 16 個）
    for (src, want) in [
        ("@int(x,0,4)(1/(2+cos x))", 2.587_755_103_259_047),
        ("@int(x,0,2)(1/(1+sin(x)^2))", 1.332_028_665_119_159),
        ("@int(x,-4,4)(1/(2+cos x))", 5.175_510_206_518_094),
        ("@int(x,0,10)(1/(1+sin(x)^2))", 7.189_057_939_520_886),
        ("@int(x,0,4)(1/(3+cos(2x)))", 1.353_273_136_179_239),
        ("@int(x,0,2)(1/(2+tan(x)^2))", 0.483_101_346_213_963_9),
        ("@int(x,0,100)(1/(2+cos x))", 57.861_779_951_809_71),
    ] {
        let v = definite_value(src);
        assert!((v - want).abs() < 1e-12 * want.max(1.0), "{src}: {v}（正しくは {want}）");
    }
    // π をまたがない区間は今までどおり
    assert_eq!(latex("@int(x,0,3)(1/(2+cos x))"), r"\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}\tan\left(\frac{3}{2}\right)}{3}\right)}{3}");
    assert_eq!(latex("@int(x,0,π)(1/(2+cos x))"), r"\frac{\sqrt{3}\pi}{3}");
    // 極が多すぎる区間は「見つからない」（値を作らない）
    assert!(matches!(definite_outcome("@int(x,0,10^6)(1/(2+cos x))"), Outcome::NotFound(_)));
}

/// 区間の中の符号の変わらない 0（偶数位の 0）で発散する積分は「存在しない（発散）」。有限の値を作らない
#[test]
fn definite_even_order_interior_zero_diverges() {
    for src in ["@int(x,-1,2)(1/(1-cos x))", "@int(x,0,2)(1/(x^4-4x^2+4))", "@int(y,0,1)(@int(x,-1,2)(1/(1-cos x)))"] {
        let o = definite_outcome(src);
        assert!(matches!(o, Outcome::NotExist(_)), "{src}: {o:?}");
    }
}

/// 有理数の偶数重根は、区間が 4 より長くても「有理数でない特異点」で諦めない
#[test]
fn definite_rational_double_root_long_interval() {
    let v = definite_value("@int(x,-5,5)(ln(x^2))");
    assert!((v - (20.0 * 5f64.ln() - 20.0)).abs() < 1e-12, "{v}");
    let o = definite_outcome("@int(x,0,10)(1/(x^2-6x+9))");
    assert!(matches!(o, Outcome::NotExist(_)), "{o:?}");
    // 短い区間は今までどおり
    assert_eq!(latex("@int(x,-2,2)(ln(x^2))"), r"8\ln 2-8");
    let v = definite_value("@int(x,-3,3)(ln(x^2))");
    assert!((v - (12.0 * 3f64.ln() - 12.0)).abs() < 1e-12, "{v}");
}

/// 区間の中の特異点は厳密な値で求める: 無理数の根（√2）・三角関数の 0 の族（π/2 + πn）でも、発散なら「存在しない」、収束なら値。
/// 標本がちょうど 0 に乗る |x| も（前は符号の変わり目と見て「有理数でない特異点」で諦めた）。
/// 方程式の道で解けない分母の偶数位の 0（x² + sin² x）と、根号で表せない根（x⁵ − x − 1）は「見つからない」
#[test]
fn definite_exact_interior_singular_points() {
    for src in ["@int(x,0,2)(tan(x))", "@int(x,0,2)(1/(x^2-2))", "@int(x,0,2)(1/(x-sqrt(2))^2)", "@int(x,0,7)(tan(x)^2)", "@int(x,0,π)(1/(1-cos x))", "@int(x,0.5,4)(1/sin(x))"] {
        let o = definite_outcome(src);
        assert!(matches!(o, Outcome::NotExist(_)), "{src}: {o:?}");
    }
    // 値は mpmath の quad（30 桁）で確かめた
    for (src, want) in [
        ("@int(x,-1,1)(ln(abs(x)))", -2.0),
        ("@int(x,0,2)(1/sqrt(abs(x-1)))", 4.0),
        ("@int(x,0,2)(ln(abs(x^2-2)))", -0.120_804_678_319_187_33),
        ("@int(x,0.5,3)(1/sin(x))", 4.011_427_262_237_158),
    ] {
        let v = definite_value(src);
        assert!((v - want).abs() < 1e-12, "{src}: {v}（正しくは {want}）");
    }
    for src in ["@int(x,-1,2)(1/(x^2+sin(x)^2))", "@int(x,0,2)(1/(x^5-x-1))"] {
        let o = definite_outcome(src);
        assert!(matches!(o, Outcome::NotFound(_)), "{src}: {o:?}");
    }
}

/// f64 では同じになる違う端（1 と 1 + 10^{−20}）を同じとみなして 0 にしない
#[test]
fn definite_ends_closer_than_f64() {
    let v = definite_value("@int(x,1,1+10^(-20))(1)");
    assert!((v - 1e-20).abs() < 1e-32, "{v}");
    let v = definite_value("@int(x,1+10^(-20),1)(1)");
    assert!((v + 1e-20).abs() < 1e-32, "{v}");
    assert_eq!(latex("@int(x,π,π)(x)"), "0");
    // 複素数の端（複素平面の線分）は今までどおり
    assert_eq!(latex("@int(z,0,1+i)(z^2)"), r"-\frac{2}{3}+\frac{2}{3}i");
}
