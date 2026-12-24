//! 測度（文書 28 の RL2・RL5・RL7。`core/src/views/measure.rs`）のテスト。答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand::{install, Defs};
use graph_core::parser::{parse_set, parse_with, Expr, Formula, SetE};
use graph_core::scene::{Role, Scene};
use view::{points, Sheet};

const DISC: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
const SQUARE: &str = "f(x)=x^(2)";
/// 2.8 の測度 μ = 2λ + 3δ_1
const MIXED: &str = "mu =2 {lambda} +3 {delta}_1";
const EXP: &str = "d mu =e^(-x)dx,x>=0";

fn error(rows: &[&str]) -> String {
    Sheet::new(rows).error(rows.len() - 1)
}

/// 式だけの行の値（値の欄に出る数）
fn value(rows: &[&str], text: &str) -> f64 {
    value_in(Sheet::new(&with(rows, text)), rows.len())
}

fn value_in(s: Sheet, k: usize) -> f64 {
    let v = s.mesh(k).values();
    assert!(v.len() == 7, "数 1 つの値でない: {v:?}（{}）", s.kind(k));
    v[5]
}

fn with<'a>(rows: &[&'a str], text: &'a str) -> Vec<&'a str> {
    rows.iter().copied().chain([text]).collect()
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

fn kind(rows: &[&str], text: &str) -> String {
    Sheet::new(&with(rows, text)).kind(rows.len())
}

fn close(a: f64, b: f64) {
    assert!(a == b || (a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} は {b} のはず");
}

/// 読んだ命令の名前と、引数の数
fn op(text: &str, names: &[&str]) -> (String, usize) {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    match parse_with(text, &names).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Expr::Op { op, args } => (op, args.len()),
        Expr::Binder { op, args, .. } => (op, args.len()),
        e => panic!("{text} は命令でない: {e:?}"),
    }
}

// ---------------------------------------------------------------------------
// 読み
// ---------------------------------------------------------------------------

#[test]
fn every_notation_reaches_its_command() {
    for (text, want, n) in [
        ("mu ([0,2]∪[3,4])", "measure", 2),
        ("{lambda} (⦃x∣(x∈[0,2 pi ])∧(sin x>((1)/(2)))⦄)", "measure", 2),
        ("m ([0,1))", "measure", 2),
        ("mu ((0,1))", "measure", 2),
        ("mu (⦃0⦄)", "measure", 2),
        ("{count} (⦃1,2,5⦄)", "measure", 2),
        ("mu ( f^(-1)([1,4]) )", "measure", 2),
        ("mu ^(∗)([0,1])", "outermeasure", 2),
        ("{mu}_(*)([0,1])", "innermeasure", 2),
        ("conj(J) ([0,1])", "outercontent", 1),
        ("{under_J} ([0,1])", "innercontent", 1),
        ("{outercontent} (ℚ∩[0,1])", "outercontent", 1),
        ("{length} ([0,1]∪[2,3])", "length", 1),
        ("f_(*) {lambda}", "pushforward", 2),
        ("f_(*)( @restrict({lambda},[0,1]) )", "pushforward", 2),
        ("f_(*) {lambda} ([0,1])", "measure", 2),
        ("@pointmass((0,1))", "pointmass", 1),
        ("{delta}_1([0,2])", "measure", 2),
        ("( {lambda} + {delta}_0)([0,1])", "measure", 2),
        ("abs([0,1]∪[2,3])", "size", 1),
        ("P_(X)([0,1])", "measure", 2),
        ("@lebint([0,1]; mu)(x^(2))", "lebint", 2),
        ("@lebint(ℕ; {count})(((1)/(n^(2))))", "lebint", 2),
        ("@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))", "lebint", 2),
        ("@lpnorm(f,2)", "lpnorm", 2),
        ("@lpnormon(f,2,[0,1])", "lpnormon", 3),
        ("@esssup(f,[0,1])", "esssup", 2),
    ] {
        assert_eq!(op(text, &["f"]), (want.to_string(), n), "{text}");
    }
    // 動く文字: 書いたもの・中身の x・ただ 1 つの番号
    let var = |t: &str| match parse_with(t, &[]).unwrap() { Expr::Binder { var, .. } => var, e => panic!("{e:?}") };
    assert_eq!([var("@lebint([0,1]; mu; t)(t^(2))"), var("@lebint([0,1]; mu)(a x)"), var("@lebint(ℕ; {count})(1/n)")], ["t", "x", "n"]);
    // 測度と決めた名前（印）なら、括弧の中がいつも集合
    assert_eq!(op("Q(A)", &["Q%measure"]).0, "measure");
}

#[test]
fn values_of_sets_are_value_rows() {
    // 集合の記号のある値の行は、条件の行に回らない（= が無くても、+ の中でも）
    for (text, want) in [("mu ([0,2]∪[3,4])", 3.0), ("2 {lambda} (ℚ∩[0,1])+1", 1.0), ("{count} (⦃1,2,5⦄)", 3.0)] {
        close(value(&[], text), want);
    }
    let e = error(&["mu (⦃x∣sin x>0⦄)"]);
    assert!(e.contains("数値では決められません"), "{e}");
    // 区間の和の上の ∫ … dx は、測度の言葉を出さない
    let k = kind(&[], "y=@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))");
    assert!(!k.contains("μ") && !k.contains("測"), "{k}");
}

#[test]
fn sets_in_the_place_of_sets() {
    let set = |t: &str| parse_set(t, &["f".to_string()]).unwrap_or_else(|e| panic!("{t}: {e}"));
    // 逆像は、区間の丸括弧でも
    assert!(matches!(set("f^(-1)([1,4])"), SetE::Preimage(f, s) if f == "f" && matches!(*s, SetE::Interval { .. })));
    assert!(matches!(set("f^(-1)[ [1,4] ]"), SetE::Preimage(..)));
    // 不連続点の集合は、名前で運ぶ
    assert!(matches!(set("{disc} (f)"), SetE::Named(n) if n == "disc of f"));
    assert!(matches!(set("D_(f)"), SetE::Named(n) if n == "disc of f"));
    // 上極限は ⋂_n ⋃_{k≥n}
    let SetE::Builder { cond, .. } = set("@limsup(n,∞) [0,1+((-1)^(n))/(2)]") else { panic!() };
    let Formula::Big { or: false, body, .. } = *cond else { panic!("{cond:?}") };
    assert!(format!("{body:?}").contains("or: true"), "{body:?}");
    let SetE::Builder { cond, .. } = set("@liminf(n,∞) [0,1/n]") else { panic!() };
    assert!(matches!(*cond, Formula::Big { or: true, .. }));
}

#[test]
fn usual_readings_stay() {
    // 平面の集合の上の d\mu は面積（印 {by_mu} は、測度 μ を決めた行が無ければ何も変えない）
    let area = Sheet::new(&["@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)"]).kind(0);
    assert_eq!(Sheet::new(&["@intset((x,y),x^(2)+y^(2)<=1; {d_A},{by_mu})(1)"]).kind(0), area);
    assert_eq!(Sheet::new(&[DISC, "@intset((x,y),(x,y)∈D; {d_A},{by_mu})(1)"]).kind(1), Sheet::new(&[DISC, "@intset((x,y),(x,y)∈D; {d_A})(1)"]).kind(1));
    // μ・λ・m・δ のスライダーは、今までどおり掛け算: 2·(3 + 1) = 8・2·[1, 3] は 2 と 6
    let at = |t: &str, name: &str| Sheet::new(&[t]).param(name, 2.0).graph(0, &[0.0])[0];
    assert_eq!([at("y=mu (3+1)", "mu"), at("y={lambda} (3+1)", "lambda"), at("y=m(3+1)", "m"), at("y={delta}_1(3+1)", "delta1")], [8.0; 4]);
    assert_eq!(Sheet::new(&["(mu ([1,3]),0)"]).param("mu", 2.0).kind(0), Sheet::new(&["(a([1,3]),0)"]).param("a", 2.0).kind(0));
    // 測度の行の形でも、同じ名前のスライダーが勝つ
    let k = Sheet::new(&["y=2 {lambda} x"]).param("lambda", 3.0);
    assert_eq!(k.graph(0, &[1.0]), [6.0]);
    assert!(!Sheet::new(&["b=2 {lambda}"]).param("lambda", 3.0).kind(0).contains("測度"));
    let k = Sheet::new(&["{lambda}=a+1", "b=2 {lambda}"]).param("a", 3.0).read(1).map_or_else(|e| e, |l| l.kind);
    assert!(!k.contains("測度"), "{k}");
    // 決めていない μ・λ だけの行・b = 2λ は、文字のまま（画面が「スライダーを追加」を出す誤り）
    for text in ["mu", "2 {lambda}", "nu +1", "b=2 {lambda}"] {
        assert!(error(&[text]).starts_with("変数 '"), "{text}: {}", error(&[text]));
    }
    // 同じ名前の関数の定義
    assert_eq!(Sheet::new(&["m(x)=x+1", "y=m(2)"]).graph(1, &[0.0]), [3.0]);
    // クロネッカーの添字・差分・逆関数・所属・波括弧の並びの大きさ |A| = |(3, 4)| = 5
    assert_eq!(Sheet::new(&["g(x)=2x+1", "y=@cdiff(x) g(x)"]).graph(1, &[0.0]), [2.0]);
    assert_eq!(value(&["A=⦃3,4⦄"], "abs(A)"), 5.0);
    assert_eq!(Sheet::new(&[SQUARE, "y=f^(-1)(x)"]).kind(1), Sheet::new(&[SQUARE, "x=f(y)"]).kind(1));
    // 数の引数の area(…) は、決めていない名前のまま
    assert!(!error(&["y={area} (3)"]).contains("準備中"));
}

// ---------------------------------------------------------------------------
// 集合の測度（2.6・2.8）
// ---------------------------------------------------------------------------

#[test]
fn lengths_of_the_plan() {
    close(value(&[], "{lambda} ([0,2]∪[3,4])"), 3.0);
    assert_eq!(exact(&[], "{lambda} ([0,2]∪[3,4])"), "3");
    // λ({x∈[0,2π] ∣ sin x > 1/2}) = 5π/6 − π/6
    let arc = "{lambda} (⦃x∣(x∈[0,2 pi ])∧(sin x>((1)/(2)))⦄)";
    close(value(&[], arc), 2.0 * std::f64::consts::PI / 3.0);
    assert_eq!(exact(&[], arc), r"\frac{2\pi}{3}");
    // λ({x∈[0,1] ∣ x² > t}) = 1 − √t
    let s = Sheet::new(&["{lambda} (⦃x∣(x∈[0,1])∧(x^(2)>c)⦄)"]).param("c", 0.25);
    close(value_in(s, 0), 0.5);
    close(value(&[], "{count} (⦃1,2,5⦄)"), 3.0);
}

#[test]
fn lengths_by_hand() {
    for (text, want) in [
        // 重なり [1,2] は 1 度だけ
        ("m ([0,2]∪[1,3])", 3.0),
        ("m ([0,5]∖(1,2))", 4.0),
        ("m ((0,1))", 1.0),
        ("m (⦃0⦄)", 0.0),
        ("m (∅)", 0.0),
        ("m ([0,1]△[0.5,2])", 1.5),
        // e^x < 2・x ≥ 0 は [0, ln 2)
        ("m (⦃x∣(0<=x)∧(e^(x)<2)⦄)", std::f64::consts::LN_2),
        // x² − 2x − 1 < 0 は 1 ± √2 の間
        ("m (⦃x∣x^(2)-2x-1<0⦄)", 8f64.sqrt()),
        ("{length} ([0,1]∪[2,3])", 2.0),
        ("abs([0,1]∪[2,3])", 2.0),
        // 番号つきの ⋃: [1, 1.5], [2, 2.25], [3, 3.125]
        ("m ( @bigcup(n; 1<=n<=3) [n,n+2^(-n)])", 0.875),
        // 重ならない無限個: Σ 2^{-n} = 1
        ("m ( @bigcup(n; 1<=n<=∞) [n,n+2^(-n)])", 1.0),
        // 増える列の ⋃ は (0, 1)
        ("m ( @bigcup(n; 1<=n<=∞) [1/(n+1),1-1/(n+1)])", 1.0),
    ] {
        close(value(&[], text), want);
    }
    assert_eq!(exact(&[], "m (⦃x∣(0<=x)∧(e^(x)<2)⦄)"), r"\ln2");
    assert_eq!(exact(&[], "m (⦃x∣x^(2)-2x-1<0⦄)"), r"2\sqrt{2}");
    for text in ["m (ℝ)", "m ([0,∞))", "m (⦃x∣x^(2)>1⦄)", "{count} ([0,1])", "{count} (ℕ)", "{count} (ℚ∩[0,1])"] {
        assert_eq!(value(&[], text), f64::INFINITY, "{text}");
    }
    // μ を決めていなければ、長さで測ったと知らせる
    assert!(kind(&[], "mu ([0,1])").contains("μ を決めていない"), "{}", kind(&[], "mu ([0,1])"));
    // 名前の集合・逆像
    close(value(&["A=([0,2]∪[3,4])"], "abs(A)"), 3.0);
    // f^{-1}([1,4]) = [−2, −1] ∪ [1, 2]
    close(value(&[SQUARE], "m ( f^(-1)([1,4]) )"), 2.0);
    close(value(&[SQUARE, "B=⦃x∣x∈([1,4])⦄"], "m ( f^(-1)(B))"), 2.0);
}

#[test]
fn countable_sets_have_no_length() {
    for text in ["{lambda} (ℚ∩[0,1])", "{lambda} (⦃x∣(x∈ℚ)∧(0<=x<=1)⦄)", "{lambda} (ℚ)", "{lambda} (ℤ)", "{lambda} (⦃1/n∣n∈ℕ⦄)"] {
        close(value(&[], text), 0.0);
        assert!(kind(&[], text).contains("可算"), "{text}: {}", kind(&[], text));
    }
    close(value(&[], "{lambda} ([0,1]∖ℚ)"), 1.0);
    // 有理数だけの所と、全部の所を混ぜる: [0,1] ∪ (ℚ∩[2,5])
    close(value(&[], "{lambda} ([0,1]∪(ℚ∩[2,5]))"), 1.0);
}

#[test]
fn areas_and_volumes() {
    let pi = std::f64::consts::PI;
    close(value(&[DISC], "{lambda} (D)"), pi);
    close(value(&[DISC], "{area} (D)"), pi);
    assert_eq!(exact(&[DISC], "{area} (D)"), r"\pi");
    close(value(&[], "{lambda} ([0,1]×[0,2])"), 2.0);
    assert!(kind(&[DISC], "mu (D)").contains("面積"));
    // 有理点・円周の面積は 0、ℚ×[0,1] も 0
    close(value(&[], "{lambda} ((ℚ∩[0,1])×[0,1])"), 0.0);
    close(value(&[], "{area} (⦃(x,y)∣x^(2)+y^(2)=1⦄)"), 0.0);
    close(value(&[], "{area} (⦃(x,y)∣(x∈ℚ)∧(y∈ℚ)∧(x^(2)+y^(2)<=1)⦄)"), 0.0);
    let v = value(&[], "{volume} (⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄)");
    assert!((v - 4.0 * pi / 3.0).abs() < 1e-6, "{v}");
    // 格子点: x² + y² ≤ 4 に 13 個
    close(value(&[], "{count} (⦃(x,y)∣(x∈ℤ)∧(y∈ℤ)∧(x^(2)+y^(2)<=4)⦄)"), 13.0);
}

#[test]
fn regions_without_end() {
    let area = |t: &str| value(&[], &format!("{{area}} (⦃(x,y)∣{t}⦄)"));
    // 有界だと区間演算で確かめられない、放物線と直線の間: 1/6・9/2・4/3
    close(area("x^(2)<=y<=x"), 1.0 / 6.0);
    close(area("x^(2)<=y<=x+2"), 4.5);
    close(area("x^(2)<=y<=1"), 4.0 / 3.0);
    assert_eq!(exact(&[], "{area} (⦃(x,y)∣x^(2)<=y<=x⦄)"), r"\frac{1}{6}");
    // ∫ e^{-x²} = √π・∫_1^∞ 1/x² = 1・∫_1^∞ 1/x = ∞
    assert!((area("0<y<e^(-x^(2))") - std::f64::consts::PI.sqrt()).abs() < 1e-8);
    assert!((area("x>1,0<y<1/x^(2)") - 1.0).abs() < 1e-8);
    close(area("x=y"), 0.0);
    // ∫_2^∞ dx/(x ln x) はとてもゆっくり ∞ へ。有限の値を出さない
    assert!(error(&["{area} (⦃(x,y)∣x>2,0<y<1/(x ln(x))⦄)"]).contains("決められません"));
    assert!((area("0<y<1/(1+x^(2))") - std::f64::consts::PI).abs() < 1e-6);
    assert_eq!([area("y>x^(2)"), area("x>1,0<y<1/x"), area("x+y>0")], [f64::INFINITY; 3]);
}

#[test]
fn infinite_parts_keep_their_sign() {
    assert_eq!(value(&["d mu =-1/x dx,x>0"], "mu ((0,1])"), f64::NEG_INFINITY);
    // 正の部分も負の部分も ∞: 値を作らない
    assert!(error(&["d mu =1/x dx", "mu ([-1,1])"]).contains("決められません"));
    // 0 倍・長さ 0 の所は、∞ があっても 0
    close(value(&["mu =0 {lambda}"], "mu (ℝ)"), 0.0);
    close(value(&[], "{area} (ℝ×⦃0⦄)"), 0.0);
    // 有限個の長方形では、限りなく伸びる線を覆えない
    assert_eq!(value(&[], "conj(J) (ℝ×⦃0⦄)"), f64::INFINITY);
    assert!(error(&["conj(J) (⦃(x,y)∣y=x^(2)⦄)"]).contains("限りなく"));
    close(value(&[], "conj(J) (⦃(x,y)∣x^(2)+y^(2)=1⦄)"), 0.0);
}

#[test]
fn equal_elements_are_counted_once() {
    close(value(&[], "{count} (⦃1,1,2⦄)"), 2.0);
    close(value(&[], "{count} (⦃2, sqrt(2)^(2),1/3,2/6⦄)"), 2.0);
}

#[test]
fn sliders_are_noticed() {
    // スライダーを動かしたら計算し直すように、使った名前を知らせる
    for text in ["m (⦃x∣x^(2)<c⦄)", "m ([0,c])", "mu ([0,1])", "conj(J) ([0,c])", "{delta}_1([0,c])"] {
        let s = Sheet::new(&["mu =c {lambda}", text]).param("c", 0.25);
        assert!(s.read(1).unwrap().used_params.contains(&"c".to_string()), "{text}");
    }
    let s = Sheet::new(&["S=f^(-1)([0,c])", SQUARE, "m (S)"]).param("c", 0.25);
    let l = s.read(2).unwrap();
    assert!(l.used_params.contains(&"c".to_string()) && l.used.contains(&"S".to_string()) && l.used.contains(&"f".to_string()), "{:?} {:?}", l.used, l.used_params);
}

#[test]
fn sequences_of_lengths() {
    // a_n = λ([0, 1/n] ∪ [2, 3]) = 1 + 1/n は数の列
    close(value(&["a_(n)=m ([0,1/n]∪[2,3])"], "a_(4)"), 1.25);
    assert!(!kind(&[], "a_(n)=m ([0,1/n]∪[2,3])").contains("集合"));
    // 終わりの無い ⋃ の行も描ける
    let k = kind(&[], "T=⦃x∣@bigcup(n; 1<=n<=∞) (n<=x<=n+2^(-n))⦄");
    assert!(k.contains("番号 8 まで"), "{k}");
    close(value(&["T=⦃x∣@bigcup(n; 1<=n<=∞) (n<=x<=n+2^(-n))⦄"], "m (T)"), 1.0);
}

#[test]
fn undecided_sets_are_not_guessed() {
    // 数直線の全体では、いくつもの区間に分かれて終わらない
    for text in ["m (⦃x∣sin x+sin( sqrt(2) x)>1⦄)", "m ( @limsup(n,∞) [0, sin (n^(2))])"] {
        let e = error(&[text]);
        assert!(e.contains("決められません"), "{text}: {e}");
    }
    // sin n は [−1, 1] に詰まるので、上極限は [0, 1)（文書 33 の残りの組 2）
    close(value(&[], "m ( @limsup(n,∞) [0, sin n])"), 1.0);
    // 解いた端が式に直せない集合（cos x = x）は、厳密値を名乗らない
    close(value(&[], "m (⦃x∣cos(x)>x,x>0⦄)"), 0.7390851332151607);
    assert!(exact(&[], "m (⦃x∣cos(x)>x,x>0⦄)").contains("NotFound"));
    // 決まっていない文字
    assert!(error(&["m (⦃x∣0<x<q⦄)"]).contains('q'));
}

// ---------------------------------------------------------------------------
// 測度の値（2.6）
// ---------------------------------------------------------------------------

#[test]
fn a_density_and_a_point() {
    for (text, want) in [("mu ([0,1])", 5.0), ("mu ([0,1))", 2.0), ("mu (⦃1⦄)", 3.0), ("mu ((1,2])", 2.0), ("mu ([0,1]∖ℚ)", 2.0), ("mu (ℚ∩[0,1])", 3.0)] {
        close(value(&[MIXED], text), want);
    }
    assert_eq!(exact(&[MIXED], "mu ([0,1])"), "5");
    assert_eq!(value(&[MIXED], "mu (ℝ)"), f64::INFINITY);
    assert!(kind(&[], MIXED).contains("測度"), "{}", kind(&[], MIXED));
    // 番号の付いた名前・ほかの測度から作る
    close(value(&["{mu}_1= {lambda} + {delta}_0", "nu =2 {mu}_1"], "nu ([0,3])"), 8.0);
    close(value(&[], "( {lambda} + {delta}_0)([0,1])"), 2.0);
    close(value(&[], "{delta}_1([0,2])"), 1.0);
    close(value(&[], "{delta}_1([2,3])"), 0.0);
    // 重みがスライダー
    close(value_in(Sheet::new(&["mu ={lambda}+c {delta}_0", "mu ([0,1])"]).param("c", 4.0), 1), 5.0);
}

#[test]
fn densities() {
    // dμ = e^{-x} dx（x ≥ 0）
    close(value(&[EXP], "mu ([0,1])"), 1.0 - (-1f64).exp());
    close(value(&[EXP], "mu (ℝ)"), 1.0);
    assert_eq!(exact(&[EXP], "mu (ℝ)"), "1");
    close(value(&["d mu =e^(-x) @indicator( @cases(1, 0<=x; 0) ) dx"], "mu ([-1,1])"), 1.0 - (-1f64).exp());
    // μ(A) = ∫_A 2x dx と dν = x dμ
    let twice = "mu (A)= @intset((x,y),(x,y)∈A; {d_x})(2 abs(x))";
    close(value(&[twice], "mu ([0,3])"), 9.0);
    close(value(&["d nu =3 d {lambda}"], "nu ([0,2])"), 6.0);
    close(value(&["mu = {lambda} + {delta}_2", "d nu =x^(2) d mu"], "nu ([0,3])"), 13.0);
    close(value(&["d mu =2dx+3 {delta}_1"], "mu ([0,1])"), 5.0);
    // 発散する密度は ∞
    assert_eq!(value(&["d mu =1/x dx,x>0"], "mu ((0,1])"), f64::INFINITY);
    // 平面: e^{-x²-y²} の全体は π、xy は [0,1]² で 1/4
    let v = value(&["d mu =e^(-x^(2)-y^(2))dxdy"], "mu ([-9,9]×[-9,9])");
    assert!((v - std::f64::consts::PI).abs() < 1e-8, "{v}");
    close(value(&["d mu =x y dA"], "mu ([0,1]×[0,1])"), 0.25);
}

#[test]
fn a_distribution_function() {
    // F(x) = x + ⌊x⌋: (0, 2] は 2 + 2、(0, 2) は 2 + 1、{1} は 1
    let rows = ["F(x)=x+floor(x)", "mu ((a,b])=F(b)-F(a)"];
    for (text, want) in [("mu ((0,2])", 4.0), ("mu ((0,2))", 3.0), ("mu (⦃1⦄)", 1.0), ("mu ([0,2])", 5.0), ("mu ([0.2,0.7])", 0.5)] {
        close(value(&rows, text), want);
    }
    let e = error(&["F(x)=-x", "mu ((a,b])=F(b)-F(a)", "mu ([0,1])"]);
    assert!(e.contains('負'), "{e}");
}

#[test]
fn points_without_end() {
    // Σ_{n≥1} 2^{-n} δ_{1/n}: [1/4, 1] に入るのは n = 1..4 で 15/16
    let rows = ["mu = @sum(n,1,∞) 2^(-n) @pointmass(1/n)"];
    close(value(&rows, "mu ([1/4,1])"), 0.9375);
    assert_eq!(exact(&rows, "mu ([1/4,1])"), r"\frac{15}{16}");
    close(value(&rows, "mu (ℝ)"), 1.0);
    // (0, 1/2] は n ≥ 2 で 1/2、{0} は 0
    close(value(&rows, "mu ((0,1/2])"), 0.5);
    close(value(&rows, "mu (⦃0⦄)"), 0.0);
    // さいころ: 偶数の目
    let dice = ["P= @sum(k,1,6) ((1)/(6)) @pointmass(k)"];
    close(value(&dice, "P(⦃2,4,6⦄)"), 0.5);
    close(value(&["mu = {count}"], "mu ([1,4]∩ℤ)"), 4.0);
}

#[test]
fn moved_measures() {
    // ν = f_*(λ|[0,1])、f = x²: ν([0, 1/4]) = 1/2
    for nu in ["nu =f_(*)( @restrict({lambda},[0,1]) )", "nu = @restrict({lambda},[0,1]) ∘f^(-1)"] {
        close(value(&[SQUARE, nu], "nu ([0,((1)/(4))])"), 0.5);
        close(value(&[SQUARE, nu], "nu (ℝ)"), 1.0);
        assert_eq!(exact(&[SQUARE, nu], "nu ([0,((1)/(4))])"), r"\frac{1}{2}");
    }
    // 点の重みは f(a) に移る: f_*(3δ_{-1} + λ|[0,1]) の {1} は 3
    close(value(&[SQUARE, "mu =3 @pointmass(-1)+ @restrict({lambda},[0,1])", "nu =f_(*) mu"], "nu (⦃1⦄)"), 3.0);
    close(value(&[SQUARE], "f_(*) {lambda} ([0,4])"), 4.0);
    // 制限
    close(value(&["mu = @restrict({lambda},[0,2])"], "mu ([1,5])"), 1.0);
}

#[test]
fn products() {
    // μ×ν の長方形は掛け算: (2λ+3δ_1)([0,1]) · λ([0,2]) = 5 · 2
    let rows = [MIXED, "nu = {lambda}", "Q= mu × nu"];
    close(value(&rows, "Q([0,1]×[0,2])"), 10.0);
    close(value(&[MIXED, "nu = {lambda}"], "( mu × nu )([0,1]×[0,2])"), 10.0);
    // δ_1 の側は、x = 1 で切った長さ: {y ≤ x} ∩ [0,1]² は 2·(1/2) + 3·1 = 4
    close(value(&rows, "Q(⦃(x,y)∣(0<=y<=x)∧(0<=x<=1)⦄)"), 4.0);
    close(value(&["mu = @pointmass((0,1))+ 2 @pointmass((1,0))", DISC], "mu (D)"), 3.0);
    close(value(&["mu = @pointmass((0,1))+ 2 @pointmass((1,1))", DISC], "mu (D)"), 1.0);
}

#[test]
fn distributions_of_random_numbers() {
    // U(0, 4) の [1, 2] は 1/4、有限集合・二項分布・ポアソン分布は点の重み
    close(value(&["X∼U(0,4)"], "P_(X)([1,2])"), 0.25);
    close(value(&["X∼U(0,4)", "mu = {P_X}"], "mu ([1,2])"), 0.25);
    close(value(&["X∼Bin(2,1/2)"], "P_(X)(⦃1⦄)"), 0.5);
    close(value(&["X∼ {Poisson} (2)"], "P_(X)(⦃0⦄)"), (-2f64).exp());
    close(value(&["X∼N(0,1)"], "P_(X)([0,∞))"), 0.5);
    // Y = X² の分布は、写した測度: P(X² ≤ 1/4) = 1/2（X は [0,1] で一様）
    close(value(&["X∼U(0,1)", "Y=X^(2)"], "P_(Y)([0,1/4])"), 0.5);
}

// ---------------------------------------------------------------------------
// 逆像・外測度・容積・上極限（2.7a）
// ---------------------------------------------------------------------------

#[test]
fn preimages_are_sets() {
    assert!(kind(&[SQUARE], "2∈f^(-1)([1,4])").contains("真"));
    assert!(kind(&[SQUARE], "3∈f^(-1)([1,4])").contains("偽"));
    assert_eq!(value(&[SQUARE], "m (f^(-1)([1,4])∩[0,5])"), 1.0);
    assert_eq!(value(&[SQUARE, "S=f^(-1)([1,4])"], "m (S)"), 2.0);
    // 有限の写像（関係）の逆像は、今までの道のまま（ここで書き直した行には、機能の名前だけの重ねる絵が付く）
    let map = "f=⦃(1,0),(2,1),(3,1)⦄";
    for text in ["f^(-1)[⦃1⦄]", "S=f^(-1)[⦃1⦄]"] {
        assert!(Sheet::new(&[map, text]).read(1).unwrap().over.is_none(), "{text}");
    }
}

#[test]
fn rational_points_are_measured_three_ways() {
    let q = "(ℚ∩[0,1])";
    for (text, want) in [("conj(J)", 1.0), ("{under_J}", 0.0), ("mu ^(∗)", 0.0), ("{lambda}_(*)", 0.0), ("m^(∗)", 0.0)] {
        close(value(&[], &format!("{text} {q}")), want);
    }
    // 違いを 1 行で
    let k = kind(&[], &format!("conj(J) {q}"));
    assert!(k.contains("外測度は 0"), "{k}");
    close(value(&[], "{outercontent} ([0,1]∖ℚ)"), 1.0);
    close(value(&[], "{innercontent} ([0,1]∖ℚ)"), 0.0);
    close(value(&[], "{innercontent} ([0,2]∪(ℚ∩[2,3]))"), 2.0);
    close(value(&[], "{outercontent} ([0,2]∪(ℚ∩[2,3]))"), 3.0);
    // 1/n の集まりは 0 に集まるので、有限個の短い区間で覆える
    close(value(&[], "conj(J) (⦃1/n∣n∈ℕ⦄)"), 0.0);
    assert_eq!(value(&[], "conj(J) (ℕ)"), f64::INFINITY);
    // 平面の有理点
    close(value(&[], "conj(J) ((ℚ∩[0,1])×(ℚ∩[0,2]))"), 2.0);
    close(value(&[], "{under_J} ((ℚ∩[0,1])×(ℚ∩[0,2]))"), 0.0);
    close(value(&[DISC], "conj(J) (D)"), std::f64::consts::PI);
}

#[test]
fn upper_and_lower_limits_of_sets() {
    // A_n = [0, 1 + (−1)^n/2]: lim sup = [0, 3/2]・lim inf = [0, 1/2]
    let a = "[0,1+(((-1)^(n))/(2))]";
    close(value(&[], &format!("m ( @limsup(n,∞) {a})")), 1.5);
    close(value(&[], &format!("m ( @liminf(n,∞) {a})")), 0.5);
    assert_eq!(exact(&[], &format!("m ( @limsup(n,∞) {a})")), r"\frac{3}{2}");
    let named = "A_(n)=[0,1+(((-1)^(n))/(2))]";
    close(value(&[named], "m ( @limsup(n,∞) A_(n))"), 1.5);
    close(value(&[named], "m (A_3)"), 0.5);
    close(value(&[named, "S= @limsup(n,∞) A_(n)"], "m (S)"), 1.5);
    for (rows, text, truth) in [
        (vec![named, "S= @limsup(n,∞) A_(n)"], "3/2∈S", "真"),
        (vec![named, "S= @limsup(n,∞) A_(n)"], "1.6∈S", "偽"),
        (vec![named, "S= @liminf(n,∞) A_(n)"], "1/2∈S", "真"),
        (vec![named, "S= @liminf(n,∞) A_(n)"], "1∈S", "偽"),
        // (0, 1/n) はどの点もいつか外れる。[0, 1/n) は 0 だけが残る
        (vec!["S= @limsup(n,∞) [0,1/n)"], "0∈S", "真"),
        (vec!["S= @limsup(n,∞) [0,1/n)"], "0.001∈S", "偽"),
        // [0, 1 − 1/n] は 1 に届かない
        (vec!["S= @liminf(n,∞) [0,1-1/n]"], "1∈S", "偽"),
        (vec!["S= @liminf(n,∞) [0,1-1/n]"], "0.999∈S", "真"),
        // e^{-n} は丸めですぐ消えるが、1 には届かない
        (vec!["S= @limsup(n,∞) [0,1-e^(-n)]"], "1∈S", "偽"),
        (vec!["S= @limsup(n,∞) [0,1+e^(-n))"], "1∈S", "真"),
    ] {
        let k = kind(&rows, text);
        assert!(k.contains(truth), "{rows:?} {text}: {k}");
    }
    // 行だけでも、数直線の集合として描く
    assert_eq!(kind(&[named], "@limsup(n,∞) A_(n)"), kind(&[], "⦃x∣x∈([0,1]∪[1,1.5])⦄"));
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 塗りの三角形の面積の和
fn painted(s: &Scene, name: &str) -> f64 {
    let area = |t: &[[f64; 3]]| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs();
    s.fills.iter().filter(|l| l.name == name).map(|l| points(l).chunks_exact(3).map(area).sum::<f64>()).sum()
}

#[test]
fn a_measure_is_drawn() {
    let s = Sheet::new(&[MIXED]).scene(0);
    // 密度 2 の下を、見えている横幅 20 で塗る
    close(painted(&s, "密度"), 40.0);
    // 点の重みは (1, 3) の ●
    let dots: Vec<_> = s.points.iter().filter(|l| l.name == "点の重み").flat_map(points).collect();
    assert_eq!(dots, [[1.0, 3.0, 0.0]]);
    assert_eq!(s.lines.iter().filter(|l| l.name == "点の重み").count(), 1);
}

#[test]
fn the_paint_can_be_turned_off() {
    let s = Sheet::new(&[MIXED]).set("paint", false).scene(0);
    // 塗りの層は残る（⚙ の「面の濃さ」の欄が消えて、下の欄が動かないように）が、面積は無い
    assert_eq!((s.fills.len(), s.fills[0].len()), (1, 3));
    close(painted(&s, ""), 0.0);
    let s = Sheet::new(&[MIXED]).set("atoms", false).scene(0);
    assert!(s.points.is_empty() && painted(&s, "密度") > 0.0);
    // 覆う段の数
    let s = Sheet::new(&["conj(J) (ℚ∩[0,1])"]).set("stages", 3).over(0);
    assert_eq!(s.frames.unwrap().times, [1.0, 2.0, 3.0]);
}

#[test]
fn the_part_above_the_set_is_painted() {
    let s = Sheet::new(&[MIXED, "mu ([0,1]∪[2,4])"]).over(1);
    close(painted(&s, "集合の上の部分"), 6.0);
    // 集合そのものは軸の上の太い線
    let on = s.lines.iter().find(|l| l.name == "集合" && l.role == Role::Result).expect("集合の線");
    assert!(points(on).iter().any(|p| p[0] == 4.0 && p[1] == 0.0));
    // 1 は集合の中なので ● が付く
    assert_eq!(s.points.iter().filter(|l| l.name == "点の重み").map(|l| l.len()).sum::<usize>(), 1);
    let s = Sheet::new(&[MIXED, "mu ([2,4])"]).over(1);
    assert_eq!(s.points.iter().filter(|l| l.name == "点の重み").map(|l| l.len()).sum::<usize>(), 0);
    // 半直線に制限した密度: ∫_0^2 e^{-x} dx
    let s = Sheet::new(&[EXP, "mu ([-1,2])"]).over(1);
    assert!((painted(&s, "集合の上の部分") - (1.0 - (-2f64).exp())).abs() < 1e-3);
}

#[test]
fn covers_get_shorter() {
    // 被覆の絵は ▶ のコマ。外測度の被覆は、有理点を短い区間で覆う
    let s = Sheet::new(&["mu ^(∗)(ℚ∩[0,1])"]).over(0);
    let f = s.frames.as_ref().expect("▶ のコマ");
    assert!(f.times.len() >= 4 && f.texts.iter().all(|t| t.contains("合計")), "{:?}", f.texts);
    let s = Sheet::new(&["conj(J) (ℚ∩[0,1])"]).over(0);
    assert!(s.frames.as_ref().expect("▶ のコマ").texts.last().unwrap().contains("合計 1"));
}

/// 制限 μ|_A の A が、名前の付いた集合（区間・和集合・平面の領域）
#[test]
fn a_measure_restricted_to_a_named_set() {
    // 画面で新しく書いた行は、印のある形（`latexToSetText`）で渡る
    for a in ["A=[0,2]", "A=⦃x∣x∈([0,2])⦄"] {
        restricted_to(a);
    }
}

fn restricted_to(a: &str) {
    let nu = "nu = @restrict(mu,A)";
    close(value(&[a, "mu =2 {lambda}", nu], "nu ([1,5])"), 2.0);
    close(value(&[nu, "mu =2 {lambda}", a], "nu ([1,5])"), 2.0);
    close(value(&[a, "nu = @restrict({lambda},A)"], "nu ([1,5])"), 1.0);
    close(value(&[a, "nu = 3 @restrict({lambda},A)+ {delta}_1"], "nu ([1,5])"), 4.0);
    close(value(&["A=[0,1]∪[2,3]", "nu = @restrict({lambda},A)"], "nu ([0,5])"), 2.0);
    close(value(&[DISC, "nu = @restrict({lambda},D)"], "nu (D)"), std::f64::consts::PI);
    // 大きさを名前にして、続きの計算に使う
    close(value(&[a], "{lambda}(A)+1"), 3.0);
    close(value(&[a, "mu =2 {lambda}"], "mu (A)+1"), 5.0);
    assert_eq!(kind(&[a], "k={lambda}(A)"), "パラメータ");
    assert_eq!(kind(&[a, "mu =2 {lambda}"], "k=mu (A)"), "パラメータ");
    // 要素ごとの計算は今までどおり
    assert_eq!(kind(&[a], "B=2A"), "B の定義");
    assert!(kind(&[a, "mu =2 {lambda}"], nu).contains("測度"), "{}", kind(&[a, "mu =2 {lambda}"], nu));
}
