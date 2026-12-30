//! 式・概念集の読み取り（文書 21 の RD14。`docs/plan-catalog-reading.md` の D19〜D23）: 意味の無かった記号に意味を付ける。
//! 集合の包含（claim::sets）・部分集合を動く和・行列のクロネッカー積 ⊗ と直和 ⊕・上極限と下極限・漸近等価・一様収束と収束の矢印（claim::limits）・
//! ダランベール演算子 □・多項式の次数 deg。式は latex.ts が変えた後の、計算エンジンの文字で書く（LaTeX → 文は `web/src/lib/latexCatalogRd14.test.ts`）。
//! 値は Wolfram で確かめた（KroneckerProduct・ArrayFlatten・Subsets・DiscreteMaxLimit・MaxLimit・Limit・CoefficientRules）

use graph_core::equation::{compile_with, eval_constant, eval_constant_items, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::{definitions, plot, MeshResult};

/// 計算エンジンだけで読んだ結果（種類の文。誤りなら Err）
fn compiled(src: &str, defs: &str) -> Result<String, String> {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    compile_with(src, &params, &Space::standard()).map(|p| {
        let mut k = kind_label().unwrap_or_else(|| p.kind_label());
        for n in notes() {
            k.push_str(&format!("（{n}）"));
        }
        k
    })
}

fn kind(src: &str, defs: &str) -> String {
    compiled(src, defs).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn error(src: &str, defs: &str) -> String {
    match compiled(src, defs) {
        Ok(k) => panic!("{src} が誤りにならない（{k}）"),
        Err(e) => e,
    }
}

fn is_true(src: &str, defs: &str) -> String {
    let k = kind(src, defs);
    assert!(k.starts_with("成り立つ（真）"), "{src}: {k}");
    k
}

fn on_samples(src: &str) -> String {
    let k = kind(src, "");
    assert!(k.starts_with("調べた点では成り立つ") && !k.contains("（真）"), "{src}: {k}");
    k
}

fn is_false(src: &str, defs: &str) -> String {
    let k = kind(src, defs);
    assert!(k.starts_with("成り立たない（偽）"), "{src}: {k}");
    k
}

/// 定義を入れて、数の値
fn value(src: &str, defs: &str) -> f64 {
    let _d = install(Defs::parse(defs, &Params::new()));
    eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 定義を入れて、行列・組の成分の値（行の順）
fn items(src: &str, defs: &str) -> Vec<f64> {
    let _d = install(Defs::parse(defs, &Params::new()));
    eval_constant_items(src, &Params::new()).unwrap_or_else(|e| panic!("{src}: {e}")).iter().map(|c| c.re).collect()
}

fn draw(src: &str, defs: &str) -> MeshResult {
    draw_with(src, defs, "", &[])
}

/// スライダー（`names` はカンマ区切り、`values` は名前ごとに実部・虚部）を付けて描く
fn draw_with(src: &str, defs: &str, names: &str, values: &[f64]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let m = plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    definitions("");
    m
}

/// 集合の包含（D20）: 有限集合・区間・数の集合は正確に、条件の集合は式のまま（決まらなければ表示範囲の格子で）。偽なら反例
#[test]
fn subset_claims() {
    is_true("⦃1,2⦄⊂⦃1,2,3⦄", "");
    let k = is_false("⦃1,4⦄⊆⦃1,2,3⦄", "");
    assert!(k.contains("4 は左にあって右にありません"), "{k}");
    is_true("[0,1]⊊[0,2]", "");
    let k = is_false("[0,1]⊊[0,1]", "");
    assert!(k.contains("等しい"), "{k}");
    // 条件の集合: 単位円板 ⊆ 帯 |x| < 1 は真、逆は偽で反例（原点に最も近い格子の点）
    let k = is_true("⦃(x,y)∣x^(2)+y^(2)<1⦄ ⊂ ⦃(x,y)∣abs(x)<1⦄", "");
    assert!(!k.contains("証明ではない"), "多項式の条件は、式のまま決まる: {k}");
    let k = is_false("⦃(x,y)∣abs(x)<1⦄ ⊂ ⦃(x,y)∣x^(2)+y^(2)<1⦄", "");
    assert!(k.contains("は左にあって右にありません") && k.contains("格子"), "{k}");
    assert!(!k.contains("10"), "反例は原点に近い点（表示範囲の端でない）: {k}");
    // ⊇・⊄・⊈・数の集合・鎖・= と混ぜた鎖
    is_true("⦃1,2,3⦄⊇⦃2⦄", "");
    is_true("⦃1,2⦄⊄⦃1⦄", "");
    is_false("⦃1⦄⊈⦃1,2⦄", "");
    is_true("ℕ⊆ℤ⊆ℝ", "");
    let k = is_false("ℝ⊆ℚ", "");
    assert!(k.contains("√2"), "{k}");
    is_true("⦃1,2⦄⊆[0,3]=[0,3]", "");
    let k = is_false("⦃1,2⦄⊆[0,3]⊆[0,2]", "");
    assert!(k.contains("2 つ目の ⊆ が成り立ちません"), "{k}");
    // 区間と区間の端（開・閉）
    is_true("(0,1)⊆[0,1]", "");
    let k = is_false("[0,1]⊆(0,1]", "");
    assert!(k.contains("0 は左にあって右にありません"), "{k}");
    // 名前を付けた集合
    is_true("A⊆B", "A = ⦃1,2⦄\nB = ⦃x∣0≤x≤5⦄");
    let k = is_false("B⊆A", "A = ⦃1,2⦄\nB = ⦃x∣0≤x≤5⦄");
    assert!(k.contains("は左にあって右にありません"), "{k}");
}

/// ⊂ は ⊆ と同じ（等しくてもよい）と、読み方の行に書く（D20）
#[test]
fn subset_reading_line() {
    is_true("⦃1,2⦄⊂⦃1,2⦄", "");
    let m = draw("⦃1,2⦄⊂⦃1,2⦄", "");
    assert!(m.ellipsis_reading().contains("等しくてもよい"), "{}", m.ellipsis_reading());
    let m = draw("⦃1,2⦄⊆⦃1,2⦄", "");
    assert_eq!(m.ellipsis_reading(), "", "⊆ には読み方の行を出さない");
}

/// 定義の無い名前の包含は確かめず、読み取りの誤りでない誤り（378・434）
#[test]
fn undefined_sets() {
    assert_eq!(error("{cal_O}_(X)⊂ {cal_P} (X)", ""), "集合 O_X の定義がありません");
    assert_eq!(error("I_1⊆I_2⊆…⊆I_(n)=I_(n+1)=…", ""), "集合 I_1 の定義がありません");
    assert_eq!(error("A⊆⦃1,2⦄", ""), "集合 A の定義がありません");
}

/// 部分集合を動く和（443 の形）: |J| は要素の数、集合の位置の J はその部分集合
#[test]
fn subset_sums() {
    assert_eq!(value("@sumset(J; J⊆⦃1,2,3⦄) 1", ""), 8.0);
    assert_eq!(value("@sumset(J; ∅≠J⊆⦃1,2,3⦄) (-1)^(abs(J)-1)", ""), 1.0);
    assert_eq!(value("@sumset(J; J⊆⦃1,2,3⦄, J≠∅) (-1)^(abs(J)-1)", ""), 1.0);
    // 真部分集合（全体を除く）
    assert_eq!(value("@sumset(J; J⊊⦃1,2,3⦄) 1", ""), 7.0);
    // 部分集合の要素の和の合計（Wolfram: Total[Total /@ Subsets[{1, 2, 3}]] = 24）
    assert_eq!(value("@sumset(J; J⊆⦃1,2,3⦄) @sumset(j; j∈J) j", ""), 24.0);
    // 名前の集合
    assert_eq!(value("@sumset(J; J⊆S) abs(J)", "S = ⦃1,2,3,4⦄"), 32.0);
    // 積
    assert_eq!(value("@prodset(J; ∅≠J⊆⦃1,2⦄) (abs(J)+1)", ""), 12.0);
    // 要素が 16 個を超える集合は誤り
    let _d = install(Defs::parse("", &Params::new()));
    let e = eval_constant("@sumset(J; J⊆⦃1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17⦄) 1").unwrap_err();
    assert!(e.contains("16 個まで"), "{e}");
}

/// 行列のクロネッカー積・直和（D21）。数の ⊕ は今のまま XOR の論理（数どうしの値は無い）、数どうしの ⊗ は誤り
#[test]
fn kronecker_and_direct_sum() {
    // Wolfram: KroneckerProduct[{{1,2},{3,4}},{{0,1},{1,0}}]
    assert_eq!(items("⟦1,2;3,4⟧⊗⟦0,1;1,0⟧", ""), [0., 1., 0., 2., 1., 0., 2., 0., 0., 3., 0., 4., 3., 0., 4., 0.]);
    // Wolfram: ArrayFlatten[{{{{1,2},{3,4}},0},{0,{{0,1},{1,0}}}}]
    assert_eq!(items("⟦1,2;3,4⟧⊕⟦0,1;1,0⟧", ""), [1., 2., 0., 0., 3., 4., 0., 0., 0., 0., 0., 1., 0., 0., 1., 0.]);
    // 累乗 A^{⊗2}（Wolfram: KroneckerProduct[A, A]）
    assert_eq!(items("⟦1,2;3,4⟧^(⊗2)", ""), [1., 2., 2., 4., 3., 4., 6., 8., 3., 6., 4., 8., 9., 12., 12., 16.]);
    // 名前の行列
    assert_eq!(items("A⊕A", "A = ⟦1,2;3,4⟧"), [1., 2., 0., 0., 3., 4., 0., 0., 0., 0., 1., 2., 0., 0., 3., 4.]);
    assert_eq!(value("@det(A⊗A)", "A = ⟦1,2;3,4⟧"), 16.0);
    // 添字で重ねた直和・クロネッカー積
    assert_eq!(items("@bigoplus(i,1,2) ⟦i,0;0,i⟧", ""), [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 2., 0., 0., 0., 0., 2.]);
    assert_eq!(value("@tr(@bigotimes(i,1,2) ⟦i,1;0,1⟧)", ""), 6.0);
    // 抽象の V_i は定義が無い（315）
    let _d = install(Defs::parse("", &Params::new()));
    assert_eq!(eval_constant("@bigoplus(i,1,3) V_(i)").unwrap_err(), "V_i の定義がありません（V_i = … の行で定義してください）");
    // 数の ⊕ は 0・1 の値の XOR（文書 32 の BA1）。0・1 でない数は値なし
    assert!(eval_constant("3⊕5").map_or(true, |v| v.is_nan()));
    assert!(compiled("x>0 ⊕ y>0", "").is_ok(), "論理の ⊕ が読めない");
    assert_eq!(error("3⊗5", ""), "⊗ は行列どうしで使えます（数どうしの積は · で書いてください）");
    // 6×6 を超える積は、成分が全部数のときだけ（文書 37 の LN1）
    assert_eq!(kind("⟦1,2,3;4,5,6;7,8,9⟧⊗⟦1,2,3;4,5,6;7,8,9⟧", ""), "9×9 の行列");
    let e = error("⟦x,2,3;4,5,6;7,8,9⟧⊗⟦1,2,3;4,5,6;7,8,9⟧", "");
    assert!(e.contains("6×6"), "{e}");
}

/// 上極限・下極限（D22）: 今の @lim と同じ標本・外挿（Wolfram: DiscreteMaxLimit・DiscreteMinLimit・MaxLimit・MinLimit）
#[test]
fn limsup_liminf() {
    assert!((value("@limsup(n,∞) (-1)^(n)(1+((1)/(n)))", "") - 1.0).abs() < 1e-9);
    assert!((value("@liminf(n,∞) (-1)^(n)(1+((1)/(n)))", "") + 1.0).abs() < 1e-9);
    assert!((value("@limsup(n,∞) sin n", "") - 1.0).abs() < 1e-3);
    assert!((value("@liminf(n,∞) sin n", "") + 1.0).abs() < 1e-3);
    assert!((value("@limsup(x,0) sin ((1)/(x))", "") - 1.0).abs() < 1e-9);
    assert!((value("@liminf(x,0) sin ((1)/(x))", "") + 1.0).abs() < 1e-9);
    // 収束する列は極限と同じ・発散は ±∞（値の欄には出ないので、主張の行で）
    assert!(value("@limsup(n,∞) ((1)/(n))", "").abs() < 1e-9);
    is_true("@limsup(n,∞) n = ∞", "");
    is_true("@limsup(n,∞) (-1)^(n) n = ∞", "");
    is_true("@liminf(n,∞) (-1)^(n) n = -∞", "");
    is_true("@limsup(x,0) ((1)/(x^(2))) = ∞", "");
    // 抽象の a_n は読み取りの誤りでなく、定義が無い（906）
    let _d = install(Defs::parse("", &Params::new()));
    let e = eval_constant("@limsup(n,∞) a_(n)").unwrap_err();
    assert!(e.contains("a_n の定義がありません"), "{e}");
}

/// 漸近等価 f ∼ g（x → a）（D23）: lim f/g = 1 か。x → ∞ の主張の π(x) は素数の個数（文書 36 の RG9。前は π·x と読んで偽と答えていた）、
/// 引数が x そのものでない π(x + 1) は π·(x + 1)
#[test]
fn asymptotic_equivalence() {
    let k = is_true("@asymp(x,∞,(((x^(2)+1)/(x))),(x))", "");
    assert!(k.contains("f/g → 1.000"), "{k}");
    is_true("@asymp(x,0,(sin x),(x))", "");
    let k = is_false("@asymp(x,∞,(x^(2)),(x))", "");
    assert!(k.contains("+∞"), "{k}");
    let k = is_true("@asymp(x,∞,(pi (x)),(((x)/(ln x))))", "");
    assert!(k.contains("素数定理"), "{k}");
    let k = is_true("@asymp(x,∞,(pi (x+1)),(pi x))", "");
    assert!(k.contains("π·x"), "{k}");
}

/// 一様収束 ⇉・収束 →（D23）: sup|f_n − f| → 0、a_n → a。抽象の f_n は定義が無い（907）
#[test]
fn uniform_convergence_and_tends() {
    // 端と停留点の値の極限から決まるものは真。決まらない形は、x の点の見本だけで「真」とは言わない
    is_true("@unif((x^(n)),(0),x,0,0.5)", "");
    on_samples("@unif((ln(1+x^(2)/n)),(0),x,0,1)");
    // 根号の差は √u − √v ≤ √(u − v) と停留点で
    is_true("@unif((sqrt(x^(2)+1/n)-x),(0),x,0,1)", "");
    let k = is_false("@unif((x^(n)),(0),x,0,1)", "");
    assert!(k.contains("sup|f_n − f| → 1.000"), "{k}");
    is_true("@tends((((1)/(n))),(0))", "");
    is_false("@tends((((1)/(n))),(1))", "");
    // 点ごとの収束（範囲の格子の各点）
    is_true("@tends((x^(n)),(0),x,0,0.5)", "");
    let k = is_false("@tends((x^(n)),(0),x,0,1)", "");
    assert!(k.contains("x = 1"), "{k}");
    // 範囲が無ければ表示範囲（説明に書く）。sup|x/n| = 10/n
    let k = is_true("@unif((((x)/(n))),(0))", "");
    assert!(k.contains("表示範囲"), "{k}");
    // sup が n ごとに揺れる sin(nx)/n も、数列の極限が遠くの添字を見るようになって（#361）0 に近づくと言える（sup ≤ 1/n）
    is_true("@unif((((sin (n x))/(n))),(0))", "");
    // sin(nx) は、山の頂上を追えば sup が 1 のままと分かる
    is_false("@unif((sin (n x)),(0))", "");
    // ⇔ で結んだ行
    is_true("@unif((x^(n)),(0),x,0,0.5) ⇔ @unif((x^(n)),(0),x,0,0.5)", "");
    is_false("@unif((x^(n)),(0),x,0,0.5) ⇔ @unif((x^(n)),(0),x,0,1)", "");
    assert_eq!(error("@unif((f_(n)),(f)) ⇔ @unif((f_(n)),(f))", ""), "f_n の定義がありません（f_n = … の行で定義してください）");
}

/// ダランベール演算子 □f は、書き直した形 (1/c²)∂²f/∂t² − ∇²f と同じ図（201）。読み方の行に書く。
/// f = sin(x − 2t) + x²y なら □f = −2y（c = 2）
#[test]
fn dalembert_operator() {
    let defs = "f(x,y,t) = sin(x - 2t) + x^2 y";
    let (names, values) = ("c,t", &[2.0, 0.0, 0.5, 0.0]);
    let a = draw_with("z=@dalembert f(x,y,t)", defs, names, values);
    let b = draw_with("z=((1)/(c^(2))) @diff(t,2) (sin(x - 2t) + x^(2) y) - @lap (sin(x - 2t) + x^(2) y)", "", names, values);
    let (pa, pb) = (a.positions(), b.positions());
    assert!(!pa.is_empty());
    assert_eq!(pa.len(), pb.len());
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "□f と書き直した形の頂点");
    assert!(pa.chunks(3).all(|p| (p[2] + 2.0 * p[1]).abs() < 1e-3), "□f = −2y");
    assert!(a.ellipsis_reading().contains("Box"), "{}", a.ellipsis_reading());
    // 名前だけの中身: 媒介変数 u・定義の無い名前・引数の無い関数は誤り（201 の □u = … = 0 が、u = 定数の「真」にならない）
    let e = error("@dalembert u=((1)/(c^(2))) @diff(t,2) u - @lap u=0", "c = 1");
    assert!(e.starts_with("□u の u は媒介変数の名前です"), "{e}");
    assert!(error("z=@dalembert g", "").starts_with("g の定義がありません"));
    assert_eq!(error("z=@dalembert f", defs), "□f は □f(x, y, t) のように引数を付けて書いてください");
}

/// 多項式の全次数 deg（D19）
#[test]
fn polynomial_degree() {
    assert_eq!(value("@deg (x^(3)-2x+1)", ""), 3.0);
    assert_eq!(value("@deg (xy+x)", ""), 2.0);
    assert_eq!(value("@deg (x^(2) y^(3) - y)", ""), 5.0);
    assert_eq!(value("@deg (5)", ""), 0.0);
    assert_eq!(value("@deg p", "p(x) = x^4 - x"), 4.0);
    // 係数が打ち消し合う最高次は数えない
    assert_eq!(value("@deg ((x+1)^(2) - x^(2))", ""), 1.0);
    let _d = install(Defs::parse("", &Params::new()));
    assert_eq!(eval_constant("@deg ( sin x)").unwrap_err(), "deg は多項式だけに使えます");
}
