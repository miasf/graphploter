//! 端が文字の有限の積の閉じた形（計画 `docs/plan-ellipsis.md` = 文書 19 の EL12。決めたことの D24）。
//!
//! 答えの形（階乗・累乗・ガンマ関数の比）と、端の文字に n = 1〜10 を入れた値が今の数値の道（`@prod(k,a,10)` を掛けた f64）と同じことを確かめる。
//! 端が数の積・有限和の閉じた形を壊していないことも。

use graph_core::eval::Params;
use graph_core::exact::term::Term;
use graph_core::exact::{ball, diff, evaluate, finite_prod, Budget, Outcome};

fn run(src: &str) -> graph_core::exact::Report {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    evaluate(src, &params)
}

/// 「=」で見つかった答えの (式, LaTeX)
fn found(src: &str) -> (Term, String) {
    let r = run(src);
    match r.outcome {
        Outcome::Found(t) => (t, r.latex),
        other => panic!("{src}: 見つからない（{other:?}）"),
    }
}

fn not_found(src: &str) -> String {
    match run(src).outcome {
        Outcome::NotFound(why) => why,
        other => panic!("{src}: 見つからないはずが {other:?}"),
    }
}

/// 今の数値の道の値
fn numeric(src: &str) -> f64 {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Params::new()));
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// `@prod(k,a,n) 項` の閉じた形に n = 1〜10（下端より小さいものは除く）を入れた値が、端を数にした積の値と相対 1e-12 以内
fn agrees_with_numeric(a: i64, body: &str) {
    let src = format!("@prod(k,{a},n) {body}");
    let (t, latex) = found(&src);
    for n in a.max(1)..=10 {
        let v = diff::subst(&t, "n", &Term::int(n));
        let got = ball::value(&v, 128).unwrap_or_else(|_| panic!("{src}（{latex}）: n = {n} で値が出ません")).to_f64().0;
        let want = numeric(&format!("@prod(k,{a},{n}) {body}"));
        assert!((got - want).abs() <= 1e-12 * want.abs().max(1.0), "{src}（{latex}）: n = {n} で {got}、数値の道は {want}");
    }
}

#[test]
fn completion_examples() {
    // 計画 2.8 の表・EL12 の完了の条件の例（D24 の形）
    assert_eq!(found("@prod(k,1,n) k").1, "n!");
    assert_eq!(found("@prod(k,1,n) ((k+1)/(k))").1, "n+1");
    assert_eq!(found("@prod(k,2,n) (1-((1)/(k^(2))))").1, r"\frac{n+1}{2n}");
    assert_eq!(found("@prod(k,1,n) 2^(k)").1, r"2^{\frac{n\left(n+1\right)}{2}}");
    assert_eq!(found("@prod(k,1,n) (2k-1)").1, r"\frac{\left(2n\right)!}{2^{n}n!}");
}

#[test]
fn values_match_the_numeric_path() {
    for (a, body) in [
        (1, "k"),
        (1, "((k+1)/(k))"),
        (2, "(1-((1)/(k^(2))))"),
        (1, "2^(k)"),
        (1, "(2k-1)"),
        (1, "(2k+1)"),
        (1, "2k"),
        (1, "k^2"),
        (1, "((2k-1)/(2k))"),
        (1, "((4k^2)/(4k^2-1))"),
        (1, "(3k+1)"),
        (1, "(k+((1)/(2)))"),
        (1, "e^(k)"),
        (1, "3"),
        (1, "(-2)"),
        (1, "k 2^(k)"),
        (1, "((k^2+1)/((k+1)^2+1))"),
        (0, "(k+1)"),
        (2, "(k-1)"),
        (1, "((k)/(k+3))"),
        (1, "(1-((1)/(4k^(2))))"),
    ] {
        agrees_with_numeric(a, body);
    }
}

#[test]
fn shapes_of_the_answer() {
    // 半整数のずれは 2 倍の公式で階乗に（√π は打ち消し合う）
    assert_eq!(found("@prod(k,1,n) (2k+1)").1, r"\frac{\left(2n+1\right)!}{2^{n}n!}");
    assert_eq!(found("@prod(k,1,n) ((2k-1)/(2k))").1, r"\frac{\left(2n\right)!}{2^{2n}\left(n!\right)^{2}}");
    // ウォリスの部分積
    assert_eq!(found("@prod(k,1,n) ((4k^2)/(4k^2-1))").1, r"\frac{2^{4n}\left(n!\right)^{4}}{\left(2n+1\right)\left(\left(2n\right)!\right)^{2}}");
    // 有理数のずれでない 1 次の因数はガンマ関数の比
    assert_eq!(found("@prod(k,1,n) (3k+1)").1, r"\frac{3^{n}\Gamma\left(n+\frac{4}{3}\right)}{\Gamma\left(\frac{4}{3}\right)}");
    // 2 次の因数でも、ずらすと重なれば打ち消す
    assert_eq!(found("@prod(k,1,n) ((k^2+1)/((k+1)^2+1))").1, r"\frac{2}{n^{2}+2n+2}");
    // 定数・指数の形
    assert_eq!(found("@prod(k,1,n) 3").1, "3^{n}");
    assert_eq!(found("@prod(k,1,n) e^(k)").1, r"e^{\frac{n\left(n+1\right)}{2}}");
    assert_eq!(found("@prod(k,1,n) k 2^(k)").1, r"2^{\frac{n\left(n+1\right)}{2}}n!");
    // 上端が n の式
    assert_eq!(found("@prod(k,1,2n) k").1, r"\left(2n\right)!");
    assert_eq!(found("@prod(k,0,n) (k+1)").1, r"\left(n+1\right)!");
    // ガンマ関数は引数が文字 1 つでも括弧（\Gamma n は文字 Γ と n の積と読める。plan-bugfix の決めたこと 5）
    assert_eq!(found("@prod(k,2,n) (k-1)").1, r"\Gamma\left(n\right)");
}

#[test]
fn no_closed_form() {
    // ずらしても消えない 2 次の因数（EL13 の根の道を使えるようになったら足す）
    assert!(not_found("@prod(k,1,n) (k^2+1)").contains("2 次以上"));
    // 範囲の中で項が 0 になる（端が文字なので場合分けしない）
    assert!(not_found("@prod(k,1,n) (k-3)").contains("0 になる"));
    assert!(not_found("@prod(k,1,n) ((1)/(k-2))").contains("分母が 0"));
    // 有理関数・指数の形でない項
    assert!(matches!(run("@prod(k,1,n) sin(k)").outcome, Outcome::NotFound(_)));
    // 指数の和に閉じた形が無い（調和数）
    assert!(matches!(run("@prod(k,1,n) e^(1/k)").outcome, Outcome::NotFound(_)));
}

#[test]
fn closed_form_api() {
    // 直接呼んで、n = 0〜20 で項を掛けた値と同じ
    let k = Term::Sym("k".into());
    let n = Term::Sym("n".into());
    let t = graph_core::exact::term::add(vec![graph_core::exact::term::mul(vec![Term::int(2), k]), Term::int(-1)]);
    let s = finite_prod::closed_form(&t, "k", &Term::one(), &n, &Budget::unlimited()).unwrap().unwrap();
    for v in 0..=20i64 {
        let got = diff::subst(&s, "n", &Term::int(v));
        let want: i128 = (1..=v as i128).map(|j| 2 * j - 1).product();
        let got = ball::value(&got, 256).unwrap().to_f64().0;
        assert!((got - want as f64).abs() <= 1e-9 * (want as f64), "n = {v}: {got}、正しくは {want}");
    }
}

#[test]
fn numeric_bounds_are_unchanged() {
    // 端が数の積は今までの道（項を 1 つずつ掛ける）
    assert_eq!(found("@prod(k,1,10) k").1, "3628800");
    assert_eq!(found("@prod(k,2,10) (1-((1)/(k^(2))))").1, r"\frac{11}{20}");
    // ∞ までの積（LM5）も今のまま
    assert_eq!(found("@prod(k,2,∞) (1-((1)/(k^(2))))").1, r"\frac{1}{2}");
}

#[test]
fn product_inside_a_sequence_limit() {
    // 数列の極限の中の Π_{k=a}^{n} も閉じた形にしてから極限を取る（convert.rs の上端が文字の積）
    let (_, l) = found("@seqlim(n,∞) @prod(k,2,n) (1-((1)/(k^(2))))");
    assert_eq!(l, r"\frac{1}{2}");
    match run("@seqlim(n,∞) @prod(k,1,n) ((k+1)/(k))").outcome {
        Outcome::NotExist(why) => assert!(why.contains("+∞"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn wallis_limit_of_the_closed_form() {
    let (_, l) = found("@seqlim(n,∞) @prod(k,1,n) ((4k^2)/(4k^2-1))");
    assert_eq!(l, r"\frac{\pi}{2}");
}
