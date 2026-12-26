//! 「…」の略記の物差し（計画 `docs/plan-ellipsis.md` = 文書 19 の EL0）。
//!
//! 5 章の EL0 の表を全部ここに置く。今の動きで通るもの（1.2・2.6 の変えてはいけないもの）は ignore しない。
//! まだ通らないものは `#[ignore = "文書 19 の ELn"]` で、そのステップが入ったら外す。
//! 値は 2026-12-15 に Wolfram・Python（mpmath）で作った。式は `latex.ts` が変えた後の計算エンジンの文字で書く
//! （`latexEllipsis.test.ts` が今の変換を固定している）。
//! 読み方の文（`ellipsis_reading`）の確かめは EL1 で器（`el1_reading_is_empty_without_rules`）、EL2 で項の並びとリスト（`el2_reading_lines`）、EL3 で入れ子（`el3_reading_lines`）。
//! `core/tests/infinite_product.rs` の #283〜#285 のテストは EL10 で ignore を外した（ここの EL10 の行は重複でよい）。

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::{definitions, expand, plot, MeshResult};

// ---------------------------------------------------------------- 道具

/// 定義の行（`\n` 区切り）を入れて、定数の式の値を計算する
fn value_with(defs: &str, src: &str) -> Result<f64, String> {
    let _d = expand::install(expand::Defs::parse(defs, &Params::new()));
    graph_core::equation::eval_constant(src)
}

fn value(src: &str) -> Result<f64, String> {
    value_with("", src)
}

/// 値が `want` に絶対誤差 `tol` 以内
fn near(src: &str, want: f64, tol: f64) {
    let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((v - want).abs() <= tol, "{src}: {v}（正解 {want}、許す差 {tol}）");
}

/// 定義 `defs` のもとで、`src` の値が `want` に絶対誤差 `tol` 以内
fn near_with(defs: &str, src: &str, want: f64, tol: f64) {
    let v = value_with(defs, src).unwrap_or_else(|e| panic!("{defs} / {src}: {e}"));
    assert!((v - want).abs() <= tol, "{defs} / {src}: {v}（正解 {want}、許す差 {tol}）");
}

/// 誤りの文（誤りにならなければ失敗）
fn error_of(src: &str) -> String {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    match graph_core::equation::compile_with(src, &Params::new(), &graph_core::equation::Space::standard()) {
        Ok(p) => panic!("{src}: 誤りのはずが {} になった", p.kind_label()),
        Err(e) => e,
    }
}

fn exact(src: &str) -> (Outcome, String) {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    (r.outcome, r.latex)
}

/// 厳密値の答えの LaTeX（「=」で見つかったときだけ）
fn latex(src: &str) -> String {
    match exact(src) {
        (Outcome::Found(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

/// 推定（？）の答えの LaTeX
fn guess(src: &str) -> String {
    match exact(src) {
        (Outcome::Guess(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

/// 2 つの式の厳密値の LaTeX が同じ（同じものを別の書き方で書いた行は同じ答え。2.6）
fn same_latex(a: &str, b: &str) {
    assert_eq!(latex(a), latex(b), "{a} と {b}");
}

/// 3 次元・既定に近い範囲で描く（`notation.rs` と同じ入口）。`params` は (名前, 値) の並び
fn run(src: &str, defs: &str, params: &[(&str, f64)]) -> Result<MeshResult, String> {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        24,
        "t",
        &[0.0, 5.0],
        &names.join(","),
        &values,
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        0,
    )
    .map_err(|_| format!("{src} が描けない"))
}

fn mesh(src: &str) -> (Vec<f32>, Vec<u32>) {
    let m = run(src, "", &[]).unwrap();
    (m.positions(), m.indices())
}

/// 数列の極限のパネルの値（`limit_values` の 8 個）
fn limit_panel(src: &str, defs: &str, params: &[(&str, f64)]) -> Vec<f64> {
    run(src, defs, params).unwrap().limit_values()
}

const SQRT2: f64 = std::f64::consts::SQRT_2;
const PI: f64 = std::f64::consts::PI;

// ---------------------------------------------------------------- 今のまま（ignore しない）

/// 1.2: 今の等差のリストは、絵も文も今のまま（EL1・EL2 で壊さない）
#[test]
fn current_arithmetic_lists_stay() {
    assert_eq!(mesh("z=[1,2,…,10] x"), mesh("z=[1,2,3,4,5,6,7,8,9,10] x"));
    assert_eq!(mesh("z=[1,…,10] x"), mesh("z=[1,2,3,4,5,6,7,8,9,10] x"));
    assert_eq!(mesh("z=[1,3,…,9] x"), mesh("z=[1,3,5,7,9] x"));
    assert_eq!(mesh("z=[0.1,0.2,…,1] x"), mesh("z=[0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,0.9,1] x"));
    assert_eq!(mesh("z=[1,..., 3] x"), mesh("z=[1,2,3] x"));
    assert!(run("z=[1,2,…,10] x", "", &[]).unwrap().kind().ends_with("× 10"));
    // 行に 1 つだけ書いたリスト
    assert!(run("y=[1,2,…,5]", "", &[]).is_ok());
    // 終わらない並びは今の誤りのまま
    assert!(error_of("z=[10,…,1] x").contains("終わりません"));
}

/// 1.2・2.6: 明示の形の値（… で書いた行の答えはこれとそろう）
#[test]
fn explicit_forms_values() {
    assert_eq!(value("@sum(k,1,100) k").unwrap(), 5050.0);
    assert_eq!(value("@sum(k,1,10) k^(2)").unwrap(), 385.0);
    assert_eq!(value("@sum(k,1,10) (2k-1)").unwrap(), 100.0);
    assert_eq!(value("@sum(k,0,6) 2^k").unwrap(), 127.0);
    near("@prod(k,1,∞) ((4k^2)/(4k^2-1))", 1.570796326794897, 1e-10);
    near("@sum(k,0,∞) ((-1)^k/(2k+1))", 0.7853981633974483, 1e-12);
    near("@sum(k,0,∞) 2^(-k)", 2.0, 1e-15);
    // 厳密値
    assert_eq!(latex("@prod(k,1,∞) ((4k^2)/(4k^2-1))"), r"\frac{\pi}{2}");
    assert_eq!(latex("@sum(k,0,∞) ((-1)^k/(2k+1))"), r"\frac{\pi}{4}");
    assert_eq!(latex("@sum(k,0,∞) 2^(-k)"), "2");
    assert_eq!(latex("@sum(k,1,n) k^2"), r"\frac{n\left(n+1\right)\left(2n+1\right)}{6}");
    assert_eq!(latex("@sum(k,1,n) k"), r"\frac{n\left(n+1\right)}{2}");
    assert_eq!(latex("@sum(k,1,n) (2k-1)"), "n^{2}");
}

/// 1.2: 漸化式で書いた入れ子（初項はパラメータ a0）。… の入れ子はこれとそろう。あふれる場合（a0 = 5 など）は EL3 で直した（`el3_overflow_diverges_to_infinity`）
#[test]
fn explicit_recurrences_today() {
    let lim = |defs: &str, a0: f64| limit_panel("@lim(n,∞) a_(n)", defs, &[("a0", a0)])[7];
    assert!((lim("a_(n+1)=sqrt(2)^(a_(n))", 1.0) - 2.0).abs() < 1e-12);
    assert!((lim("a_(n+1)=sqrt(2)^(a_(n))", 3.0) - 2.0).abs() < 1e-12);
    assert!((lim("a_(n+1)=1+1/a_(n)", 1.0) - 1.618033988749895).abs() < 1e-14);
    assert!((lim("a_(n+1)=sqrt(2+a_(n))", 0.0) - 2.0).abs() < 1e-14);
    assert!((lim("a_(n+1)=cos(a_(n))", 1.0) - 0.7390851332151607).abs() < 1e-14);
}

/// 表の値そのものの確かめ（明示の有限の式と f64 の繰り返しで、表の数が合っていること。物差しの物差し）
#[test]
fn table_values_by_explicit_stages() {
    // √(2+√(2+…)) の段 1〜3
    near("sqrt(2)", 1.414213562373095, 1e-15);
    near("sqrt(2+sqrt(2))", 1.847759065022574, 1e-15);
    near("sqrt(2+sqrt(2+sqrt(2)))", 1.961570560806461, 1e-15);
    // ラマヌジャン: 段 7（C_1∘…∘C_7 に種 1）と書いたままの段 2
    near("sqrt(1+2sqrt(1+3sqrt(1+4sqrt(1+5sqrt(1+6sqrt(1+7sqrt(1+8*1)))))))", 2.962723004279580, 1e-14);
    near("sqrt(1+2sqrt(1+3*1))", 5f64.sqrt(), 1e-15);
    // 1/(1+2/(2+3/(3+…))) の段 10（C_k(h) = k/(k+h)、種 0）
    let mut t = 0.0;
    for k in (1..=10).rev() {
        t = k as f64 / (k as f64 + t);
    }
    assert!((t - 0.5819767020195996).abs() < 1e-15, "{t}");
    // √(1+√(2+√(3+…))) の極限
    let mut t = 0.0f64;
    for k in (1..=200).rev() {
        t = (k as f64 + t).sqrt();
    }
    assert!((t - 1.757932756618004).abs() < 1e-13, "{t}");
    // ブラウンカーの連分数 1 + 1²/(2 + 3²/(2 + 5²/(2 + …))) の段 m は 4/π より 0.4/m ほど大きい（収束が遅い）
    let stage = |m: u32| {
        let mut t = 0.0;
        for k in (1..=m).rev() {
            let o = (2 * k - 1) as f64;
            t = o * o / (2.0 + t);
        }
        1.0 + t
    };
    // （計画 2.4 では 1,000 段で 1.27364 と書いたが、種 0 で計算すると 1.27283。誤差の大きさ 4×10⁻⁴ は同じで向きが逆）
    let err = (stage(1000) - 4.0 / PI).abs();
    assert!(err > 1e-4 && err < 1e-3, "{}", stage(1000));
    // x の塔: 1 から x^T を繰り返した値（収束する x）と、-W(-ln x)/ln x
    for (x, want) in [(1.2, 1.257734541376526), (0.5, 0.6411857445049860), (0.1, 0.3990129782602521), (1.44, 2.393811748202946)] {
        let mut t = 1.0f64;
        for _ in 0..100_000 {
            t = f64::powf(x, t);
        }
        assert!((t - want).abs() < 1e-9, "x = {x}: 反復 {t}（表 {want}）");
        let w = value(&format!("-lambertW(-ln({x}))/ln({x})")).unwrap();
        assert!((w - want).abs() < 1e-9, "x = {x}: W の式 {w}（表 {want}）");
    }
    // x = 0.05 は周期 2、x = 1.5 は +∞
    let (mut t, mut seen) = (1.0f64, [0.0; 2]);
    for i in 0..10_001 {
        t = f64::powf(0.05, t);
        seen[i % 2] = t;
    }
    let (lo, hi) = (seen[0].min(seen[1]), seen[0].max(seen[1]));
    assert!((lo - 0.1373593957379562).abs() < 1e-9 && (hi - 0.6626608389005485).abs() < 1e-9, "{seen:?}");
    let mut t = 1.0f64;
    for _ in 0..100 {
        t = f64::powf(1.5, t);
    }
    assert!(t.is_infinite());
    // √(x + √(x + …)) は種 0: x = 0 で 0（閉じた形 (1 + √(1+4x))/2 は 1 になるが、種 0 からは 0）
    for (x, want) in [(2.0, 2.0), (0.0, 0.0)] {
        let mut t = 0.0f64;
        for _ in 0..200 {
            t = (x + t).sqrt();
        }
        assert!((t - want).abs() < 1e-12, "x = {x}: {t}");
    }
    // 連分数の記法の値
    let mut t = 2.0f64;
    for _ in 0..40 {
        t = 2.0 + 1.0 / t;
    }
    assert!((1.0 + 1.0 / t - SQRT2).abs() < 1e-14);
    near("3+1/(7+1/(15+1/(1+1/292)))", 103993.0 / 33102.0, 1e-14);
}

/// 1.4・2.8: 今の Π で通るもの（今のまま）
#[test]
fn products_that_work_today() {
    // 0 に発散する積は値 0（注つき。言い方は変えない）
    assert_eq!(value("@prod(k,2,∞) (1-1/k)").unwrap(), 0.0);
    // 値が出る積
    near("@prod(k,1,∞) (1+1/k^2)", 3.676077910374978, 1e-10);
    // 条件つき: 添字の範囲が下だけの集合の上の積・約数の上の和・\substack の読み先
    assert_eq!(value("@sumset(d; d∣12) d").unwrap(), 28.0);
    assert_eq!(value("@prodset(k; 1<=k<=10, mod(k,2)=1) k").unwrap(), 945.0);
    // 素数の積は下の端を書けば今も書ける
    near("@prodset(p; 2<=p<=100, isprime(p)=1) (1/(1-p^(-2)))", 1.641945196621116, 1e-12);
    // q-ポッホハマー記号の書き直し先（EL16。latex.ts の `(a;q)_n` → `@qpoch(a,q,n)` と同じ値。上の端が ∞ の積と同じ道）
    near("@prod(j,1,∞) (1-0.5^j)", 0.2887880950866024, 1e-12);
    near("@prod(j,0,4) (1-0.5*0.5^j)", 9765.0 / 32768.0, 1e-15);
    // 同じ値を対数の和で書いた Σ（#285 の比べ）
    near("@sum(k,1,∞) 1/k^(2)", PI * PI / 6.0, 1e-10);
}

// ---------------------------------------------------------------- EL1: 字句と構文

#[test]
fn el1_ellipsis_in_any_position() {
    // 並べた積の始まり・終わりの … が「ここで式が終わるはず」の誤りにならない（EL2 からは値が出る）
    if let Err(e) = value("((2)/(1))*((2)/(3))*((4)/(3))…") {
        assert!(!e.contains("余分な文字"), "{e}");
    }
    // 1+2+…+n は「ここに値が必要です」の誤りにならない（EL2 からは Σ に書き直す）
    if let Err(e) = value("1+2+…+n") {
        assert!(!e.contains("ここに値が必要です"), "{e}");
    }
}

#[test]
fn el1_argument_lists_are_refused() {
    assert!(error_of("f(x_1,…,x_(n))").contains("引数の並びの … は使えません"));
    assert!(error_of("z=(x_1,…,x_(n))").contains("引数の並びの … は使えません"));
}

/// D1: 点の書き方の揺れ（貼り付けた ⋯・⋱、点 3 つ）は計算エンジンでも同じ …
#[test]
fn el1_dot_spellings_are_the_same() {
    let same = |a: &str, b: &str| match (value(a), value(b)) {
        (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits(), "{a} と {b}"),
        (Err(x), Err(y)) => assert_eq!(x, y, "{a} と {b}"),
        (x, y) => panic!("{a}: {x:?} / {b}: {y:?}"),
    };
    for src in ["1+2+⋯+100", "1+2+⋱+100", "1+2+...+100"] {
        same(src, "1+2+…+100");
    }
    same("1+((1)/(1+((1)/(1+⋱))))", "1+((1)/(1+((1)/(1+…))))");
    // 点 3 つの前の小数点（0.333...）は小数の一部にしない（循環小数として読み分ける。値は EL7）
    same("0.333...", "0.333…");
}

/// 2.2: リストの要素の … は今のまま（展開の段の等差）で、ほかの所の … は種類ごとの文。
/// 誤りの文は EL2・EL3 で読めるようになったら変わる（ここは「ここに値が必要です」のような字句の誤りでないことだけ）
#[test]
fn el1_kinds_are_told_apart() {
    for src in [
        "1+2+…+n",
        "1+((1)/(2))+((1)/(4))+…",
        "((2)/(1))*((2)/(3))*((4)/(3))…",
        "cos ((x)/(2)) cos ((x)/(4)) cos ((x)/(8))…",
        "1+((1)/(1+((1)/(1+…))))",
        "sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))",
        "x^(x^(x^(…)))",
        "sqrt(1+2 sqrt(1+3 sqrt(1+…)))",
    ] {
        if let Err(e) = value(src) {
            assert!(!e.contains("ここに値が必要です") && !e.contains("余分な文字") && !e.contains("リスト [1, 2, …, 10] の中で"), "{src}: {e}");
        }
    }
    // 2 つの … が同じ並びにある
    assert!(error_of("1+…+n+…").contains("1 つにして"));
    // 行列の中の …（2.1 の「やらない」）
    assert!(error_of("z=⟦1,…;3,4⟧ x").contains("行列の中の … は使えません"));
}

/// 読み方の文の器（D7。`MeshResult::ellipsis_reading`）: … の無い行と、今の等差のリストは空（説明の行を作らない）
#[test]
fn el1_reading_is_empty_without_rules() {
    assert_eq!(run("z=x", "", &[]).unwrap().ellipsis_reading(), "");
    assert_eq!(run("z=[1,2,…,10] x", "", &[]).unwrap().ellipsis_reading(), "");
    // 前の行の読み方が次の行に残らない（取り出して空にしてある）
    assert!(graph_core::ellipsis::take_readings().is_empty());
}

// ---------------------------------------------------------------- EL2: 項の並び（A）とリスト

#[test]
fn el2_finite_terms() {
    assert_eq!(value("1+2+…+100").unwrap(), 5050.0);
    assert_eq!(value("1^(2)+2^(2)+…+10^(2)").unwrap(), 385.0);
    assert_eq!(value("1+2+4+…+64").unwrap(), 127.0);
    // D15: 2,000 項の上限なし
    assert_eq!(value("1+2+…+10000").unwrap(), 50005000.0);
    // 終わりの項が並びに入らない
    assert!(error_of("1+2+4+…+63").contains("最後の項"));
}

#[test]
fn el2_finite_terms_exact() {
    same_latex("1+2+…+n", "@sum(k,1,n) k");
    assert_eq!(latex("1+2+…+n"), r"\frac{n\left(n+1\right)}{2}");
    // 1+3+5+…+(2n−1) = n²
    same_latex("1+3+5+…+(2n-1)", "@sum(k,1,n) (2k-1)");
    assert_eq!(latex("1+3+5+…+(2n-1)"), "n^{2}");
}

#[test]
fn el2_infinite_terms() {
    near("1+((1)/(2))+((1)/(4))+…", 2.0, 1e-15);
    near("1-((1)/(3))+((1)/(5))-…", 0.7853981633974483, 1e-12);
    // 同じ値を明示の Σ で書いた行とビットまで同じ
    let a = value("1+((1)/(2))+((1)/(4))+…").unwrap();
    let b = value("@sum(k,0,∞) 2^(-k)").unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    // ウォリス（2 つ組にまとめて Π_{j≥1} 4j²/(4j²−1)）
    near("((2)/(1))*((2)/(3))*((4)/(3))*…", 1.570796326794897, 1e-10);
    near("((2)/(1))*((2)/(3))*((4)/(3))…", 1.570796326794897, 1e-10);
    // … の積（明示の Π と同じ値）
    near("(1-((1)/(2^(2))))(1-((1)/(3^(2))))(1-((1)/(4^(2))))…", 0.5, 1e-10);
}

#[test]
fn el2_infinite_terms_exact() {
    assert_eq!(latex("1+((1)/(2))+((1)/(4))+…"), "2");
    assert_eq!(latex("1-((1)/(3))+((1)/(5))-…"), r"\frac{\pi}{4}");
    assert_eq!(latex("((2)/(1))*((2)/(3))*((4)/(3))…"), r"\frac{\pi}{2}");
}

#[test]
fn el2_oscillating_series_panel() {
    // 1 − 1 + 1 − 1 + … は値が出ず、級数のパネルで「振動」（状態 3）
    let m = run("1-1+1-1+…", "", &[]).unwrap();
    let lim = m.limit_values();
    assert_eq!(lim.len(), 8, "パネルが出ない");
    assert_eq!(lim[4], 3.0, "{lim:?}");
}

#[test]
fn el2_lists() {
    // [1,4,9,…,100] は 10 個、[1,2,4,…,64] は 7 個
    assert_eq!(mesh("z=[1,4,9,…,100] x"), mesh("z=[1,4,9,16,25,36,49,64,81,100] x"));
    assert!(run("z=[1,4,9,…,100] x", "", &[]).unwrap().kind().ends_with("× 10"));
    assert_eq!(mesh("z=[1,2,4,…,64] x"), mesh("z=[1,2,4,8,16,32,64] x"));
    assert!(run("z=[1,2,4,…,64] x", "", &[]).unwrap().kind().ends_with("× 7"));
}

#[test]
fn el2_errors() {
    // D4: 終わりの無い和で 2 項
    assert!(error_of("1+((1)/(2))+…").contains("3 項以上"));
    // D6: 規則が 1 つに決まらない・読み取れない
    assert!(error_of("z=[2,3,5,7,11,…] x").contains("規則を読み取れません"));
    assert!(error_of("z=[1,2,4,8,16,31,…] x").contains("規則を読み取れません"));
    // D8: … の前の符号が次の項と合わない
    assert!(error_of("1-((1)/(3))+((1)/(5))+…").contains("符号"));
}

/// 2.3 の 5: 終わりの項が文字の式（x + x² + ⋯ + xⁿ、n はスライダー）。明示の Σ と同じ絵
#[test]
fn el2_symbolic_end() {
    let a = run("z=x+x^(2)+…+x^(n)", "", &[("n", 5.0)]).unwrap();
    let b = run("z=@sum(k,1,n) x^(k)", "", &[("n", 5.0)]).unwrap();
    assert_eq!((a.positions(), a.indices()), (b.positions(), b.indices()));
    assert_eq!(a.ellipsis_reading(), r"a_{k}=x^{k}\quad\left(k=1,2,\ldots,n\right)\quad\sum_{k=1}^{n}a_{k}");
}

/// 2.3 の 1: 添字の書き方（a_1 と a_(N)）をそろえる。数列 a を定義した和は明示の Σ と同じ値
#[test]
fn el2_indexed_terms() {
    let mut ps = Params::new();
    ps.insert("N".into(), num_complex::Complex64::new(12.0, 0.0));
    let _d = expand::install(expand::Defs::parse("a_(n)=((1)/(n^(2)))", &ps));
    let (a, _) = graph_core::equation::eval_constant_with("a_1+a_2+…+a_(N)", &ps).unwrap();
    let (b, _) = graph_core::equation::eval_constant_with("@sum(k,1,N) a_(k)", &ps).unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    // Σ_{k=1}^{12} 1/k²（Python の fractions で）
    assert!((a - 1.5649766384209025).abs() < 1e-15, "{a}");
}

/// D7: 読み方の文（説明の行）。今の等差のリストは文なし（el1_reading_is_empty_without_rules）
#[test]
fn el2_reading_lines() {
    let m = run("1+((1)/(2))+((1)/(4))+…", "", &[]).unwrap();
    assert_eq!(m.ellipsis_reading(), r"a_{k}=\frac{1}{2^{k}}\quad\left(k=0,1,2,\ldots\right)\quad\sum_{k=0}^{\infty}a_{k}");
    let m = run("z=[1,4,9,…,100] x", "", &[]).unwrap();
    assert_eq!(m.ellipsis_reading(), r"a_{k}=k^{2}\quad\left(k=1,2,\ldots,10\right)");
    let m = run("((2)/(1))*((2)/(3))*((4)/(3))…", "", &[]).unwrap();
    assert!(m.ellipsis_reading().contains("2 項ずつまとめた"), "{}", m.ellipsis_reading());
}

/// D10: 終わりの無いリストだけの行は点 (k, a_k)（表示範囲 −3 ≤ x ≤ 3 なので k = 1, 2, 3）。ほかの式の中では誤り
#[test]
fn el2_infinite_list_line() {
    let m = run("[1,4,9,…]", "", &[]).unwrap();
    assert!(m.kind().contains("… のリスト"), "{}", m.kind());
    assert_eq!(m.ellipsis_reading(), r"a_{k}=k^{2}\quad\left(k=1,2,3,\ldots\right)");
    // 数列の行 a_n = n² と同じ点の書き方（数列の行は n = 0 から。点ごとに 9 個の数）
    let m2 = run("a_(n)=n^(2)", "a_(n)=n^(2)", &[]).unwrap();
    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&m.positions()), bits(&m2.positions()[9..]), "数列の行と同じ点");
    assert!(error_of("z=[1,4,9,…] x").contains("終わりの無いリストは、ほかの式の中では使えません"));
}

/// D15: 定数の項の有限和・積は 2,000 項の上限なし（明示の Σ・Π も）。座標の入る項は今のまま
#[test]
fn el2_no_term_limit_for_numbers() {
    assert_eq!(value("@sum(k,1,100000) k").unwrap(), 5000050000.0);
    // Σ_{k=1}^{10⁵} 1/k²（mpmath: 1.6449240668982262698...）
    near("@sum(k,1,100000) 1/k^(2)", 1.6449240668982263, 1e-15);
    // Π_{k=2}^{5000} (1 − 1/k²) = 5001/10000
    near("@prod(k,2,5000) (1-1/k^(2))", 0.5001, 1e-13);
    // 座標の入る項も上限なし（点ごとに足す命令。BF17・決めたこと 2。bf17_many_terms_with_coordinates）
    assert!(graph_core::equation::compile_with("z = @sum(n,1,5000) n x", &Params::new(), &graph_core::equation::Space::standard()).is_ok());
    // リストの 256 個の上限なし（… と明示の組み合わせ）
    assert!(run("z=[1,…,300] x", "", &[]).unwrap().kind().ends_with("× 300"));
}

/// 時間（計画 EL2 の完了の条件）: 項 20 個の resolve が 1 ms 以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn el2_resolve_is_fast() {
    let terms: Vec<String> = (1..=20).map(|k| format!("((1)/({}))", k * k)).collect();
    let src = format!("{}+…", terms.join("+"));
    let mut best = f64::INFINITY;
    for _ in 0..20 {
        let t = std::time::Instant::now();
        graph_core::parser::parse(&src).unwrap();
        best = best.min(t.elapsed().as_secs_f64());
    }
    let _ = graph_core::ellipsis::take_readings();
    assert!(best < 1e-3, "{:.3} ms", best * 1e3);
}

// ---------------------------------------------------------------- EL3: 入れ子（B・C）の定数

#[test]
fn el3_self_similar_values() {
    near("1+((1)/(1+((1)/(1+…))))", 1.618033988749895, 1e-14);
    near("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))", 2.0, 1e-14);
    near("sqrt(2+ sqrt(2+…))", 2.0, 1e-14);
    near("cos ( cos ( cos (…)))", 0.7390851332151607, 1e-14);
    // 漸化式の行の `\lim` とビットまで同じ
    let rec = limit_panel("@lim(n,∞) a_(n)", "a_(n+1)=1+1/a_(n)", &[("a0", 1.0)])[7];
    assert_eq!(value("1+((1)/(1+((1)/(1+…))))").unwrap().to_bits(), rec.to_bits());
    let rec = limit_panel("@lim(n,∞) a_(n)", "a_(n+1)=sqrt(2)^(a_(n))", &[("a0", 1.0)])[7];
    assert_eq!(value("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))").unwrap().to_bits(), rec.to_bits());
}

#[test]
fn el3_progressive_values() {
    near("sqrt(1+2 sqrt(1+3 sqrt(1+…)))", 3.0, 1e-12);
    near("((1)/(1+((2)/(2+((3)/(3+…))))))", 0.5819767068693265, 1e-14);
    near("sqrt(1+ sqrt(2+ sqrt(3+…)))", 1.757932756618004, 1e-13);
    // ブラウンカーの連分数: 4/π と 10⁻⁶ 以内か、「判定できない」（誤った値で「収束」と言わない）
    match value("1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))") {
        Ok(v) => assert!((v - 4.0 / PI).abs() < 1e-6, "{v}"),
        Err(e) => assert!(e.contains("判定できない"), "{e}"),
    }
}

/// D11・2.5: あふれて ∞ になった数列は +∞ に発散（漸化式の行も直す）
#[test]
fn el3_overflow_diverges_to_infinity() {
    let lim = |defs: &str, a0: f64| limit_panel("@lim(n,∞) a_(n)", defs, &[("a0", a0)]);
    let p = lim("a_(n+1)=sqrt(2)^(a_(n))", 5.0);
    assert_eq!((p[4], p[7]), (2.0, f64::INFINITY), "{p:?}");
    let p = lim("a_(n+1)=1.5^(a_(n))", 1.0);
    assert_eq!((p[4], p[7]), (2.0, f64::INFINITY), "{p:?}");
    // … の入れ子も同じ答え
    let p = limit_panel("1.5^(1.5^(1.5^(…)))", "", &[]);
    assert_eq!((p[4], p[7]), (2.0, f64::INFINITY), "{p:?}");
    // 0.05^0.05^… は周期 2 の振動（0.66266 と 0.13736）
    let p = limit_panel("0.05^(0.05^(0.05^(…)))", "", &[]);
    assert_eq!(p[4], 3.0, "{p:?}");
}

#[test]
fn el3_errors() {
    // 周期が 1 回しか書かれていない
    assert!(error_of("sqrt(2+…)").contains("もう 1 段"));
    assert!(error_of("2^(…)").contains("もう 1 段"));
    // 座標を含む入れ子は点ごとの極限の曲線（EL4。パラメータなら値が出る）
    assert!(run("x^(x^(x^(…)))", "", &[]).unwrap().kind().contains("点ごとの極限"));
    assert!(run("cos cos …x", "", &[]).unwrap().kind().contains("点ごとの極限"));
    let p = limit_panel("a^(a^(a^(…)))", "", &[("a", 1.2)]);
    assert!((p[7] - 1.257734541376526).abs() < 1e-12, "{p:?}");
}

/// 2.6: 入れ子の根号・cos も、同じ式を漸化式の行（a₀ = 0）で書いた lim とビットまで同じ。パネルの点（m 段の打ち切り）も同じ
#[test]
fn el3_same_bits_as_recurrences() {
    for (src, defs) in [("sqrt(2+ sqrt(2+…))", "a_(n+1)=sqrt(2+a_(n))"), ("cos ( cos ( cos (…)))", "a_(n+1)=cos(a_(n))")] {
        let rec = limit_panel("@lim(n,∞) a_(n)", defs, &[("a0", 0.0)])[7];
        assert_eq!(value(src).unwrap().to_bits(), rec.to_bits(), "{src}");
        let points = |src: &str, defs: &str, params: &[(&str, f64)]| -> Vec<u64> {
            run(src, defs, params).unwrap().take_limit_samples().iter().map(|v| v.to_bits()).collect()
        };
        let nest = points(src, "", &[]);
        assert!(nest.len() > 256, "{src}");
        assert_eq!(nest, points("@lim(n,∞) a_(n)", defs, &[("a0", 0.0)]), "{src}");
    }
}

/// 前置き（周期の上の数だけの段）は入れ子の中、座標を使う外の式はふつうの式のまま
#[test]
fn el3_prefix_and_outside() {
    near("1+ sqrt(2+ sqrt(2+…))", 3.0, 1e-14);
    near("2 sqrt(2+ sqrt(2+…))+1", 5.0, 1e-14);
    near("sqrt(2+ sqrt(2+…))+ sqrt(3+ sqrt(3+…))", 2.0 + (1.0 + 13f64.sqrt()) / 2.0, 1e-14);
    // 行全体が 1 つの入れ子なら数列の極限のパネル
    let p = limit_panel("2 sqrt(2+ sqrt(2+…))+1", "", &[]);
    assert_eq!((p[4], p[7]), (1.0, 5.0), "{p:?}");
    // 外の x はふつうの式（z = x + 2）
    assert!(run("x+ sqrt(2+ sqrt(2+…))", "", &[]).unwrap().kind().starts_with("z = f("));
    // … の後ろに書いた式は種（cos cos ⋯ 1）
    near("cos cos …1", 0.7390851332151607, 1e-14);
}

/// D7・D11: 読み方の文（種つき）と、種で値が変わるときの知らせ
#[test]
fn el3_reading_lines() {
    let reading = |src: &str| run(src, "", &[]).unwrap().ellipsis_reading();
    assert_eq!(reading("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))"), r"T=\sqrt{2}^{T}\quad\text{（種 1）}");
    assert_eq!(reading("1+((1)/(1+((1)/(1+…))))"), r"T=1+\frac{1}{T}\quad\text{（種 1）}");
    assert_eq!(reading("sqrt(2+ sqrt(2+…))"), r"T=\sqrt{2+T}\quad\text{（種 0）}");
    assert_eq!(
        reading("sqrt(1+2 sqrt(1+3 sqrt(1+…)))"),
        r"T_{k}=\sqrt{1+\left(k+1\right)T_{k+1}}\quad\left(k=1,2,3,\ldots\right)\quad\text{（種 1）}"
    );
    // ブラウンカーの連分数は前置き 1 + H と周期 [(2k − 1)²/H, 2 + H]
    assert_eq!(
        reading("1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))"),
        r"1+T_{1},\quad T_{k}=\frac{\left(2k-1\right)^{2}}{2+T_{k+1}}\quad\left(k=1,2,3,\ldots\right)\quad\text{（種 0）}"
    );
    // 関数の引数の … は種 0 で、種 1, −1, 2 でも確かめる。cos は値が変わらないので知らせない
    assert_eq!(reading("cos ( cos ( cos (…)))"), r"T=\cos\left(T\right)\quad\text{（種 0）}");
    assert!(reading("sqrt(sqrt(sqrt(…)))").contains(r"\text{種によって値が変わります（種 0 なら 0、種 1 なら 1）}"));
}

/// 2.5: 周期 p ≤ 4 の振動は値も出す（漸化式の行・ふつうの数列も同じ）
#[test]
fn el3_oscillation_cycle() {
    let cycle = run("0.05^(0.05^(0.05^(…)))", "", &[]).unwrap().limit_cycle();
    assert_eq!(cycle.len(), 2, "{cycle:?}");
    assert!((cycle[0] - 0.6626608389005485).abs() < 1e-12 && (cycle[1] - 0.1373593957379562).abs() < 1e-12, "{cycle:?}");
    let e = value("0.05^(0.05^(0.05^(…)))").unwrap_err();
    assert!(e.contains("振動") && e.contains("周期 2: 0.66266 と 0.13736 を交互に"), "{e}");
    let rec = run("@lim(n,∞) a_(n)", "a_(n+1)=0.05^(a_(n))", &[("a0", 1.0)]).unwrap().limit_cycle();
    assert_eq!(rec, cycle);
    assert_eq!(run("@lim(n,∞) (-1)^(n)", "", &[]).unwrap().limit_cycle(), vec![1.0, -1.0]);
    let c = run("@lim(n,∞) mod(n,3)", "", &[]).unwrap().limit_cycle();
    assert_eq!(c, vec![0.0, 1.0, 2.0]);
    // 収束する列・周期の無い振動は空
    assert!(run("@lim(n,∞) sin(n)", "", &[]).unwrap().limit_cycle().is_empty());
    assert!(run("sqrt(2+ sqrt(2+…))", "", &[]).unwrap().limit_cycle().is_empty());
}

/// 時間（計画 EL3 の完了の条件）: 定数の入れ子の行 1 つ（判定と図の点まで）が 50 ms 以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn el3_constant_line_is_fast() {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    for src in [
        "1+((1)/(1+((1)/(1+…))))",
        "sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))",
        "cos ( cos ( cos (…)))",
        "sqrt(1+2 sqrt(1+3 sqrt(1+…)))",
        "((1)/(1+((2)/(2+((3)/(3+…))))))",
        "1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))",
        "1.5^(1.5^(1.5^(…)))",
        "0.05^(0.05^(0.05^(…)))",
        "sqrt(sqrt(sqrt(…)))",
    ] {
        let mut best = f64::INFINITY;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            graph_core::equation::compile_with(src, &Params::new(), &graph_core::equation::Space::standard()).unwrap();
            best = best.min(t.elapsed().as_secs_f64());
        }
        assert!(best < 0.05, "{src}: {:.1} ms", best * 1e3);
    }
    let _ = graph_core::ellipsis::take_readings();
}

// ---------------------------------------------------------------- EL4: x の関数として

/// 2D 表示（横・縦とも範囲 [lo, hi]）で描く。`flags` は `lib.rs` の FLAG_*（1 は再生・ドラッグ中）
fn run_2d(src: &str, (lo, hi): (f64, f64), flags: u32) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    plot(
        src, &[lo, hi, lo, hi, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 2D の陽関数の行の命令列（描くときと同じ）
fn curve_program(src: &str) -> graph_core::eval::Program {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    graph_core::equation::set_flat_view(true);
    let p = graph_core::equation::compile_with(src, &Params::new(), &graph_core::equation::Space::standard());
    graph_core::equation::set_flat_view(false);
    match p {
        Ok(graph_core::equation::Plot::Explicit { prog, .. }) => prog,
        Ok(other) => panic!("{src}: {}", other.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 点 xs での曲線の値（実数でなければ NaN）
fn curve_values(prog: &graph_core::eval::Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![num_complex::Complex64::default(); xs.len()];
    prog.eval_batch(&[xs, &vec![0.0; xs.len()]], &mut out);
    out.into_iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect()
}

/// 横 [lo, hi] を 400 等分した格子（2D の曲線の最初の 401 点と同じ並び）
fn grid(lo: f64, hi: f64) -> Vec<f64> {
    (0..=400).map(|k| lo + (hi - lo) * f64::from(k) / 400.0).collect()
}

#[test]
fn el4_tower_in_x() {
    let defs = "T(x)=x^(x^(x^(…)))";
    for (x, want) in [(1.2, 1.257734541376526), (0.5, 0.6411857445049860), (0.1, 0.3990129782602521), (1.44, 2.393811748202946)] {
        near_with(defs, &format!("T({x})"), want, 1e-9);
    }
    // 収束しない所は値を出さない（x = 0.05 は周期 2 の点線の枝。el4_branches_and_ranges）
    assert!(value_with(defs, "T(1.5)").is_err());
    assert!(value_with(defs, "T(0.05)").is_err());
    // [0.07, 1.44] の格子で、閉じた形 −W(−ln x)/ln x と 10⁻⁸ 以内
    let xs = grid(0.07, 1.44);
    let tower = curve_values(&curve_program("y=x^(x^(x^(…)))"), &xs);
    let closed = curve_values(&curve_program("y=-((lambertW(-ln(x)))/(ln(x)))"), &xs);
    for ((x, a), b) in xs.iter().zip(tower).zip(closed) {
        assert!((a - b).abs() <= 1e-8, "x = {x}: {a}（閉じた形 {b}）");
    }
}

/// D12: 周期 2 の点は値の小さい順の 2 本の点線の枝、+∞ に発散する点は描かない。説明に収束する範囲（境目は 4 桁）
#[test]
fn el4_branches_and_ranges() {
    // 境目を 4 桁まで詰める所を、機械の混み具合によらず見る（時間切れの言い方は el4_a_stopped_search_shows_only_decided_digits）
    graph_core::mesh::set_fixed_timing(true);
    let prog = curve_program("y=x^(x^(x^(…)))");
    // 横 [0, 2] の格子（0.005 刻み。0.05 と 1.5 を含む）
    let ts = grid(0.0, 2.0);
    let s = graph_core::pointwise::nest_summary(&prog, &ts, "x", true);
    let at = |x: f64| -> Vec<f64> {
        let mut v: Vec<f64> = s.branches.iter().flatten().filter(|p| p[0] == x).map(|p| p[1]).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let b = at(0.05);
    assert_eq!(b.len(), 2, "{b:?}");
    assert!((b[0] - 0.1373593957379562).abs() < 1e-9 && (b[1] - 0.6626608389005485).abs() < 1e-9, "{b:?}");
    // 収束する点・+∞ の点に枝は無く、+∞ の点は曲線も描かない
    assert!(at(0.5).is_empty() && at(1.5).is_empty());
    assert!(curve_values(&prog, &[1.5])[0].is_nan());
    // 説明: 「0 < x < 0.06599 は 2 つの値を交互（点線）· 0.06599 ≤ x ≤ 1.4447 で収束 · x > 1.4447 は +∞ に発散」
    let n = &s.note;
    let number = |text: &str| text.replace('−', "-").parse::<f64>().unwrap_or_else(|_| panic!("{text}: {n}"));
    let between = |a: &str, b: &str| -> String {
        let i = n.find(a).unwrap_or_else(|| panic!("{a}: {n}")) + a.len();
        let j = n[i..].find(b).unwrap_or_else(|| panic!("{b}: {n}")) + i;
        n[i..j].to_string()
    };
    let low = number(&between("· ", " ≤ x ≤"));
    let high = number(&between("≤ x ≤ ", " で収束"));
    assert!((low - 0.06598803584531254).abs() <= 1e-5, "{n}");
    assert!((high - 1.444667861009766).abs() <= 1e-4, "{n}");
    assert!(n.contains("は 2 つの値を交互（点線）") && n.contains(&format!("x > {} は +∞ に発散", between("≤ x ≤ ", " で収束"))), "{n}");
    // 画面と同じ入口: 説明に範囲、枝は式の色の点線（逆関数の枝と同じ欄。[最初の点, 点の数, 明暗 0, 破線 1]）
    let mut m = run_2d("y=x^(x^(x^(…)))", (-3.0, 3.0), 0);
    assert!(m.kind().contains("で収束") && m.kind().contains("値が実数にならない点"), "{}", m.kind());
    assert!(m.nest_stage_available());
    let parts = m.branch_parts();
    assert!(!parts.is_empty() && parts.chunks(4).all(|p| p[2] == 0 && p[3] == 1), "{parts:?}");
    assert!(!m.take_branch_lines().is_empty());
    // 既定の表示 [-10, 10]: 負の整数の点（x = −1 は −1 に収束）で変わり目が増えても、正の側の範囲の文を出す
    let wide = run_2d("y=x^(x^(x^(…)))", (-10.0, 10.0), 0);
    // 0.05 刻みの格子で周期 2 の点は x = 0.05 の 1 点だけだが、範囲の境目なので外さない
    assert!(
        ["< x < 0.06599 は 2 つの値を交互", "0.06599 ≤ x ≤ 1.4447 で収束", "x > 1.4447 は +∞ に発散"].iter().all(|t| wide.kind().contains(t)),
        "{}",
        wide.kind()
    );
    // 座標を使わない入れ子の行は段 m を出さない
    assert!(!run_2d("y=sqrt(2+ sqrt(2+…))", (-3.0, 3.0), 0).nest_stage_available());
}

/// 境目を詰める途中で時間切れになったら、決まった桁までを書き、次の 1 枚で続きから詰める
#[test]
fn el4_a_stopped_search_shows_only_decided_digits() {
    let ts = grid(0.0, 2.0);
    let ends = [0.06598803584531254, 1.444667861009766];
    let mut coarse = 0;
    for step in [400.0, 700.0] {
        // 覚えた境目は、スレッドごと
        let ts = ts.clone();
        let notes = std::thread::spawn(move || {
            graph_core::mesh::set_fixed_timing(false);
            let prog = curve_program("y=x^(x^(x^(…)))");
            (0..12).map(|_| graph_core::timing::with_test_clock(step, || graph_core::pointwise::nest_summary(&prog, &ts, "x", true).note)).collect::<Vec<_>>()
        });
        let notes = notes.join().unwrap();
        for n in &notes {
            let range = n.split(" · ").find(|p| p.contains("収束")).unwrap_or_else(|| panic!("{n}"));
            for (text, end) in range.split(" ≤ x ≤ ").map(|t| t.split(' ').next().unwrap()).zip(ends) {
                let digits = text.split_once('.').map_or(0, |d| d.1.len());
                let v: f64 = text.parse().unwrap_or_else(|_| panic!("{text}: {n}"));
                // 0 で終わる桁は書かないので、書いた桁より粗いことはない
                assert!((v - end).abs() <= 10f64.powi(-(digits as i32)), "{text}（{end}）: {n}");
            }
            coarse += usize::from(!n.contains("0.06599 ≤ x ≤ 1.4447 で収束"));
        }
        assert!(notes.last().unwrap().contains("0.06599 ≤ x ≤ 1.4447 で収束"), "{notes:?}");
    }
    assert!(coarse > 0);
}

#[test]
fn el4_nested_root_in_x() {
    let defs = "S(x)=sqrt(x+ sqrt(x+…))";
    near_with(defs, "S(2)", 2.0, 1e-9);
    // 種 0 なので x = 0 は 0（閉じた形の 1 ではない）
    near_with(defs, "S(0)", 0.0, 1e-9);
    // 曲線でも同じ（2D の行）。x < 0 の一部は実数にならない
    let v = curve_values(&curve_program("y=sqrt(x+ sqrt(x+…))"), &[0.0, 2.0, 6.0]);
    assert_eq!(v[..2], [0.0, 2.0]);
    assert!((v[2] - 3.0).abs() < 1e-12, "{v:?}");
}

/// D13: ⚙ の段 m を選ぶと、極限でなく m 段で打ち切った値の曲線（種 1 から x, x^x, x^{x^x}, …）
#[test]
fn el4_stage_m() {
    let xs = grid(0.05, 2.0);
    let staged = {
        let _stage = graph_core::nest::set_stage(Some(3.0));
        curve_values(&curve_program("y=x^(x^(x^(…)))"), &xs)
    };
    for (x, v) in xs.iter().zip(&staged) {
        let want = x.powf(x.powf(*x));
        assert!((v - want).abs() <= 1e-12 * want, "x = {x}: {v}（x^x^x = {want}）");
    }
    // 段を外すと極限に戻る（x = 1.5 は描かない）
    assert!(curve_values(&curve_program("y=x^(x^(x^(…)))"), &[1.5])[0].is_nan());
    // 画面の入口: 次の plot の 1 回だけ効き、説明は「m 段で打ち切った値」
    graph_core::ellipsis_style(3.0);
    let m = run_2d("y=x^(x^(x^(…)))", (-3.0, 3.0), 0);
    assert!(m.kind().contains("3 段で打ち切った値"), "{}", m.kind());
    assert!(m.branch_parts().is_empty());
    assert!(run_2d("y=x^(x^(x^(…)))", (-3.0, 3.0), 0).kind().contains("で収束"));
}

/// 時間（計画 EL4 の完了の条件）: 2D の 401 点の塔（境目の近くの遅い収束を含む）が 300 ms 以内（WASM の目安。ネイティブで確かめる）。
/// 再生・ドラッグ中の 401 点だけの曲線で測る（止まった後の細分と境目を詰めるのは、今の点ごとの極限と同じく後から）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn el4_tower_curve_is_fast() {
    for src in ["y=x^(x^(x^(…)))", "y=sqrt(x+ sqrt(x+…))", "y=cos cos …x", "y=sqrt(1+x sqrt(1+(x+1) sqrt(1+(x+2) sqrt(1+…))))"] {
        let mut best = f64::INFINITY;
        for k in 0..3 {
            let t = std::time::Instant::now();
            run_2d(src, (-3.0 + 0.01 * f64::from(k), 3.0), 1);
            best = best.min(t.elapsed().as_secs_f64());
        }
        assert!(best < 0.3, "{src}: {:.1} ms", best * 1e3);
    }
}

/// 時間（BF10。計画 `docs/plan-bugfix.md` の決めたこと 3・4）: 止まった後の最初の 1 枚（細分と、境目を詰めた範囲の文）が 1 秒以内。
/// 詰めた境目は式ごとに覚えるので、測るたびに新しいスレッドで（覚えたものの無い状態から）。画面と同じく時間で区切る（`set_fixed_timing` を立てない）。
/// 3 回の中の最短
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn bf10_fine_frame_is_fast() {
    for src in ["y=x^(x^(x^(…)))", "y=sin sin …x", "y=@lim(n,∞) x^(n)", "y=@lim(n,∞) ((1+x/n)^(n))", "y=@lim(h,0) ((sin(x+h)-sin(x))/(h))"] {
        let best = (0..3)
            .map(|_| {
                std::thread::spawn(move || {
                    graph_core::mesh::set_fixed_timing(false);
                    definitions("");
                    let draw = |flags: u32| {
                        plot(
                            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
                            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, flags,
                        )
                        .unwrap_or_else(|_| panic!("{src} が描けない"))
                    };
                    draw(1);
                    let t = std::time::Instant::now();
                    draw(0);
                    t.elapsed().as_secs_f64()
                })
                .join()
                .unwrap()
            })
            .fold(f64::INFINITY, f64::min);
        assert!(best < 1.0, "{src}: {:.0} ms", best * 1e3);
    }
}

// ---------------------------------------------------------------- EL5: 入れ子の厳密値

#[test]
fn el5_exact_fixed_points() {
    same_latex("1+((1)/(1+((1)/(1+…))))", "(1+sqrt(5))/2");
    assert_eq!(latex("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))"), "2");
    assert_eq!(latex("sqrt(2+ sqrt(2+…))"), "2");
    // cos(cos(…)) は閉じた形が無い（数値だけ）
    assert!(matches!(exact("cos ( cos ( cos (…)))").0, Outcome::NotFound(_)));
}

#[test]
fn el5_guessed_values() {
    assert_eq!(guess("sqrt(1+2 sqrt(1+3 sqrt(1+…)))"), "3");
    assert_eq!(guess("((1)/(1+((2)/(2+((3)/(3+…))))))"), r"\frac{1}{e-1}");
    assert_eq!(guess("1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))"), r"\frac{4}{\pi}");
}

/// 厳密値の道の注（ほかの不動点）
fn notes_of(src: &str) -> Vec<String> {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    r.notes
}

#[test]
fn el5_other_fixed_points_and_prefix() {
    // ほかの不動点は注に（方程式で解けたもの・推定の後に符号の変わる所で探したもの）
    assert_eq!(notes_of("1+((1)/(1+((1)/(1+…))))"), vec![r"もう 1 つの不動点 $\frac{1-\sqrt{5}}{2}$ には、種 $1$ から着かない".to_string()]);
    assert_eq!(notes_of("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))"), vec!["もう 1 つの不動点 $4$ には、種 $1$ から着かない".to_string()]);
    // 余分な根（√(2 + T) = T の −1）は注に出さない
    assert!(notes_of("sqrt(2+ sqrt(2+…))").is_empty());
    // 周期の上の段（前置き）: 値は P(根)。注は T の値と式の値
    assert_eq!(latex("1+sqrt(2+sqrt(2+…))"), "3");
    same_latex("1+((1)/(2+((1)/(2+…))))", "sqrt(2)");
    assert_eq!(notes_of("1+((1)/(2+((1)/(2+…))))"), vec![r"もう 1 つの不動点 $T = -1-\sqrt{2}$（式の値は $-\sqrt{2}$）には、種 $0$ から着かない".to_string()]);
    // 外の式とも組める
    assert_eq!(latex("2 sqrt(2+ sqrt(2+…))"), "4");
    // 項の並びは明示の Σ と同じ答え
    same_latex("1+((1)/(4))+((1)/(9))+…", "@sum(k,1,∞) 1/k^2");
    // 振動・発散する入れ子は値を出さない
    for src in ["0.05^(0.05^(0.05^(…)))", "1.5^(1.5^(1.5^(…)))"] {
        assert!(matches!(exact(src).0, Outcome::NotFound(_)), "{src}");
    }
}

// ---------------------------------------------------------------- EL6: 連分数の記法

/// 周期の上線は `latex.ts` が `conj(…)` にした文字で書く（`[2;\overline{1,4}]` → `[2; conj(1,4) ]`。`latexEllipsis.test.ts`）
#[test]
fn el6_continued_fraction_notation() {
    near("[1;2,2,2,…]", SQRT2, 1e-14);
    near("[2;1,2,1,1,4,1,1,6,…]", 2.718281828459045, 1e-13);
    near("[3;7,15,1,292]", 103993.0 / 33102.0, 1e-14);
    // 周期の上線（連分数の括弧の中は共役でなく周期）
    near("[2; conj(1,4) ]", 2.0 * SQRT2, 1e-14);
    near("[1; conj(2) ]", SQRT2, 1e-14);
    // 同じ値の別の書き方とビットまで同じ
    let phi = value("1+((1)/(1+((1)/(1+…))))").unwrap();
    assert_eq!(value("[1;1,1,…]").unwrap().to_bits(), phi.to_bits());
    assert_eq!(value("[1; conj(1) ]").unwrap().to_bits(), phi.to_bits());
    assert!(error_of("[1;]").contains("連分数の項を書いてください"));
}

/// 族で読む項（2.3）・前置きの周期・重ね書きの …。値は mpmath（30 桁）で確かめた
#[test]
fn el6_more_forms() {
    // a_k = k は I₁(2)/I₀(2)、a_k = 2^k
    near("[0;1,2,3,4,…]", 0.697774657964008, 1e-14);
    near("[1;2,4,8,…]", 1.4459346405122027, 1e-14);
    // 上線の前の項（[1; 2, \overline{3}]）と、上線の後ろの重ね書きの …
    near("[1;2, conj(3) ]", 1.0 + 1.0 / (2.0 + (13f64.sqrt() - 3.0) / 2.0), 1e-14);
    assert_eq!(value("[2; conj(1,4) ,…]").unwrap().to_bits(), value("[2; conj(1,4) ]").unwrap().to_bits());
    // 同じ値を \cfrac で書いた行（EL3）と、パネルの点（m 段の打ち切り）もビットまで同じ
    let points = |src: &str| -> Vec<u64> { run(src, "", &[]).unwrap().take_limit_samples().iter().map(|v| v.to_bits()).collect() };
    let cfrac = points("1+((1)/(1+((1)/(1+…))))");
    assert!(cfrac.len() > 256);
    assert_eq!(points("[1;1,1,…]"), cfrac);
    assert_eq!(points("[1; conj(1) ]"), cfrac);
}

/// D7: 読み方の文。… は項の規則、上線は入れ子の読み方（同じ値を \cfrac で書いた行と同じ形）
#[test]
fn el6_reading_lines() {
    let reading = |src: &str| run(src, "", &[]).unwrap().ellipsis_reading();
    assert_eq!(reading("[1;2,2,2,…]"), r"a_{0}=1,\quad a_{k}=2\quad\left(k=1,2,3,\ldots\right)");
    assert_eq!(reading("[1;2,4,8,…]"), r"a_{0}=1,\quad a_{k}=2^{k}\quad\left(k=1,2,3,\ldots\right)");
    assert_eq!(
        reading("[2;1,2,1,1,4,1,1,6,…]"),
        r"a_{0}=2,\quad a_{3j+1}=1,\quad a_{3j+2}=2j+2,\quad a_{3j+3}=1\quad\left(j=0,1,2,\ldots\right)"
    );
    assert_eq!(reading("[2; conj(1,4) ]"), r"2+T,\quad T=\frac{1}{1+\frac{1}{4+T}}\quad\text{（種 0）}");
    assert_eq!(reading("[2; conj(1,4) ]"), reading("2+((1)/(1+((1)/(4+((1)/(1+((1)/(4+…))))))))"));
    // 有限の連分数は読み方の行なし
    assert_eq!(reading("[3;7,15,1,292]"), "");
}

#[test]
fn el6_errors() {
    // 項が足りない（D4）・規則が読めない・置き場所
    assert!(error_of("[1;2,…]").contains("3 つ以上"));
    assert!(error_of("[1;1,2,…]").contains("3 つ以上"));
    assert!(error_of("[1;1,2,4,7,12,…]").contains("規則を読み取れません"));
    assert!(error_of("[1;2,…,3]").contains("いちばん後ろ"));
    assert!(error_of("[1;2, conj(3) ,4]").contains("いちばん後ろ"));
    assert!(error_of("[1;2,2…]").contains("「, …」の形"));
    // 連分数の … は読み分けの位置から除く（後ろの … の誤りの位置がずれない）
    let e = graph_core::parser::parse("[1;2,2,…]+ sqrt(2+…)").unwrap_err();
    assert!(e.message.contains("もう 1 段") && e.pos == 18, "{e:?}");
}

#[test]
fn el6_continued_fraction_exact() {
    assert_eq!(latex("[3;7,15,1,292]"), r"\frac{103993}{33102}");
    assert_eq!(latex("[1;2]"), r"\frac{3}{2}");
}

/// 周期・… の連分数の厳密値（2 次の無理数）は入れ子の厳密値（EL5）の道に乗る
#[test]
fn el6_quadratic_irrationals_exact() {
    same_latex("[1;2,2,2,…]", "sqrt(2)");
    same_latex("[1; conj(2) ]", "sqrt(2)");
    same_latex("[2; conj(1,4) ]", "2 sqrt(2)");
    same_latex("[1;1,1,…]", "(1+sqrt(5))/2");
}

// ---------------------------------------------------------------- EL7: 循環小数

#[test]
fn el7_repeating_decimals() {
    near("0.333…", 1.0 / 3.0, 1e-15);
    near("0.1666…", 1.0 / 6.0, 1e-15);
    near("0.999…", 1.0, 0.0);
    near("0. conj(142857)", 1.0 / 7.0, 1e-15);
    near("0.142857142857…", 1.0 / 7.0, 1e-15);
    near("1.2333…", 37.0 / 30.0, 1e-15);
}

#[test]
fn el7_repeating_decimals_exact() {
    assert_eq!(latex("0.333…"), r"\frac{1}{3}");
    assert_eq!(latex("0.1666…"), r"\frac{1}{6}");
    assert_eq!(latex("0.999…"), "1");
    assert_eq!(latex("0. conj(142857)"), r"\frac{1}{7}");
    assert_eq!(latex("0.142857142857…"), r"\frac{1}{7}");
    assert_eq!(latex("1.2333…"), r"\frac{37}{30}");
    // 上線の前の桁（LaTeX の 0.1\overline{6}）・上線の後ろの重ね書きの …
    assert_eq!(latex("0.1 conj(6)"), r"\frac{1}{6}");
    assert_eq!(latex("0. conj(3) …"), r"\frac{1}{3}");
    // 値は分数の値（f64 の割り算 1 回）
    assert_eq!(value("0.142857142857…").unwrap().to_bits(), (1.0f64 / 7.0).to_bits());
    assert_eq!(value("2·0.333…+1").unwrap().to_bits(), (2.0 * (1.0f64 / 3.0) + 1.0).to_bits());
    assert_eq!(value("-0.1666…").unwrap().to_bits(), (-1.0f64 / 6.0).to_bits());
}

#[test]
fn el7_reading_and_other_overlines() {
    let _ = graph_core::ellipsis::take_readings();
    value("1.2333…").unwrap();
    let got = graph_core::ellipsis::take_readings();
    assert_eq!(graph_core::ellipsis::reading_line(&got), r"1.2\overline{3} = \frac{37}{30}");
    // 小数のすぐ後ろでない上線・中身が数字だけでない上線は今のまま共役
    assert_eq!(value("2 conj(3)").unwrap(), 6.0);
    assert_eq!(value("0.5 conj(2·2)").unwrap(), 2.0);
}

#[test]
fn el7_errors() {
    // D17: くり返しの読めない小数は誤り（近似値にしない）
    assert!(error_of("3.14159…").contains("くり返す桁が読めません"));
    assert!(error_of("0.3…").contains("くり返す桁"));
    assert!(error_of("0.33…").contains("くり返す桁"));
}

// ---------------------------------------------------------------- EL8: 座標の入る ∞ の和の収束しない所（D18）

/// 表示範囲 [−3, 3] で展開した式を x の点で計算する
fn values_in_x(src: &str, xs: &[f64]) -> Vec<f64> {
    graph_core::mesh::set_fixed_timing(true);
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    expand::set_view_x(-3.0, 3.0);
    expand::set_view_box([-3.0, 3.0, -3.0, 3.0, -3.0, 3.0]);
    let e = graph_core::parser::parse(src).unwrap();
    let s = expand::expand(&e, &params).unwrap();
    let prog = graph_core::eval::Program::compile_with(&s, &["x"], &params).unwrap();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[xs], &mut out);
    expand::set_view_box([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0]);
    out.iter().map(|v| v.re).collect()
}

/// D18: Σ の ∞（… で書いたものも）で、打ち切った所の項がまだ小さくない点を描かない。1 + x + x² + ⋯ は |x| ≥ 1 を描かない。
/// 等比で減る点で、打ち切った後の残りの見積もり（|項| の和）が和の 10⁻⁶ 倍を超える所（|x| が 1 のすぐ内側）も描かない（#293）
#[test]
fn el8_divergent_points_of_power_series() {
    let sigma = "y=@sum(k,0,∞) x^(k)";
    let dots = "y=1+x+x^(2)+…";
    // … で書いた行は Σ と同じ頂点
    let (a, b) = (mesh(sigma), mesh(dots));
    assert!(!a.0.is_empty());
    assert_eq!(a, b);
    // 頂点は収束する範囲 −1 < x < 1 の中だけで、x = −1 のすぐ右でも 1/(1 − x)（400 項の部分和ではなく閉じた形。文書 33 の TI8）
    for p in a.0.chunks(3) {
        // 端の x = −1 は f32 の丸め。表示範囲（y ≤ 3）の外の頂点は高さを止めてある
        assert!(p[0].abs() <= 1.0 && (p[1] > 3.0 || (p[1] * (1.0 - p[0]) - 1.0).abs() < 1e-3), "{p:?}");
    }
    // |x| ≤ 0.9 で 1/(1 − x) と 10⁻⁹ 以内、|x| ≥ 1.02 は NaN（描かない）
    let xs: Vec<f64> = (0..=600).map(|i| -3.0 + 0.01 * i as f64).collect();
    for src in [sigma, dots] {
        let vs = values_in_x(&src[2..], &xs);
        for (x, v) in xs.iter().zip(&vs) {
            if x.abs() <= 0.9 + 1e-12 {
                assert!((v - 1.0 / (1.0 - x)).abs() <= 1e-9, "{src}: x = {x} で {v}");
            } else if x.abs() >= 1.02 - 1e-12 {
                assert!(v.is_nan(), "{src}: x = {x} で {v}（描かないはず）");
            }
        }
    }
    assert_eq!(
        values_in_x(&sigma[2..], &xs).iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        values_in_x(&dots[2..], &xs).iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
    // 説明に収束する範囲
    let kind = run(sigma, "", &[]).unwrap().kind().to_string();
    assert!(kind.contains("収束する範囲は −1 < x < 1。"), "{kind}");
}

/// D18 の「収束する例の絵は変わらない」: 項が小さくなって打ち切った和（ワイエルシュトラウス関数）は印を付けない。
/// 収束の遅い級数（Σ sin(kx)/k）も今のまま描く
#[test]
fn el8_convergent_series_stay() {
    let w = run("y=@sum(n,0,∞) (a^(n) cos(b^(n) π x))", "", &[("a", 0.5), ("b", 13.0)]).unwrap();
    assert!(!w.kind().contains("描きません"), "{}", w.kind());
    let xs: Vec<f64> = (0..=600).map(|i| -3.0 + 0.01 * i as f64).collect();
    let saw = values_in_x("@sum(n,1,∞) (sin(n x)/n)", &xs);
    for (x, v) in xs.iter().zip(&saw) {
        // 跳びの近くのギブズの振動（x = 0.01 で 1.75）も描く
        if x.abs() >= 0.005 {
            assert!(v.is_finite(), "x = {x} で {v}");
        }
        if x.abs() >= 0.1 {
            // (π − x)/2（0 < x < 2π）の 400 項の部分和
            let want = (PI - x.abs()) / 2.0 * x.signum();
            assert!((v - want).abs() < 0.05, "x = {x} で {v}");
        }
    }
    assert!(!run("y=@sum(n,1,∞) (sin(n x)/n)", "", &[]).unwrap().kind().contains("描きません"));
    // 表示範囲の調べた点に描かない点が無ければ印を付けない（跳びの所の x = 0.001 も今のまま描く）
    assert!(values_in_x("@sum(n,1,∞) (sin(n x)/n)", &[0.001])[0].is_finite());
    // Σ xᵏ/k² は |x| ≤ 1 で収束（x = ±1 も描く）、|x| > 1.01 は描かない
    let vs = values_in_x("@sum(k,1,∞) x^(k)/k^(2)", &[-1.0, 1.0, -1.02, 1.02]);
    assert!((vs[0] + PI * PI / 12.0).abs() < 1e-5 && (vs[1] - PI * PI / 6.0).abs() < 3e-3, "{vs:?}");
    assert!(vs[2].is_nan() && vs[3].is_nan(), "{vs:?}");
}

// ---------------------------------------------------------------- EL10: 今の ∞ の積を直す・部分積の累積

#[test]
fn el10_alternating_products() {
    near("@prod(k,1,∞) (1+(((-1)^(k+1))/(k)))", 1.0, 1e-10);
    near("@prod(k,1,∞) (1+(((-1)^(k+1))/(2k-1)))", SQRT2, 1e-10);
}

#[test]
fn el10_terms_not_tending_to_one() {
    // 項が e に近づくので発散（f64 で 1 に丸まる k ≥ 53 の項を 1 としない）
    let e = value("@prod(k,1,∞) (1+2^(-k))^(2^(k))").unwrap_err();
    assert!(e.contains("1 に近づかない"), "{e}");
}

#[test]
fn el10_exponential_terms() {
    near("@prod(k,1,∞) e^(1/k^(2))", 5.180668317897116, 1e-10);
    near("@prod(k,1,∞) k^(1/k^(2))", 2.553712682748209, 1e-10);
}

#[test]
fn el10_partial_product_limits() {
    near("@lim(n,∞) @prod(k,1,n) (1+((1)/(k^(2))))", 3.676077910374978, 1e-9);
    near("@lim(n,∞) @prod(k,1,n) ((4k^(2))/(4k^(2)-1))", 1.570796326794897, 1e-9);
}

// ---------------------------------------------------------------- EL11: 座標を含む ∞ の積

#[test]
fn el11_sine_product() {
    let defs = "f(x)=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))";
    for (x, want) in [(1.0, 0.8414709848078965), (3.0, 0.1411200080598672), (5.0, -0.9589242746631385)] {
        near_with(defs, &format!("f({x})"), want, 1e-9);
    }
    // x = π では項が 0 になるので 0（零点を描く）
    assert_eq!(value_with(defs, "f(pi)").unwrap(), 0.0);
}

#[test]
fn el11_other_products_in_x() {
    near_with("g(x)=@prod(k,1,∞) cos ((x)/(2^(k)))", "g(2)", 0.4546487134128409, 1e-9);
    let p = "p(x)=@prod(k,1,∞) ((1)/(1-x^(k)))";
    near_with(p, "p(0.5)", 3.462746619455064, 1e-9);
    // x = 1.2 は収束しないので描かない（値を出さない。D20）
    assert!(value_with(p, "p(1.2)").is_err());
}

#[test]
fn el11_reciprocal_gamma() {
    let defs = "h(x)=x e^(eulergamma x) @prod(k,1,∞) (1+((x)/(k)))e^(-x/k)";
    for (x, want) in [(0.5, 0.5641895835477563), (2.5, 0.7522527780636750), (-1.5, 0.4231421876608172)] {
        near_with(defs, &format!("h({x})"), want, 1e-9);
    }
    // x = −1 は k = 1 の項が 0 なので 0
    assert_eq!(value_with(defs, "h(-1)").unwrap(), 0.0);
}

#[test]
fn el11_ellipsis_product_in_x() {
    // cos(x/2)cos(x/4)cos(x/8)… は sin x / x（明示の Π と同じ値）
    let defs = "c(x)=cos ((x)/(2)) cos ((x)/(4)) cos ((x)/(8))…";
    near_with(defs, "c(2)", 2f64.sin() / 2.0, 1e-10);
    near_with(defs, "c(2)", value_with("g(x)=@prod(k,1,∞) cos ((x)/(2^(k)))", "g(2)").unwrap(), 1e-12);
}

/// 2D の曲線（描くときと同じ命令列）: x ∏ (1 − x²/(k²π²)) は sin x。零点 x = 0, ±π, ±2π を通り、π < x < 2π で負
#[test]
fn el11_sine_curve() {
    let src = "y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))";
    let xs = grid(-7.0, 7.0);
    let v = curve_values(&curve_program(src), &xs);
    for (x, v) in xs.iter().zip(&v) {
        assert!((v - x.sin()).abs() <= 1e-9, "x = {x}: {v}（sin x = {}）", x.sin());
    }
    assert_eq!(curve_values(&curve_program(src), &[0.0])[0], 0.0);
    assert!(xs.iter().zip(&v).filter(|(x, _)| **x > 3.2 && **x < 6.2).all(|(_, v)| *v < 0.0));
    // 説明は点ごとの積の計算（描かない点は無い）。⚙ の段 m を出す（D28）
    let m = run_2d(src, (-7.0, 7.0), 1);
    assert_eq!(m.kind(), "y = f(x)（Π の ∞ は点ごとに項の対数の和で計算）");
    assert!(m.nest_stage_available() && m.stage_series());
    // cos(x/2) cos(x/4) … も sin x / x
    let c = curve_values(&curve_program("y=@prod(k,1,∞) cos ((x)/(2^(k)))"), &[2.5, -2.5, 0.3]);
    for (v, want) in c.iter().zip([0.2393888576415826, 0.2393888576415826, 0.9850673555377986]) {
        assert!((v - want).abs() <= 1e-12, "{c:?}");
    }
}

/// D20: 収束しない点は描かず、説明に範囲と点の数。1/(1 − x^k) は |x| < 1 だけ（x → 1 で ∞）
#[test]
fn el11_partition_curve() {
    let src = "y=@prod(k,1,∞) ((1)/(1-x^(k)))";
    let v = curve_values(&curve_program(src), &[0.5, -0.5, 0.25, 0.9, -0.9, 1.0, 1.2, -1.5, 2.4]);
    for (v, want) in v.iter().zip([3.462746619455064, 0.8259519860658427, 1.452353642449597, 777564.2033595822, 9.035577143056909]) {
        assert!((v - want).abs() <= 1e-9 * want, "{v}（正解 {want}）");
    }
    assert!(v[5..].iter().all(|v| v.is_nan()), "{v:?}");
    // 止まった後の説明: 境目を詰めた範囲（格子 0.015 刻みの |x| > 1 の 268 点）。
    // 曲線の細分は x → 1 で急に伸びる所に 10 万点を超えて重いので（テストの set_fixed_timing では 1 秒で止めない）、説明だけ作る
    let ts = grid(-3.0, 3.0);
    let note = graph_core::pointwise::product_note(&curve_program(src), &[&ts, &vec![0.0; ts.len()]], Some("x"), true);
    assert_eq!(note, "Π の ∞ は点ごとに項の対数の和で計算。x ≤ −1, 1 ≤ x の 268 点では項が 1 に近づかないので収束しません（描きません）");
    // ∏ (1 + x/k) は x > 0 で ∞、x < 0 で 0 に発散（描かない）
    let m = run_2d("y=@prod(k,1,∞) (1+((x)/(k)))", (-3.0, 3.0), 1);
    assert!(m.kind().contains("では ∞ に発散します（描きません）") && m.kind().contains("では 0 に発散します（描きません）"), "{}", m.kind());
}

/// D28: ⚙ の段 m で、座標を含む ∞ の Σ・Π を m 項の部分和・部分積で打ち切る（D13 と同じ欄。定数の行には出さない）
#[test]
fn el11_stage_m_for_series() {
    let xs = grid(-3.0, 3.0);
    let (prod, sum) = {
        let _stage = graph_core::nest::set_stage(Some(3.0));
        (
            curve_values(&curve_program("y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))"), &xs),
            curve_values(&curve_program("y=@sum(k,0,∞) x^(k)"), &xs),
        )
    };
    let pi2 = std::f64::consts::PI.powi(2);
    for ((x, p), s) in xs.iter().zip(&prod).zip(&sum) {
        let want = x * (1.0 - x * x / pi2) * (1.0 - x * x / (4.0 * pi2)) * (1.0 - x * x / (9.0 * pi2));
        assert!((p - want).abs() <= 1e-12, "x = {x}: {p}（{want}）");
        assert!((s - (1.0 + x + x * x)).abs() <= 1e-12, "x = {x}: {s}");
    }
    // 画面の入口: 次の plot の 1 回だけ効き、説明は「m 項の部分積・部分和」
    graph_core::ellipsis_style(3.0);
    let m = run_2d("y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))", (-3.0, 3.0), 0);
    assert!(m.kind().contains("Π の ∞ を k = 1 から 3 項の部分積で打ち切った値（⚙ の段 m）"), "{}", m.kind());
    assert!(m.nest_stage_available() && m.stage_series());
    graph_core::ellipsis_style(3.0);
    let m = run_2d("y=@sum(k,0,∞) x^(k)", (-3.0, 3.0), 0);
    assert!(m.kind().contains("Σ の ∞ を k = 0 から 3 項の部分和で打ち切った値（⚙ の段 m）"), "{}", m.kind());
    // 段を外すと元に戻る
    assert!(run_2d("y=@sum(k,0,∞) x^(k)", (-3.0, 3.0), 0).kind().contains("Σ の収束する範囲は"));
    // 座標を含まない行（定数の Σ・Π）は段 m を出さない。入れ子の行は今まで通り（stage_series は立たない）
    for src in ["y=@prod(k,1,∞) (4k^2/(4k^2-1))", "y=@sum(k,1,∞) 1/k^2"] {
        let m = run_2d(src, (-3.0, 3.0), 0);
        assert!(!m.nest_stage_available() && !m.stage_series(), "{src}");
    }
    let m = run_2d("y=x^(x^(x^(…)))", (-3.0, 3.0), 1);
    assert!(m.nest_stage_available() && !m.stage_series());
}

/// BF17（`docs/plan-bugfix.md`・決めたこと 2）: ⚙ の段 m が 2,000 を超えても、座標を含む Σ・Π の行を点ごとに足す・掛ける命令で描く
/// （「項が多すぎます（2000 個まで）」にしない）。m ≤ 2,000 は今までの式の道のまま
#[test]
fn bf17_stage_m_over_2000_terms() {
    let xs = grid(-0.99, 0.99);
    let sum_src = "y=@sum(k,1,∞) ((x^(k))/(k))";
    let prod_src = "y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))";
    let at = |m: f64, src: &str| {
        let _stage = graph_core::nest::set_stage(Some(m));
        curve_values(&curve_program(src), &xs)
    };
    // m = 2,000（式の道）と m = 2,001（点ごとの道）の差は 2,001 項目だけ
    let (old, new) = (at(2000.0, sum_src), at(2001.0, sum_src));
    for ((x, o), n) in xs.iter().zip(&old).zip(&new) {
        let want = o + x.powi(2001) / 2001.0;
        assert!((n - want).abs() <= 1e-12 * want.abs().max(1.0), "x = {x}: {n}（{want}）");
    }
    let (old, new) = (at(2000.0, prod_src), at(2001.0, prod_src));
    let pi2 = std::f64::consts::PI.powi(2);
    for ((x, o), n) in xs.iter().zip(&old).zip(&new) {
        let want = o * (1.0 - x * x / (2001.0f64.powi(2) * pi2));
        assert!((n - want).abs() <= 1e-12 * want.abs().max(1.0), "x = {x}: {n}（{want}）");
    }
    // m = 5,000: 項を順に足した和・掛けた積と 10⁻¹² 以内
    let (sum, prod) = (at(5000.0, sum_src), at(5000.0, prod_src));
    for ((x, s), p) in xs.iter().zip(&sum).zip(&prod) {
        let want: f64 = (1..=5000).map(|k| x.powi(k) / f64::from(k)).sum();
        assert!((s - want).abs() <= 1e-12 * want.abs().max(1.0), "x = {x}: {s}（{want}）");
        let want: f64 = x * (1..=5000).map(|k| 1.0 - x * x / (f64::from(k).powi(2) * pi2)).product::<f64>();
        assert!((p - want).abs() <= 1e-12 * want.abs().max(1.0), "x = {x}: {p}（{want}）");
    }
    // 画面の入口: 描けて、説明は「m 項の部分和・部分積」（点ごとの極限の説明は出さない）。止まった後の細分は、|x| > 1 で急に伸びる所に
    // 30 万点を超えて重いので（画面では点ごとの命令の曲線の細分を 1 秒で止める。テストの set_fixed_timing では止めない）、再生・ドラッグ中の 401 点で見る
    for (src, said) in [(sum_src, "Σ の ∞ を k = 1 から 5000 項の部分和で打ち切った値（⚙ の段 m）"), (prod_src, "Π の ∞ を k = 1 から 5000 項の部分積で打ち切った値（⚙ の段 m）")] {
        graph_core::ellipsis_style(5000.0);
        let m = run_2d(src, (-3.0, 3.0), 1);
        assert!(m.kind().contains(said), "{}", m.kind());
        assert!(!m.kind().contains("点ごとの極限") && !m.kind().contains("項が多すぎます"), "{}", m.kind());
        assert!(m.positions().len() > 300, "{src}");
        assert!(m.nest_stage_available() && m.stage_series());
    }
}

/// BF17: 座標を含む明示の有限の Σ で、項が 2,000 個を超えるもの（$\sum_{k=1}^{10^4}\frac{\sin kx}{k}$）も描ける
#[test]
fn bf17_many_terms_with_coordinates() {
    let src = "y=@sum(k,1,10^(4)) ((sin (k x))/(k))";
    let xs = grid(-3.0, 3.0);
    let got = curve_values(&curve_program(src), &xs);
    for (x, v) in xs.iter().zip(&got) {
        let want: f64 = (1..=10_000).map(|k| (f64::from(k) * x).sin() / f64::from(k)).sum();
        assert!((v - want).abs() <= 1e-12, "x = {x}: {v}（{want}）");
    }
    let m = run_2d(src, (-3.0, 3.0), 0);
    assert!(m.positions().len() > 300 && !m.kind().contains("点ごとの極限"), "{}", m.kind());
    // 実数にならない点は描かない（√ の中が負の項がある点）
    let v = curve_values(&curve_program("y=@sum(k,1,3000) sqrt (x-k/1000)"), &[-1.0, 4.0]);
    assert!(v[0].is_nan() && v[1].is_finite(), "{v:?}");
}

/// BF17（決めたこと 2）: 集合の上の Σ・Π で添字の組が 2,000 個を超えるものも誤りにしない。項が数になる式は数で足し、
/// 座標の入る項は点ごとに添字の組を回して足す・掛ける。2,000 個以下は今までの式の道のまま
#[test]
fn bf17_set_sums_over_2000_terms() {
    // 項が数になる式: 2,000 個（今の道）と 2,001 個（新しい道）の差は 2,001 項目だけ。5,000 個は順に足した値と同じ
    let (old, new) = (value("@sumset(i; 1<=i<=2000) 1/i^(2)").unwrap(), value("@sumset(i; 1<=i<=2001) 1/i^(2)").unwrap());
    assert!((new - old - 1.0 / 2001.0f64.powi(2)).abs() <= 1e-15, "{new} − {old}");
    let want: f64 = (1..=5000).map(|i| 1.0 / f64::from(i).powi(2)).sum();
    near("@sumset(i; 1<=i<=5000) 1/i^(2)", want, 1e-14);
    let want: f64 = (2..=4000).map(|i| 1.0 - 1.0 / f64::from(i).powi(2)).product();
    near("@prodset(i; 2<=i<=4000) (1-1/i^(2))", want, 1e-14);
    // 座標の入る項（1 つの添字・mod の条件）: 順に足した値と 10⁻¹² 以内
    let xs = grid(-3.0, 3.0);
    let got = curve_values(&curve_program("y=@sumset(n; 1<=n<=9000, mod(n,3)=1) ((sin (n x))/(n))"), &xs);
    for (x, v) in xs.iter().zip(&got) {
        let want: f64 = (1..=9000).filter(|n| n % 3 == 1).map(|n| (f64::from(n) * x).sin() / f64::from(n)).sum();
        assert!((v - want).abs() <= 1e-12, "x = {x}: {v}（{want}）");
    }
    // 2 つの添字（3,600 組）の和と積
    let got = curve_values(&curve_program("y=@sumset((m,n); 1<=m<=60, 1<=n<=60) ((sin (m x) cos (n x))/(m n))"), &xs);
    let got_prod = curve_values(&curve_program("y=@prodset((m,n); 1<=m<=60, 1<=n<=60) (1+((x)/(m^(2) n^(2))))"), &xs);
    for ((x, v), p) in xs.iter().zip(&got).zip(&got_prod) {
        let mut want = 0.0;
        let mut want_prod = 1.0;
        for m in 1..=60 {
            for n in 1..=60 {
                let (m, n) = (f64::from(m), f64::from(n));
                want += (m * x).sin() * (n * x).cos() / (m * n);
                want_prod *= 1.0 + x / (m * m * n * n);
            }
        }
        assert!((v - want).abs() <= 1e-12, "x = {x}: {v}（{want}）");
        assert!((p - want_prod).abs() <= 1e-12 * want_prod.abs(), "x = {x}: {p}（{want_prod}）");
    }
    // 素数の上（2,262 個）
    let got = curve_values(&curve_program("y=@sumset(p; 2<=p<=20000, isprime(p)=1) ((cos (p x))/(p))"), &xs);
    let primes: Vec<u32> = (2..=20000u32).filter(|&n| (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)).collect();
    assert_eq!(primes.len(), 2262);
    for (x, v) in xs.iter().zip(&got) {
        let want: f64 = primes.iter().map(|&p| (f64::from(p) * x).cos() / f64::from(p)).sum();
        assert!((v - want).abs() <= 1e-12, "x = {x}: {v}（{want}）");
    }
    // 添字の候補が 20,000 個を超えても誤りにしない（90,000 組のうち m < n の 44,850 組）
    let want: f64 = (1..=300).flat_map(|m| (m + 1..=300).map(move |n| 1.0 / (f64::from(m) * f64::from(n)).powi(2))).sum();
    near("@sumset((m,n); 1<=m<=300, 1<=n<=300, m<n) ((1)/(m^(2) n^(2)))", want, 1e-12); // 比べる側は f64 のふつうの和（丸めの差 10⁻¹⁴ ほど）
    // 画面の入口: 描けて、点ごとの極限の説明は出さない
    let m = run_2d("y=@sumset(n; 1<=n<=9000, mod(n,3)=1) ((sin (n x))/(n))", (-3.0, 3.0), 1);
    assert!(m.positions().len() > 300 && !m.kind().contains("点ごとの極限") && !m.kind().contains("多すぎます"), "{}", m.kind());
}

/// 時間（計画 EL11 の完了の条件）: 2D の 401 点の積の曲線が 300 ms 以内（再生・ドラッグ中の 401 点だけ。el4_tower_curve_is_fast と同じ測り方）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn el11_product_curve_is_fast() {
    for src in [
        "y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))",
        "y=@prod(k,1,∞) ((1)/(1-x^(k)))",
        "y=@prod(k,1,∞) cos ((x)/(2^(k)))",
        "y=x e^(eulergamma x) @prod(k,1,∞) (1+((x)/(k)))e^(-x/k)",
    ] {
        for (lo, hi) in [(-3.0, 3.0), (-10.0, 10.0)] {
            let mut best = f64::INFINITY;
            for k in 0..3 {
                let t = std::time::Instant::now();
                run_2d(src, (lo + 0.01 * f64::from(k), hi), 1);
                best = best.min(t.elapsed().as_secs_f64());
            }
            println!("{src} [{lo}, {hi}]: {:.1} ms", best * 1e3);
            assert!(best < 0.3, "{src}: {:.1} ms", best * 1e3);
        }
    }
    // 止まった後（細分あり）の sin x の積も 0.3 秒以内
    let mut best = f64::INFINITY;
    for k in 0..3 {
        let t = std::time::Instant::now();
        run_2d("y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))", (-10.0 + 0.01 * f64::from(k), 10.0), 0);
        best = best.min(t.elapsed().as_secs_f64());
    }
    println!("細分あり: {:.1} ms", best * 1e3);
    assert!(best < 0.3, "細分あり: {:.1} ms", best * 1e3);
}

// ---------------------------------------------------------------- EL12: 端が文字の有限の積の閉じた形

#[test]
fn el12_closed_forms() {
    // 括弧は今の LaTeX の書き方（\left( \right)）に合わせた（EL0 の表の (2n)! と同じもの）
    assert_eq!(latex("@prod(k,1,n) k"), "n!");
    assert_eq!(latex("@prod(k,1,n) ((k+1)/(k))"), "n+1");
    assert_eq!(latex("@prod(k,2,n) (1-((1)/(k^(2))))"), r"\frac{n+1}{2n}");
    assert_eq!(latex("@prod(k,1,n) 2^(k)"), r"2^{\frac{n\left(n+1\right)}{2}}");
    assert_eq!(latex("@prod(k,1,n) (2k-1)"), r"\frac{\left(2n\right)!}{2^{n}n!}");
}

#[test]
fn el12_closed_form_of_ellipsis_product() {
    // 1·2·3···n（EL2 の後）
    assert_eq!(latex("1*2*3*…*n"), "n!");
}

// ---------------------------------------------------------------- EL13: ∞ の積の厳密値の広げ

#[test]
fn el13_second_degree_factors() {
    let src = "@prod(k,1,∞) (1+((1)/(k^(2))))";
    // 関数の引数の括弧は今の書き方（`\sinh\left(\pi\right)`）
    assert_eq!(latex(src), r"\frac{\sinh\left(\pi\right)}{\pi}");
    near(src, 3.676077910374978, 1e-12);
    let src = "@prod(k,1,∞) (1+((1)/(k^(3))))";
    near(src, 2.428189792098870, 1e-12);
    assert!(latex(src).contains(r"\cosh"));
    let src = "@prod(k,1,∞) (1+((1)/(4k^(2))))";
    near(src, 1.465052383336635, 1e-12);
    assert!(latex(src).contains(r"\sinh"));
}

#[test]
fn el13_parameter_in_the_product() {
    // Π_{k≥1}(1 − a²/k²) = sin(πa)/(πa)（a はスライダー）
    let params: Params = [("a".to_string(), num_complex::Complex64::new(0.3, 0.0))].into_iter().collect();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate("@prod(k,1,∞) (1-((a^(2))/(k^(2))))", &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    // スライダーは値（3/10）が入るので、sin(3π/10) = (1 + √5)/4 まで進んだ今の書き方になる（文字のまま sin(πa)/(πa) は
    // `infinite_product.rs` の parameter_in_the_product。sin が残る値 a = 0.37 もそこ）
    assert_eq!(r.latex, r"\frac{5}{6\pi}+\frac{5\sqrt{5}}{6\pi}");
    assert!((r.approx.unwrap().0 - 0.8583936913341398).abs() < 1e-14, "{:?}", r.approx);
}

#[test]
fn el13_exponent_forms_and_halving() {
    assert_eq!(latex("@prod(k,1,∞) e^(1/k^(2))"), r"e^{\frac{\pi^{2}}{6}}");
    // 今は推定（？）の 3 つが「=」になる
    assert_eq!(latex("@prod(k,1,∞) 2^(1/2^(k))"), "2");
    assert_eq!(latex("@prod(k,0,∞) (1+2^(-2^(k)))"), "2");
    assert_eq!(latex("@prod(k,1,∞) cos ((pi)/(2^(k+1)))"), r"\frac{2}{\pi}");
    // 閉じた形の無い積は見つからないまま
    assert!(matches!(exact("@prod(k,1,∞) (1-2^(-k))").0, Outcome::NotFound(_)));
}

// ---------------------------------------------------------------- EL14: 素数・条件・無限の集合

/// 素数全体（`\prod_{p\ \text{素数}}`・`\prod_{p\text{ prime}}`・`\prod_{p\in\mathbb{P}}` を latex.ts が変えた形）
const ALL_PRIMES: &str = "@prodset(p; isprime (p)=1)";
/// 添字の文字だけの `\prod_p`（条件の無い ⊤。p の慣習で素数と読む。D22）
const PRIMES_BY_CONVENTION: &str = "@prodset(p; ⊤)";
/// p の慣習の読み方の文
const PRIME_READING: &str = r"p\ \text{は素数（}\prod_{p}\text{ の慣習）}";

#[test]
fn el14_euler_product() {
    for head in [ALL_PRIMES, PRIMES_BY_CONVENTION] {
        let src = format!("{head} ((1)/(1-p^(-2)))");
        near(&src, 1.644934066848226, 1e-8);
        assert_eq!(latex(&src), r"\frac{\pi^{2}}{6}");
    }
    near("@sumset(p; ⊤) ((1)/(p^(2)))", 0.4522474200410655, 1e-8);
    // 注: 素数 N まで・残りは見積もり（Σ 1/p² の残りは 6.4 × 10⁻⁸、π²/6 の積は 1.1 × 10⁻⁷）
    let m = run(&format!("{PRIMES_BY_CONVENTION} ((1)/(1-p^(-2)))"), "", &[]).unwrap();
    assert!(m.kind().contains("素数 1,048,576 まで。残りは見積もり（約 1.1×10⁻⁷）"), "{}", m.kind());
    assert_eq!(m.ellipsis_reading(), PRIME_READING);
    let m = run(&format!("{ALL_PRIMES} ((1)/(1-p^(-2)))"), "", &[]).unwrap();
    assert_eq!(m.ellipsis_reading(), "", "素数と書いた行には慣習の文を出さない");
    // ほかのオイラー積: Π(1 + p⁻²) = ζ(2)/ζ(4) = 15/π²、Π(1 − p⁻³) = 1/ζ(3)
    near("@prodset(p; ⊤) (1+p^(-2))", 15.0 / (PI * PI), 1e-8);
    assert_eq!(latex("@prodset(p; ⊤) (1+p^(-2))"), r"\frac{15}{\pi^{2}}");
    near("@prodset(p; ⊤) (1-p^(-3))", 1.0 / 1.2020569031595942, 1e-8);
    assert!(matches!(exact("@prodset(p; ⊤) (1-p^(-3))").0, Outcome::Found(_)));
    // 素数の和（素数ゼータ関数）は数値だけ
    assert!(matches!(exact("@sumset(p; ⊤) ((1)/(p^(2)))").0, Outcome::NotFound(_)));
}

#[test]
fn el14_prime_conditions() {
    // 上の端だけ（下の端が無い。p は素数と読む）
    near("@prodset(p; p<=100) ((1)/(1-p^(-2)))", 1.641945196621116, 1e-12);
    // p ∣ 12 は素数 2, 3 だけ（今までは約数 1, 2, 3, 4, 6, 12 全部で 0 だった。D22 で答えが変わる）
    near("@prodset(p; p∣12) (1-((1)/(p)))", 1.0 / 3.0, 1e-15);
    assert_eq!(latex("@prodset(p; p∣12) (1-((1)/(p)))"), r"\frac{1}{3}");
    assert_eq!(run("@prodset(p; p∣12) (1-((1)/(p)))", "", &[]).unwrap().ellipsis_reading(), PRIME_READING);
    // 下の端を書いた p・ほかの文字は今のまま整数（読み方の文も無い）
    assert_eq!(value("@sumset(p; 1<=p<=10) p").unwrap(), 55.0);
    assert_eq!(value("@sumset(d; d∣12) d").unwrap(), 28.0);
    assert_eq!(run("@sumset(d; d∣12) d", "", &[]).unwrap().ellipsis_reading(), "");
    // \prod_{p\le x}（x はスライダー a）: 素数 ≤ a の積。項が 2,000 個を超えても（素数 ≤ 10⁵ は 9,592 個）
    let at = |src: &str, a: f64| {
        let mut ps = Params::new();
        ps.insert("a".into(), num_complex::Complex64::new(a, 0.0));
        let _d = expand::install(expand::Defs::parse("", &ps));
        graph_core::equation::eval_constant_with(src, &ps).unwrap().0
    };
    assert_eq!(at("@prodset(p; p<=a) p", 30.0), 6469693230.0);
    assert_eq!(at("@sumset(p; p<=a) 1", 100000.0), 9592.0);
    // \substack の行は「かつ」
    assert_eq!(value("@prodset(k; 1<=k<=10, mod (k,2)=1) k").unwrap(), 945.0);
    // 添字の文字だけで p でなければ、今までの latex.ts と同じ誤り
    assert!(value("@sumset(k; ⊤) k").unwrap_err().contains("Σ の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください"));
}

/// 下の端の無い条件（今までは「下の端が要る」誤り）。無限の集合は Σ・Π の ∞ と同じ値（同じ道なのでビットまで）
#[test]
fn el14_unbounded_condition() {
    near("@prodset(k; k>=1) (1+((1)/(k^(2))))", 3.676077910374978, 1e-10);
    assert_eq!(value("@prodset(k; k>=1) (1+((1)/(k^(2))))").unwrap(), value("@prod(k,1,∞) (1+((1)/(k^(2))))").unwrap());
    assert_eq!(latex("@prodset(k; k>=1) (1+((1)/(k^(2))))"), latex("@prod(k,1,∞) (1+((1)/(k^(2))))"));
    // mod(k, q) = r は k = qj + r（奇数の 1/k² の和 = π²/8）
    near("@sumset(k; k>=0, mod (k,2)=1) ((1)/(k^(2)))", PI * PI / 8.0, 1e-10);
    assert_eq!(latex("@sumset(k; k>=0, mod (k,2)=1) ((1)/(k^(2)))"), r"\frac{\pi^{2}}{8}");
}

#[test]
fn el14_prime_reciprocal_sum_diverges() {
    // Σ 1/p は発散（パネル。+∞ に発散）
    let p = limit_panel("@sumset(p; ⊤) ((1)/(p))", "", &[]);
    assert_eq!(p[4], 2.0, "{p:?}");
    assert_eq!(p[5], f64::INFINITY, "{p:?}");
}

// ---------------------------------------------------------------- EL15: 積のパネル・複素数の項

#[test]
fn el15_divergent_product_panel() {
    // Π(1 + 1/k) は値が出ず、パネルで +∞ に発散
    let p = limit_panel("@prod(k,1,∞) (1+((1)/(k)))", "", &[]);
    assert_eq!(p.len(), 8, "パネルが出ない");
    assert_eq!((p[4], p[5]), (2.0, f64::INFINITY), "{p:?}");
}

#[test]
fn el15_complex_terms() {
    let z = graph_core::equation::eval_constant_complex("@prod(k,1,∞) (1+((i)/(k^(2))))", &Params::new()).unwrap();
    assert!((z.re - 0.2142572466914117).abs() < 1e-10 && (z.im - 1.456521355189301).abs() < 1e-10, "{z}");
    let z = graph_core::equation::eval_constant_complex("@sum(k,1,∞) ((i)/(k^(2)))", &Params::new()).unwrap();
    assert!(z.re.abs() < 1e-10 && (z.im - PI * PI / 6.0).abs() < 1e-10, "{z}");
}

#[test]
fn el15_oscillating_complex_product() {
    // Π(1 + i/k): 大きさは 1.917310071525985 に近づき、偏角が回り続ける（振動）
    let p = limit_panel("@prod(k,1,∞) (1+((i)/(k)))", "", &[]);
    assert_eq!(p[4], 3.0, "{p:?}");
}


/// 座標の入る ∞ の和で、項が小さくなっているが 400 項では足りない点（|x| が 1 のすぐ内側）は、誤った値を描かない（描かないか、正しい値）。
/// EL8 の作業者が見つけた: x = −0.999 で 400 項の部分和 0.165（正しくは 1/(1 − x) = 0.50025…）を描き、x = −1 の手前に縦の線が出る
#[test]
fn el8_slow_points_near_radius_are_not_wrong() {
    let xs = [-0.999, -0.9985, 0.999];
    let vs = values_in_x("@sum(k,0,∞) x^(k)", &xs);
    for (x, v) in xs.iter().zip(&vs) {
        assert!(v.is_nan() || (v - 1.0 / (1.0 - x)).abs() <= 1e-6, "x = {x} で {v}（正しくは {}）", 1.0 / (1.0 - x));
    }
}

// ---------------------------------------------------------------- EL16: q-ポッホハマー記号（D27）

/// `@qpoch(a,q,n)`（latex.ts の `(a;q)_n`）は Π_{j=0}^{n-1}(1 − a q^j) と同じ値・同じ厳密値で、読み方の文を出す
#[test]
fn el16_q_pochhammer() {
    // (q;q)_∞（q = 0.5）・(1/2;1/2)_5 は書き直し先の積と同じ値
    near("@qpoch(0.5,0.5,∞)", 0.2887880950866024, 1e-12);
    near("@qpoch(1/2,1/2,5)", 9765.0 / 32768.0, 1e-15);
    near("@qpoch(2,3,0)", 1.0, 0.0);
    // 同じ積を Π で書いた行と同じ答え（厳密値）
    same_latex("@qpoch(1/2,1/2,5)", "@prod(j,0,4) (1-1/2*(1/2)^j)");
    // 添字の文字は a・q・n で使っていない文字（j が a にあれば k）
    let m = run("z=@qpoch(j,0.5,3)", "", &[("j", 0.5)]).unwrap();
    assert_eq!(m.ellipsis_reading(), r"\left(j;0.5\right)_{3}=\prod_{k=0}^{2}\left(1-j\cdot 0.5^{k}\right)");
    // 読み方の文
    let m = run("z=@qpoch(a,q,n)", "", &[("a", 0.5), ("q", 0.5), ("n", 3.0)]).unwrap();
    assert_eq!(m.ellipsis_reading(), r"\left(a;q\right)_{n}=\prod_{j=0}^{n-1}\left(1-aq^{j}\right)");
    // 座標を含む行: 分割数の母関数 1/(x;x)_∞ は x = 0.5 で 1/0.2887880950866024
    let vs = values_in_x("1/@qpoch(x,x,∞)", &[0.5]);
    assert!((vs[0] - 1.0 / 0.2887880950866024).abs() < 1e-9, "{vs:?}");
}

/// 見つけた不具合（EL16 のサンプルの確認中）: 項が 1 − a x^k（a ≠ 1。1 ± x^k の形でない）の座標を含む ∞ の積は、格子 401 点のうち
/// 242〜378 点が「値が実数にならない」と数えられて描かれない（1 点ずつ値を取ると、x = 0.3・−0.3・0.7 で実数の値が出る。1 − 0.5^{k+1} x の形は問題なし）
#[test]
fn el16_bug_product_not_real_points() {
    let src = "@prod(k,0,∞) (1-0.5*x^k)";
    let ts = grid(-3.0, 3.0);
    let note = graph_core::pointwise::product_note(&curve_program(src), &[&ts, &vec![0.0; ts.len()]], Some("x"), true);
    assert!(!note.contains("実数にならない"), "{note}");
}

/// sin の反復はどの x からも 0 に収束する（ゆっくり）。「x = 0 の近くだけ収束」と言わず、ほとんど描かないことにしない（#295）。
/// 中立の不動点 0（sin′(0) = 1）に両側から吸い込まれるので、不動点の道（計画 `docs/plan-bugfix.md` の 2.4。BF10）で「0 に収束（とても遅い）」
#[test]
fn el4_iterated_sine_converges_everywhere() {
    let kind = run_2d("y=sin sin …x", (-3.0, 3.0), 0).kind();
    assert!(!kind.contains("≤ x ≤ 0.0001"), "{kind}");
    assert!(!kind.contains("判定できない点"), "{kind}");
    assert!(kind.contains("表示範囲の全体で 0 に収束（とても遅い。4096 段で誤差およそ 0.027）"), "{kind}");
    // 値はどの点も 0（x が小さい点も、まだ動いている段の値 ≈ x を極限と取り違えない。前は x = 10⁻⁴ で 10⁻⁴ に収束と言っていた）
    let xs = [-3.0, -1.0, -1e-4, -1e-7, 1e-6, 0.0, 0.5, 2.0, 3.0];
    let v = curve_values(&curve_program("y=sin sin …x"), &xs);
    assert!(v.iter().all(|&v| v == 0.0), "{v:?}");
    // tanh も同じ（tanh′(0) = 1）。cos は縮む不動点なので「とても遅い」と言わない
    assert!(run_2d("y=tanh tanh …x", (-3.0, 3.0), 0).kind().contains("表示範囲の全体で 0 に収束（とても遅い"));
    assert!(!run_2d("y=cos cos …x", (-3.0, 3.0), 0).kind().contains("とても遅い"));
}

/// 不動点の道（BF10。計画 `docs/plan-bugfix.md` の 2.4）: 定数の入れ子で、段がくり返しに入らない行（中立の不動点・境目のそばの遅い収束・
/// 周期 2 の決まりが遅い）。値は mpmath（−W(−ln a)/ln a と、a^{a^T} = T の 2 つの根）
#[test]
fn bf10_fixed_point_constant_lines() {
    // sin の反復は中立の不動点 0 に両側から吸い込まれる（とても遅い）。前は「判定できない」
    let m = run("sin sin …1", "", &[]).unwrap();
    let p = m.limit_values();
    assert_eq!((p[4], p[7]), (1.0, 0.0), "{p:?}");
    assert!(m.kind().contains("収束がとても遅い（4096 段で誤差およそ 0.027）"), "{}", m.kind());
    // 塔の e^{1/e} のすぐ下（段の値が片側から縮む区間に入る）と、e^{-e} のすぐ上（F′ ≈ −1 で遅い）。前はどちらも「判定できない」
    for (a, want) in [(1.4446, 2.675413353822742), (0.066, 0.3678917092512954)] {
        let p = limit_panel("a^(a^(a^(…)))", "", &[("a", a)]);
        assert!((p[7] - want).abs() < 1e-9, "a = {a}: {p:?}");
    }
    // e^{-e} のすぐ下は周期 2（前は振動とだけ言い、値を出さなかった）
    let mut c = run("a^(a^(a^(…)))", "", &[("a", 0.0659)]).unwrap().limit_cycle();
    c.sort_by(f64::total_cmp);
    assert!(c.len() == 2 && (c[0] - 0.3480993805327652).abs() < 1e-9 && (c[1] - 0.3880205656887623).abs() < 1e-9, "{c:?}");
    // e^{1/e}（f64 では上下どちらか分からない、片側からだけ吸い込む不動点 e）は値を出さない
    let p = limit_panel("a^(a^(a^(…)))", "", &[("a", 1.444667861009766)]);
    assert!(p[7].is_nan(), "{p:?}");
    // 種によって行き先が変わる √√⋯ の知らせは今のまま
    let reading = run("sqrt(sqrt(sqrt(…)))", "", &[]).unwrap().ellipsis_reading();
    assert!(reading.contains(r"\text{種によって値が変わります（種 0 なら 0、種 1 なら 1）}"), "{reading}");
}

/// 不動点の道（BF10）: x の塔の、境目 e^{-e} のすぐ上は閉じた形の値、すぐ下は周期 2 の点線の枝
#[test]
fn bf10_tower_near_lower_boundary() {
    let prog = curve_program("y=x^(x^(x^(…)))");
    let v = curve_values(&prog, &[0.066, 0.0661]);
    assert!((v[0] - 0.3678917092512954).abs() < 1e-9, "{v:?}");
    let closed = curve_values(&curve_program("y=-((lambertW(-ln(x)))/(ln(x)))"), &[0.0661])[0];
    assert!((v[1] - closed).abs() < 1e-9, "{v:?}（閉じた形 {closed}）");
    let s = graph_core::pointwise::nest_summary(&prog, &[0.0655, 0.0659, 0.5], "x", false);
    let mut b: Vec<f64> = s.branches.iter().flatten().filter(|p| p[0] == 0.0659).map(|p| p[1]).collect();
    b.sort_by(f64::total_cmp);
    assert!(b.len() == 2 && (b[0] - 0.3480993805327652).abs() < 1e-9 && (b[1] - 0.3880205656887623).abs() < 1e-9, "{b:?}");
}

/// 座標の入る ∞ の和で、初めの項が 4 つ以上ちょうど 0（C(k, 4) の k = 0..3）でも、そこで収束したとしない
#[test]
fn leading_zero_terms_do_not_stop_the_truncated_sum() {
    let xs = [0.1, 0.5, -0.5];
    let vs = values_in_x("@sum(k,0,∞) nCr(k,4) x^k", &xs);
    for (x, v) in xs.iter().zip(&vs) {
        let want = x.powi(4) / (1.0 - x).powi(5);
        assert!((v - want).abs() <= 1e-9 * want.abs().max(1e-3), "x = {x} で {v}（正しくは {want}）");
    }
}
