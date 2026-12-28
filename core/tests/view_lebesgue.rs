//! ルベーグ積分・a.e.・$L^p$・ess sup・不連続点の集合（文書 28 の RL5。`core/src/views/lebesgue.rs`）のテスト。答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand::{install, Defs};
use graph_core::scene::Scene;
use std::f64::consts::PI;
use view::Sheet;

const Q: &str = "@indicator( @cases(1, x∈ℚ; 0) )";
const SQUARE: &str = "f(x)=x^(2)";
const MIXED: &str = "mu =2 {lambda} +3 {delta}_1";
const EXP: &str = "d mu =e^(-x)dx,x>=0";
const DISC: &str = "A=⦃(x,y)∣x^(2)+y^(2)<=1⦄";

fn with<'a>(rows: &[&'a str], text: &'a str) -> Vec<&'a str> {
    rows.iter().copied().chain([text]).collect()
}

fn error(rows: &[&str], text: &str) -> String {
    Sheet::new(&with(rows, text)).error(rows.len())
}

fn kind(rows: &[&str], text: &str) -> String {
    Sheet::new(&with(rows, text)).kind(rows.len())
}

/// 値の欄に出る数
fn value(rows: &[&str], text: &str) -> f64 {
    let v = Sheet::new(&with(rows, text)).mesh(rows.len()).values();
    assert!(v.len() == 7, "数 1 つの値でない: {v:?}（{text}: {}）", kind(rows, text));
    v[5]
}

/// 厳密値の欄の LaTeX（無ければ理由）
fn exact(rows: &[&str], text: &str) -> String {
    let params = Params::new();
    let _d = install(Defs::parse(&with(rows, text).join("\n"), &params));
    let r = evaluate(text, &params);
    match r.outcome {
        Outcome::Found(_) => r.latex.replace(' ', ""),
        o => format!("{o:?}"),
    }
}

#[track_caller]
fn close(a: f64, b: f64) {
    assert!(a == b || (a - b).abs() < 1e-8 * (1.0 + b.abs()), "{a} は {b} のはず");
}

fn leb(set: &str, measure: &str, f: &str) -> String {
    format!("@lebint({set}; {measure})({f})")
}

/// 長さでの積分の値
fn length(set: &str, f: &str) -> f64 {
    value(&[], &leb(set, "{lambda}", f))
}

const NOT: &str = "ルベーグ積分できません（正の部分も負の部分も ∞）";

// ---------------------------------------------------------------------------
// 値（2.8 の表と、自分の例）
// ---------------------------------------------------------------------------

#[test]
fn integrals_of_the_plan() {
    // 2/3 + 3
    close(value(&[MIXED], "@lebint([0,1]; mu)(x^(2))"), 11.0 / 3.0);
    close(value(&[MIXED], "@lebint([0,1); mu)(x^(2))"), 2.0 / 3.0);
    close(value(&[], "@lebint(ℕ; {count})(1/(n^(2)))"), PI * PI / 6.0);
    // ν = f_*(λ|[0,1])、f(x) = x²: ∫y dν = ∫_0^1 x² dx
    let nu = "nu =f_(*)( @restrict({lambda},[0,1]) )";
    close(value(&[SQUARE, nu], "@lebint(ℝ; nu)(y)"), 1.0 / 3.0);
    close(length("(0,1)", "1/(sqrt(x))"), 2.0);
    assert_eq!(value(&[], &leb("[0,1]", "{lambda}", Q)), 0.0);
}

#[test]
fn integrals_by_hand() {
    // ∫_0^∞ x³e^{-x}dx = 3!、[0,1] の x e^{-x} は 1 − 2/e
    close(value(&[EXP], "@lebint(ℝ; mu)(x^(3))"), 6.0);
    close(value(&[EXP], "@lebint([0,1]; mu)(x)"), 1.0 - 2.0 / std::f64::consts::E);
    // Σ 2^{-n}·(1/n) = ln 2
    let far = "mu = @sum(n,1,∞) 2^(-n) @pointmass(1/n)";
    close(value(&[far], "@lebint([0,1]; mu)(x)"), 2f64.ln());
    // 長さと点の重みの違い: 点 1/n は有理数
    close(value(&[far], &leb("[0,1]", "mu", Q)), 1.0);
    // 個数で足す: 1 + 4 + 25、Σ_{ℤ} 2^{-|n|} = 3、点 {1/n} の x² の和は π²/6
    close(value(&[], "@lebint(⦃1,2,5⦄; {count})(n^(2))"), 30.0);
    close(value(&[], "@lebint(ℤ; {count})(2^(- abs(n)))"), 3.0);
    close(value(&[], "@lebint(⦃((1)/(n))∣n∈ℕ⦄; {count})(x^(2))"), PI * PI / 6.0);
    // Σ_{m,n≥1} 2^{-m-n} = 1
    close(value(&[], "@lebint(ℕ×ℕ; {count})(2^(-x-y))"), 1.0);
    // F(x) = x + ⌊x⌋: (0,2] の x は ∫x dx + 1·1 + 2·1 = 5
    let steps = ["F(x)=floor(x)+x", "mu ((a,b])=F(b)-F(a)"];
    close(value(&steps, "@lebint((0,2]; mu)(x)"), 5.0);
    close(value(&steps, "@lebint((0,2); mu)(x)"), 3.0);
    // 正規分布の x² の平均は 1、|x| の平均は √(2/π)
    let normal = "X∼N(0,1)";
    close(value(&[normal], "@lebint(ℝ; {P_X})(x^(2))"), 1.0);
    close(value(&[normal], "@lebint(ℝ; {P_X})( abs(x))"), (2.0 / PI).sqrt());
    // 集合の区間の端が方程式の解: ∫_{sin x > 1/2} sin x = 2cos(π/6)
    close(length("⦃x∣(x∈[0,2 pi ])∧(sin x>((1)/(2)))⦄", "sin x"), 3f64.sqrt());
}

#[test]
fn moved_measures_agree_with_the_inside() {
    // ∫ g d(f_*μ) = ∫ g∘f dμ
    let rows = [SQUARE, "mu = {lambda} +{delta}_2", "nu =f_(*)( @restrict(mu,[0,3]) )"];
    let left = value(&rows, "@lebint(ℝ; nu)(e^(-y))");
    let right = value(&rows, "@lebint([0,3]; mu)(e^(-x^(2)))");
    close(left, right);
    // 点の重みの分は e^{-4}
    assert!(right > (-4f64).exp() + 0.88);
}

#[test]
fn plane_integrals() {
    close(value(&[DISC, "mu =2 {lambda}"], "@intset((x,y),(x,y)∈A; {d_A},{by_mu})(x^(2))"), PI / 2.0);
    close(value(&[], "@lebint(ℝ×ℝ; {lambda})(e^(-x^(2)-y^(2)))"), PI);
    // δ_1 × λ: ∫_0^1 1·y dy
    close(value(&[], "@lebint([0,2]×[0,1]; {delta}_1× {lambda})(x y)"), 0.5);
    // 符号が両方: 正と負が打ち消す
    let odd = "@lebint([-1,1]×[0,1]; {lambda})(x)";
    assert!(value(&[], odd).abs() < 1e-9);
    // 1/(x²+y²) は 0 の近くで ∞、1/√(x²+y²) は有限（[0,1]² で 2 ln(1+√2)）
    assert_eq!(value(&[], "@lebint([0,1]×[0,1]; {lambda})(1/(x^(2)+y^(2)))"), f64::INFINITY);
    let slow = value(&[], "@lebint([0,1]×[0,1]; {lambda})(1/(sqrt(x^(2)+y^(2))))");
    assert!((slow - 2.0 * (1.0 + 2f64.sqrt()).ln()).abs() < 1e-5, "{slow}");
    // 累次積分は順で π/4 と −π/4 になる関数
    assert!(error(&[], "@lebint([0,1]×[0,1]; {lambda})((x^(2)-y^(2))/((x^(2)+y^(2))^(2)))").contains(NOT));
}

// ---------------------------------------------------------------------------
// 有限か ∞ か
// ---------------------------------------------------------------------------

#[test]
fn both_parts_infinite_is_an_error() {
    for (set, f) in [("(0,∞)", "(sin x)/(x)"), ("(1,∞)", "(sin x)/(sqrt(x))"), ("[-1,1]", "1/(x)"), ("ℝ", "x"), ("(0,1)", "(1/(x)) sin (1/(x))"), ("(0,∞)", "(sin( pi x))/(x)")] {
        let e = error(&[], &leb(set, "{lambda}", f));
        assert!(e.contains(NOT), "{f}: {e}");
    }
    // 交代級数 Σ(−1)ⁿ/n は −ln 2 だが、個数での積分はできない
    assert!(error(&[], "@lebint(ℕ; {count})(((-1)^(n))/(n))").contains(NOT));
    close(value(&[], "@sum(n,1,∞) (((-1)^(n))/(n))"), -2f64.ln());
}

#[test]
fn one_infinite_part_keeps_its_sign() {
    assert_eq!(length("(1,∞)", "1/(x)"), f64::INFINITY);
    assert_eq!(length("(1,∞)", "-(1/(x))"), f64::NEG_INFINITY);
    assert_eq!(length("[-1,1]", "1/(x^(2))"), f64::INFINITY);
    // 正の部分だけ ∞: 1/x + sin x の (0, 1)
    assert_eq!(length("(0,1)", "1/(x)-5"), f64::INFINITY);
    assert_eq!(value(&[], "@lebint(ℕ; {count})(1/(n))"), f64::INFINITY);
    assert_eq!(value(&[], "@lebint([0,1]; {count})(x)"), f64::INFINITY);
}

#[test]
fn slow_tails_are_not_guessed() {
    // ∫_2^∞ dx/(x ln²x) = 1/ln 2（とてもゆっくり落ち着く）。1/(x ln x) は ∞
    close(length("(2,∞)", "1/(x( ln x)^(2))"), 1.0 / 2f64.ln());
    assert_eq!(length("(2,∞)", "1/(x ln x)"), f64::INFINITY);
    close(length("(0,(1/2))", "1/(x( ln x)^(2))"), 1.0 / 2f64.ln());
    // tan の π/2 は丸めた小数の端なので、今までの積分は有限の値で通り抜ける
    assert!(error(&[], &leb("[0, pi ]", "{lambda}", "tan x")).contains(NOT));
    assert_eq!(length("[0,(( pi )/(2))]", "tan x"), f64::INFINITY);
    close(length("[1,2]", "1/(sqrt(2-x))"), 2.0);
}

#[test]
fn signs_change_without_end() {
    // 絶対値の積分が有限なら、今までの広義の積分と同じ
    let f = "(sin x)/(x^(2)+1)";
    close(length("(0,∞)", f), value(&[], &format!("@int(x,0,∞)({f})")));
    assert!(kind(&[], &leb("(0,∞)", "{lambda}", f)).contains("正の部分 0.77"));
    close(value(&[], "@lebint(ℕ; {count})(((-1)^(n))/(n^(2)))"), -PI * PI / 12.0);
}

#[test]
fn positive_and_negative_parts_are_told() {
    let k = kind(&[], &leb("[0,2 pi ]", "{lambda}", "sin x"));
    assert!(k.contains("正の部分 2・負の部分 2 の差"), "{k}");
    assert_eq!(length("[0,2 pi ]", "sin x"), 0.0);
}

#[test]
fn undecided_inputs_say_so() {
    assert!(error(&[], &leb("[0,1]", "{lambda}", "a x")).contains("変数 'a'"));
    assert!(error(&["f(x,y)=x y"], &leb("[0,1]", "{lambda}", "f")).contains("2 変数"));
    assert!(error(&[], &leb("[-1,1]", "{lambda}", "sqrt(x)")).contains("値の無い所"));
    let e = error(&[], "@lebint([0,1]; {delta}_0)(1/(x))");
    assert!(e.contains("重みのある点 x = 0"), "{e}");
}

// ---------------------------------------------------------------------------
// dx と dλ、測度 0
// ---------------------------------------------------------------------------

#[test]
fn dx_stays_improper() {
    close(value(&[], "@int(x,0,∞)((sin x)/(x))"), PI / 2.0);
    close(value(&[], "@lebint(ℝ; {dx}; x)((sin x)/(x))"), PI);
    close(value(&[], "@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))"), 20.0 / 3.0);
    close(value(&[], "@lebint(ℝ; {dx}; t)(e^(-t^(2)))"), PI.sqrt());
}

#[test]
fn rational_points_do_not_count_for_dx() {
    let row = format!("@int(x,0,1)({Q})");
    assert_eq!(value(&[], &row), 0.0);
    let k = kind(&[], &row);
    assert!(k.contains("リーマン積分では値がありません（上積分 1・下積分 0）"), "{k}");
    assert_eq!(value(&[], "@int(x,0,1)({one_Q})"), 0.0);
    // x·𝟏_ℚ は上積分 1/2。無理数だけの x² は 1/3
    let f = format!("f(x)=x {Q}");
    assert_eq!(value(&[&f], "@int(x,0,1)(f(x))"), 0.0);
    assert!(kind(&[&f], "@int(x,0,1)(f(x))").contains("上積分 0.5・下積分 0"));
    let g = format!("@int(x,0,1)((1-{Q})x^(2))");
    close(value(&[], &g), 1.0 / 3.0);
    assert_eq!(exact(&[], &g), "\\frac{1}{3}");
    // 端が動くと曲線: ∫_0^x (𝟏_ℚ(t) + t) dt = x²/2
    let s = Sheet::new(&["y=@int(t,0,x)(@indicator( @cases(1, t∈ℚ; 0) )+t)"]);
    for (y, x) in s.graph(0, &[0.5, 1.0, 2.0]).iter().zip([0.5, 1.0, 2.0]) {
        close(*y, x * x / 2.0);
    }
}

#[test]
fn riemann_sums_have_no_integral_to_compare() {
    // 𝟏_ℚ のリーマン和の行に「∫ = 0 との差」を出さない（リーマン積分の値は無い）
    let s = Sheet::new(&["{Delta}=[0,0.3,0.5,1]", "p_(k)∈ℚ∩[x_(k-1),x_(k)]", "R({one_Q},{Delta},p)"]).over(2);
    assert!(!s.notes.iter().any(|n| n.contains("∫")), "{:?}", s.notes);
}

#[test]
fn usual_integrals_keep_their_words() {
    // ふつうの ∫…dx の値・厳密値・説明の文は変わらない
    for (row, v, e) in [("@int(x,0,3)(x^(2))", 9.0, "9"), ("@int(x,0, pi )(sin x)", 2.0, "2"), ("@int(x,0,1)(1/(sqrt(x)))", 2.0, "2")] {
        close(value(&[], row), v);
        assert_eq!(exact(&[], row), e);
        assert_eq!(kind(&[], row), "z = f(x, y)", "{row}");
    }
    // 跳びのある関数だけ、1 行足す
    close(value(&[], "@int(x,0,3)(floor(x))"), 3.0);
    let k = kind(&[], "@int(x,0,3)(floor(x))");
    assert!(k.contains("不連続点は 3 個で、測度 0。有界なので、リーマン積分できます"), "{k}");
    // 区間の中の特異点は、値の状態の文（文書 41 の CG3）
    assert!(kind(&[], "@int(x,-1,1)(1/(x))").contains("∞ − ∞"));
    // 引数を略した ∫_0^1 f dx は f(x) の積分（`textbook/abbreviations.rs`）
    close(value(&[SQUARE], "@int(x,0,1)(f)"), 1.0 / 3.0);
    assert!(kind(&[SQUARE], "@int(x,0,1)(f)").contains("積分の中の f は f(x)"));
}

// ---------------------------------------------------------------------------
// 厳密値
// ---------------------------------------------------------------------------

#[test]
fn exact_values() {
    for (rows, text, want) in [
        (&[MIXED][..], "@lebint([0,1]; mu)(x^(2))", "\\frac{11}{3}"),
        (&[], "@lebint(ℕ; {count})(1/(n^(2)))", "\\frac{\\pi^{2}}{6}"),
        (&[], "@lebint(ℝ; {lambda})(1/(1+x^(2)))", "\\pi"),
        (&[], "@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))", "\\frac{20}{3}"),
        (&[], "@lebint(⦃x∣(x∈[0,2 pi ])∧(sin x>((1)/(2)))⦄; {lambda})(sin x)", "\\sqrt{3}"),
        // ∫_0^6 cos x dx + 4 cos 0
        (&["mu = {lambda} +4{delta}_0"], "@lebint([0,6]; mu)(cos x)", "4+\\sin6"),
        (&[], "@lpnormon(x,3,[-1,1])", "\\frac{\\sqrt[3]{4}}{2}"),
        (&[DISC, "mu =2 {lambda}"], "@intset((x,y),(x,y)∈A; {d_A},{by_mu})(x^(2))", "\\frac{\\pi}{2}"),
    ] {
        let got = exact(rows, text);
        assert!(got == want || want == "4+\\sin6" && got.contains("\\sin") && got.contains('4'), "{text}: {got}");
    }
    assert!(exact(&[], "@lebint((1,∞); {lambda})(1/(x))").contains("∞"));
}

// ---------------------------------------------------------------------------
// 集合の書き方
// ---------------------------------------------------------------------------

#[test]
fn sets_made_of_intervals_have_names() {
    let rows = ["A=[0,1]∪[2,3]", "B=(0,1]", "C=[2,3]", "D=B∪C", "E=[0,1]∖ℚ", SQUARE];
    for (k, _) in rows.iter().enumerate() {
        Sheet::new(&rows).kind(k);
    }
    // ∫_A x² = 1/3 + 19/3
    for text in ["@intset((x,y),(x,y)∈A; {d_x})(x^(2))", "@intset((x,y),(x,y)∈A; {d_A},{by_mu})(f)", "@intset((x,y),(x,y)∈A; {d_A})(f(x))", "@lebint(A; {lambda})(x^(2))", "@lebint(D; {lambda})(x^(2))"] {
        close(value(&rows, text), 20.0 / 3.0);
    }
    // 絵は、集合の上だけの塗り。種類の文は「積分の値」で始めない（画面が、描けない幕の図を始めてしまう）
    for text in ["@intset((x,y),(x,y)∈A; {d_x})(x^(2))", "@intset((x,y),(x,y)∈A; {d_A})(f(x))", "@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))"] {
        let s = Sheet::new(&with(&rows, text));
        assert!((spread(&s.over(rows.len()), "正の部分").1 - 3.0).abs() < 1e-3);
        assert!(!s.kind(rows.len()).starts_with("積分の値"));
    }
    // 名前が数 2 つの並びの行 C=[2,3] も、範囲に書けば区間
    close(value(&rows, "@lebint(C; {lambda})(x)"), 2.5);
    close(value(&rows, "@lebint(E; {lambda})(x)"), 0.5);
    close(value(&rows, "{lambda} (A)"), 2.0);
    assert!(kind(&rows, "((1)/(2))∈A").contains("真"));
    // 数の組・並びは、今までどおり
    assert!(kind(&[], "A=[0,1]").contains("数の並び"));
}

// ---------------------------------------------------------------------------
// ほとんど至る所
// ---------------------------------------------------------------------------

const PATCHED: &str = "g(x)= @cases(x^(2), x≠1; 5, x=1)";

#[test]
fn almost_everywhere_equal() {
    let k = kind(&[SQUARE, PATCHED], "f=g a.e.");
    assert!(k.contains("（真）") && k.contains("測度は 0"), "{k}");
    let s = Sheet::new(&[SQUARE, PATCHED, "f=g a.e."]).scene(2);
    assert!(s.notes.iter().any(|n| n.contains("x = 1 の点だけ")), "{:?}", s.notes);
    for text in ["f=g ほとんど至る所", "f(x)=g(x) a.e.", "f<=g a.e.", "f=g a.e. ,0<=x<=1", "f=g ( a.e. )", "f>=0 a.e.", "{one_Q} =0 a.e.", "f=g {lambda} -a.e."] {
        assert!(kind(&[SQUARE, PATCHED], text).contains("（真）"), "{text}");
    }
    // 点 1 に重みがあれば、違いは消えない。0 とは [0,1] の全部で違う
    assert!(kind(&[SQUARE, PATCHED, "mu = {delta}_1"], "f=g mu -a.e.").contains("（偽）: 違う所の測度は 1"));
    assert!(kind(&[SQUARE], "f=0 a.e.on [0,1]").contains("（偽）: 違う所の測度は 1"));
    assert!(kind(&[SQUARE], "f<=1 a.e. ,0<=x<=3").contains("（偽）: 成り立たない所の測度は 2"));
}

#[test]
fn almost_everywhere_limits() {
    let rows = ["f_(n)(x)=x^(n)"];
    let s = Sheet::new(&with(&rows, "@tends((f_(n)),(0 a.e. ,0<=x<=1))")).scene(1);
    assert!(s.kind.contains("（真"), "{}", s.kind);
    assert!(s.notes.iter().any(|n| n.contains("近づかない点 x = 1")), "{:?}", s.notes);
    assert!(kind(&rows, "@tends((f_(n)),(0 a.e. ,0<=x<=2))").contains("（偽"));
}

// ---------------------------------------------------------------------------
// L^p・ess sup
// ---------------------------------------------------------------------------

#[test]
fn norms_by_hand() {
    // ‖x²‖₂ = 1/√5、‖x‖₁ = 1、‖√x‖₄ = (1/3)^{1/4}（[0,1]・[-1,1]）
    close(value(&[], "@lpnormon(x^(2),2,[0,1])"), 1.0 / 5f64.sqrt());
    close(value(&[], "@lpnormon(x,1,[-1,1])"), 1.0);
    close(value(&[], "@lpnormon(sqrt(x),4,[0,1])"), (1f64 / 3.0).powf(0.25));
    close(value(&[], "@lpnorm(e^(- abs(x)),1)"), 2.0);
    // μ = 2λ|[0,1] + 3δ_1: ‖x‖₂² = 2/3 + 3
    close(value(&["mu =2 @restrict({lambda},[0,1]) +3 {delta}_1", "f(x)=x"], "@lpnorm(f,2,mu)"), (11f64 / 3.0).sqrt());
    assert_eq!(value(&[], "@lpnormon(1/(x),1,[0,1])"), f64::INFINITY);
    // 組の p ノルム
    close(value(&[], "@lpnorm((3,4),2)"), 5.0);
    close(value(&[], "@lpnorm((3,-4),1)"), 7.0);
    close(value(&[], "@lpnorm((3,-4),∞)"), 4.0);
    assert!(error(&[], "@lpnormon(x,-1,[0,1])").contains("正の数"));
}

#[test]
fn essential_bounds_skip_single_points() {
    let k = kind(&[], "@esssup({one_Q})");
    assert_eq!(value(&[], "@esssup({one_Q})"), 0.0);
    assert!(k.contains("sup は 1"), "{k}");
    // ⌊x⌋ の [0,3] は、右の端でだけ 3
    close(value(&[], "@esssup(floor(x),[0,3])"), 2.0);
    close(value(&[SQUARE, PATCHED], "@esssup(g,[0,2])"), 4.0);
    close(value(&[SQUARE, PATCHED], "@essinf(g,[1,2])"), 1.0);
    close(value(&[], "@essinf(sin x,[0, pi ])"), 0.0);
    assert_eq!(value(&[], "@esssup(1/(sqrt(x)),(0,1))"), f64::INFINITY);
    close(value(&[], "@lpnorm(2{one_Q}-1,∞)"), 1.0);
    // p を大きくすると ess sup に近づく: ‖x‖_p = (1/(p+1))^{1/p} → 1
    let s = Sheet::new(&["@lpnormon(x,p,[0,1])"]).param("p", 60.0);
    close(s.mesh(0).values()[5], (1f64 / 61.0).powf(1.0 / 60.0));
}

// ---------------------------------------------------------------------------
// 不連続点の集合
// ---------------------------------------------------------------------------

#[test]
fn discontinuities() {
    let floor = "f(x)=floor(x)";
    assert!(kind(&[floor], "D_(f)").contains("整数の全部"));
    assert_eq!(value(&[floor], "{lambda} (D_(f))"), 0.0);
    assert!(kind(&[floor], "2∈D_(f)").contains("真"));
    assert!(kind(&[floor], "((1)/(2))∈D_(f)").contains("偽"));
    assert!(kind(&[SQUARE, PATCHED], "{disc} (g)").contains("1 個: x = 1"));
    assert!(kind(&[SQUARE], "D_(f)").contains("無い"));
    // 𝟏_ℚ はどこでも、x𝟏_ℚ は 0 のほかで不連続
    let q = format!("g(x)={Q}");
    close(value(&[&q], "{lambda} (D_(g)∩[0,1])"), 1.0);
    let xq = format!("g(x)=x {Q}");
    assert!(kind(&[&xq], "0∈D_(g)").contains("偽") && kind(&[&xq], "1∈D_(g)").contains("真"));
    // sgn(sin x) は π の倍数
    let s = "h(x)= sign ( sin x)";
    assert_eq!(value(&[s], "{lambda} ( {disc} (h))"), 0.0);
    assert!(kind(&[s], "D_(h)∩[0,7]").contains("3 個"));
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 名前の付いた塗りの、横の範囲
fn spread(s: &Scene, name: &str) -> (f64, f64) {
    let xs = s.fills.iter().filter(|l| l.name == name).flat_map(|l| l.points.chunks_exact(3).map(|p| p[0]));
    xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)))
}

#[test]
fn only_the_part_above_the_set_is_painted() {
    let s = Sheet::new(&["@lebint([0,1]∪[2,3]; {lambda})(x^(2))"]).over(0);
    let (a, b) = spread(&s, "正の部分");
    assert!(a.abs() < 1e-3 && (b - 3.0).abs() < 1e-3);
    let hole = s.fills.iter().flat_map(|l| l.points.chunks_exact(3)).any(|p| p[0] > 1.01 && p[0] < 1.99);
    assert!(!hole);
    // 正と負で色の番号が違う
    let s = Sheet::new(&["@lebint([0,2 pi ]; {lambda})(sin x)"]).over(0);
    assert!((spread(&s, "正の部分").1 - PI).abs() < 0.02 && (spread(&s, "負の部分").0 - PI).abs() < 0.02);
    let tones: Vec<u8> = s.fills.iter().map(|l| l.tone).collect();
    assert_eq!(tones, [0, 1]);
}

#[test]
fn weights_are_sticks_and_density_is_shade() {
    let s = Sheet::new(&[MIXED, "@lebint([0,1]; mu)(x^(2))"]).over(1);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["×3"]);
    assert_eq!(s.labels[0].at[..2], [1.0, 1.0]);
    // 密度が一様なら 1 段、e^{-x} なら何段かの濃さ
    let roles = |s: &Scene| s.fills.iter().map(|l| format!("{:?}", l.role)).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(roles(&s), 1);
    assert!(roles(&Sheet::new(&[EXP, "@lebint(ℝ; mu)(1+x)"]).over(1)) >= 2);
    // 棒と塗りは ⚙ で消せる
    let bare = Sheet::new(&[MIXED, "@lebint([0,1]; mu)(x^(2))"]).set("atoms", false).over(1);
    assert!(bare.labels.is_empty());
}

#[test]
fn rational_functions_are_drawn_as_two_lines() {
    let row = format!("f(x)=x {Q}");
    let s = Sheet::new(&[&row]).scene(0);
    assert_eq!((s.lines.len(), s.points.len()), (1, 1));
    // 定義のまま、ほかの行から使える
    close(value(&[&row], "f(((1)/(3)))"), 1.0 / 3.0);
}

#[test]
fn a_moving_end_draws_a_curve() {
    // μ = 2λ + 3δ_1 の ∫_{[0,x]} t dμ = x² + 3·𝟏(x ≥ 1)
    let s = Sheet::new(&[MIXED, "y=@lebint([0,x]; mu; t)(t)"]);
    for (y, x) in s.graph(1, &[0.5, 0.9, 1.0, 2.0]).iter().zip([0.5, 0.9, 1.0, 2.0f64]) {
        close(*y, x * x + if x >= 1.0 { 3.0 } else { 0.0 });
    }
}

#[test]
fn sliders_are_noticed() {
    let s = Sheet::new(&["@lebint([0,c]; {lambda})(a x)"]).param("a", 2.0).param("c", 3.0);
    let look = s.read(0).unwrap();
    assert!(look.used_params.contains(&"a".to_string()) && look.used_params.contains(&"c".to_string()), "{:?}", look.used_params);
    close(s.mesh(0).values()[5], 9.0);
}

/// 整数かどうかの場合分け。前は sin(πx) = 0 を倍精度で比べていて、0 でない整数がどれも「整数でない」側に入っていた
#[test]
fn whole_numbers_choose_their_branch() {
    for (row, want) in [
        ("@cases(1, 2∈ℤ; 0)", 1.0),
        ("@cases(1, -7∈ℤ; 0)", 1.0),
        ("@cases(1, (1)/(2)∈ℤ; 0)", 0.0),
        ("@cases(1, 3∉ℤ; 0)", 0.0),
        ("@cases(1, (5)/(2)∉ℤ; 0)", 1.0),
        ("@cases(1, 2∈ℕ; 0)", 1.0),
        ("@cases(1, -2∈ℕ; 0)", 0.0),
        ("@sum(k,1,4) @cases(1, k∈ℕ; 0)", 4.0),
    ] {
        assert_eq!(value(&[], row), want, "{row}");
    }
    assert_eq!(value(&["A=ℤ∩[-2,2]"], "@sum(k,-2,2) @cases(1, k∈A; 0)"), 5.0);
    assert_eq!(value(&["A=2ℤ"], "@sum(k,-2,2) @cases(1, k∈A; 0)"), 3.0);
    assert_eq!(value(&["f(x)=@cases(1, x∈ℤ; 0)"], "f(3)+f((1)/(3))"), 1.0);
    // 整数の点は測度 0
    assert_eq!(value(&["f(x)=@cases(1, x∈ℤ; 0)"], "@int(x,0,3)(f(x))"), 0.0);
}
