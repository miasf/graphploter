//! 式・概念集の読み取り（文書 21。`docs/plan-catalog-reading.md`）。latex.ts が書き直した計算エンジンの文が、
//! 書き直した明示の形と同じ答え（メッシュがビットまで同じ・同じ値）になること。LaTeX → 文は `web/src/lib/latexCatalog.test.ts`
//!
//! RD1: 関数の名前。sech・csch・coth とその逆関数（読むときに 1/cosh x・arcosh(1/x) に書き換える）、
//! ISO・仏・露の長い別名（arsinh・argsh・cosec など。文字で打っても読む。D4）、lb x = log₂ x（D5）、知らない名前 {名前}（D3）
//!
//! RD2: 添字の付いた特殊関数 T_7(x)・J_ν(x)・Y_l^m・C_n^r と W(x)・η(x)・Γ'(x)（D1・D2）。名前を定義していれば書いたとおり（2.2）

use graph_core::functions::Func;
use graph_core::{definitions, plot, MeshResult};

fn run(src: &str, defs: &str) -> Result<MeshResult, String> {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .map_err(|_| format!("{src} が描けない"))
}

fn error_of(src: &str, defs: &str) -> String {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    match graph_core::equation::compile(src) {
        Ok(_) => String::new(),
        Err(e) => e,
    }
}

/// 書き直した文 `a` と明示の形 `b` が同じメッシュ（頂点がビットまで同じ・三角形が同じ・説明が同じ）になること
fn same(a: &str, b: &str, defs: &str) {
    for src in [a, b] {
        let e = error_of(src, defs);
        assert!(e.is_empty(), "{src}: {e}");
    }
    let ma = run(a, defs).unwrap_or_else(|e| panic!("{e}: {}", error_of(a, defs)));
    let mb = run(b, defs).unwrap_or_else(|e| panic!("{e}: {}", error_of(b, defs)));
    let (pa, pb) = (ma.positions(), mb.positions());
    assert!(!pa.is_empty(), "{a} が空");
    assert_eq!(pa.len(), pb.len(), "{a} と {b} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "{a} と {b} の頂点");
    assert_eq!(ma.indices(), mb.indices(), "{a} と {b} の三角形");
    assert_eq!(ma.kind(), mb.kind(), "{a} と {b} の説明");
}

fn value(src: &str) -> f64 {
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 表に無い双曲線関数（latex.ts の `\operatorname{sech}(x)` → ` sech (x)`）は、逆数の明示の形と同じ
#[test]
fn reciprocal_hyperbolic_functions() {
    same("y= sech (x)", "y=((1)/( cosh (x)))", "");
    same("y= csch (x)", "y=1/sinh(x)", "");
    same("y= coth (x)", "y=1/tanh(x)", "");
    // 括弧なし・累乗（sech^2 x = (sech x)^2）・係数
    same("y= sech x", "y=1/cosh(x)", "");
    same("y= sech ^(2)x", "y=(1/cosh(x))^2", "");
    same("y=2 sech (x)+x", "y=2(1/cosh(x))+x", "");
    // 逆関数: arsech x = arcosh(1/x)・arcsch x = arsinh(1/x)・arcoth x = artanh(1/x)（綴りの揺れ ar・arc・a も）
    same("y= arsech (x)", "y=acosh(1/x)", "");
    same("y= arcsech (x)", "y=acosh(1/x)", "");
    same("y= asech (x)", "y=acosh(1/x)", "");
    same("y= arcsch (x)", "y=asinh(1/x)", "");
    same("y= acsch (x)", "y=asinh(1/x)", "");
    same("y= arcoth (x)", "y=atanh(1/x)", "");
    same("y= acoth (x)", "y=atanh(1/x)", "");
    // 括弧つきの −1 乗は逆関数（\coth^{-1} は latex.ts が arcoth にする）
    same("y= sech ^((-1))(x)", "y=acosh(1/x)", "");
    // 曲面の中でも（擬球 #360）
    same("z= sech (x) cos (y)", "z=(1/cosh(x))cos(y)", "");
}

/// ISO・仏・露の長い別名（D4）は、文字で打った式でも代表の名前と同じ
#[test]
fn long_aliases() {
    same("y= artanh (x)", "y=atanh(x)", "");
    same("y= arsinh x", "y=asinh(x)", "");
    same("y= arcosh (x)", "y=acosh(x)", "");
    same("y= argsh (x)", "y=asinh(x)", "");
    same("y= argch (x)", "y=acosh(x)", "");
    same("y= argth (x)", "y=atanh(x)", "");
    same("y= cosec x", "y=csc(x)", "");
    // #252 の双曲距離 z = 2 artanh √(x² + y²)
    same("z=2 artanh (sqrt(x^(2)+y^(2)))", "z=2atanh(sqrt(x^2+y^2))", "");
}

/// `\operatorname{…}` の中だけの短い別名（latex.ts が書き直す。#120・#130・#145・#143・#152）は、表の関数と同じ
#[test]
fn operator_only_aliases_reach_the_table() {
    same("z= Re (sin(x+iy))+ arg (conj(x+iy)+1)", "z=Re(sin(x+i y))+arg(conj(x+i y)+1)", "");
    same("y= airyAi (x)", "y=airyAi(x)", "");
    same("z= jacobiSN (x,0.7) jacobiCN (y,0.7)", "z=jacobiSN(x,0.7)*jacobiCN(y,0.7)", "");
    same("y= log x", "y=log(x)", "");
}

/// lb x（D5）: 数の式なら log₂ x（`\log_2 x` → `@logbase(2) x` と同じ形）、集合なら下界の集合のまま
#[test]
fn lb_is_binary_log_for_numbers() {
    same("y= @lb(x)", "y= @logbase(2) x", "");
    same("y= @lb(x^2+1)", "y= @logbase(2) (x^2+1)", "");
    assert_eq!(value("@lb(8)"), 3.0);
    assert_eq!(value("@lb(8)").to_bits(), value("@logbase(2) 8").to_bits());
    // 集合の下界は今までどおり（値の位置では「集合なので」の誤り）
    let e = error_of("y= @lb(⦃1,2⦄)", "");
    assert!(e.contains("集合なので"), "{e}");
    let e = error_of("y= @lb(S)", "S = ⦃1, 2⦄");
    assert!(e.contains("集合なので"), "{e}");
}

/// 知らない `\operatorname{名前}`（D3）: latex.ts の {名前} は 1 つの名前。定義すれば関数として使え、定義しなければ名前ごと「使えません」
#[test]
fn unknown_operator_names_are_one_name() {
    let e = error_of("y= {foo} (x)", "");
    assert!(e.contains("'foo'"), "{e}");
    same("y= {area} (x)", "y=pi x^2", "{area}(r)=pi r^2");
    // 足したボタンの行（params.ts の latexName: \operatorname{area}\left(x\right)=x → {area}(x)=x）
    same("y= {area} (x)", "y=x", "{area}(x)=x");
}

/// 擬球（#360）の頂点は、半径 sech u ≤ 1 の中（1 + 10⁻⁶ まで）
#[test]
fn pseudosphere_stays_inside_unit_radius() {
    let src = "( sech (u) cos (v), sech (u) sin (v),u- tanh (u))";
    assert_eq!(error_of(src, ""), "");
    let m = plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "u,v", &[-3.0, 3.0, 0.0, std::f64::consts::TAU], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("擬球が描けない"));
    let p = m.positions();
    assert!(p.len() > 300, "頂点が少ない（{}）", p.len() / 3);
    let max = p.chunks(3).map(|c| (c[0] as f64).hypot(c[1] as f64)).fold(0.0, f64::max);
    assert!(max <= 1.0 + 1e-6, "半径の最大 {max}");
    assert!(max > 0.99, "半径の最大 {max}（u = 0 の縁まで描けていない）");
}

/// web/src/lib/autoNames.ts の ENGINE_NAMES（latex.ts が知らない名前を見分ける表）が、関数の表と同じ名前を持つ
#[test]
fn engine_names_match_the_function_table() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/lib/autoNames.ts")).expect("autoNames.ts");
    let start = src.find("export const ENGINE_NAMES").expect("ENGINE_NAMES");
    let start = start + src[start..].find("= [").expect("= [");
    let body = &src[start..start + src[start..].find(']').expect("]")];
    let listed: Vec<&str> = body.split('\'').skip(1).step_by(2).collect();
    let table: Vec<&str> = Func::all().flat_map(|f| f.names().iter().copied()).filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric())).collect();
    for n in &table {
        assert!(listed.contains(n), "ENGINE_NAMES に {n} が無い");
    }
    // 表に無いもの: 書き換える名前（parser.rs の RECIPROCAL_NAMES）・定数・座標の名前
    let extra = ["sech", "csch", "coth", "arsech", "arcsech", "asech", "arcsch", "arccsch", "acsch", "arcoth", "arccoth", "acoth", "pi", "eulergamma", "catalan", "theta", "phi", "rho", "sigma", "tau", "mu", "nu"];
    for n in &listed {
        assert!(table.contains(n) || extra.contains(n), "ENGINE_NAMES の {n} は関数の表に無い");
        // 関数はどれも 1 つの名前として読む（文字の積に割らない）
        if extra[12..].contains(n) {
            continue;
        }
        let e = error_of(&format!("y={n}(x)"), "");
        assert!(!e.contains("変数 '"), "{n}: {e}");
    }
}

// ---- RD2: 添字の付いた特殊関数（D1）と 1 文字の名前の特殊関数（D2） ----

/// パラメータ（スライダー）を入れて描く（`values` は名前ごとに実部・虚部）
fn run_with(src: &str, defs: &str, names: &str, values: &[f64]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn same_mesh(a: &MeshResult, b: &MeshResult, what: &str) {
    let (pa, pb) = (a.positions(), b.positions());
    assert!(!pa.is_empty(), "{what} が空");
    assert_eq!(pa.len(), pb.len(), "{what} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "{what} の頂点");
    assert_eq!(a.indices(), b.indices(), "{what} の三角形");
}

/// latex.ts の T_7(x)・J_0(…)・Y_3^(2)(…) は、表の関数の明示の形と同じ（定義していない名前のとき。2.2）
#[test]
fn subscripted_special_functions() {
    same("y=T_7(x)", "y=chebyshevT(7,x)", "");
    same("y=U_3(x)", "y=chebyshevU(3,x)", "");
    same("y=H_4(x)e^(-x^(2)/2)", "y=hermiteH(4,x)e^(-x^2/2)", "");
    same("y=L_3(x)", "y=laguerreL(3,x)", "");
    same("y=P_5(x)", "y=legendreP(5,x)", "");
    same("y=J_1(x)", "y=besselJ(1,x)", "");
    same("y=Y_1(x)", "y=besselY(1,x)", "");
    same("y=I_0(x)", "y=besselI(0,x)", "");
    same("y=K_1(x)", "y=besselK(1,x)", "");
    // #144・#329・#228・#466
    same("z=J_0( sqrt(x^(2)+y^(2)))-0.5Y_1( sqrt(x^(2)+y^(2))+0.5)", "z=besselJ(0,sqrt(x^2+y^2))-0.5besselY(1,sqrt(x^2+y^2)+0.5)", "");
    same("z=(((2J_1( sqrt(x^(2)+y^(2))))/(sqrt(x^(2)+y^(2)))))^(2)", "z=(2besselJ(1,sqrt(x^2+y^2))/sqrt(x^2+y^2))^2", "");
    same("T_4(x)+T_4(y)+T_4(z)=0", "chebyshevT(4,x)+chebyshevT(4,y)+chebyshevT(4,z)=0", "");
    same("y=((1)/(sqrt(1+0.1T_4(x)^(2))))", "y=1/sqrt(1+0.1chebyshevT(4,x)^2)", "");
    // 文字の添字（パラメータ）: J_ν(x) → besselJ(ν, x)
    let a = run_with("y=J_(nu)(x)", "", "nu", &[1.5, 0.0]);
    let b = run_with("y=besselJ(nu,x)", "", "nu", &[1.5, 0.0]);
    same_mesh(&a, &b, "J_ν(x)");
    // 値: T₇(0.5) = 0.5、H₄(1) = −20、球面調和関数（書いた順のまま）、組合せ・順列 C_n^r・A_n^r
    assert!((value("T_7(0.5)") - 0.5).abs() < 1e-12);
    assert_eq!(value("H_4(1)"), -20.0);
    assert_eq!(value("Re(Y_3^(2)(0.7,0.4))").to_bits(), value("Re(sphericalHarmonicY(3,2,0.7,0.4))").to_bits());
    assert_eq!(value("C_(5)^(2)"), 10.0);
    assert_eq!(value("A_(5)^(2)"), 20.0);
    // 読み方の行（2.3）
    let m = run_with("y=T_7(x)", "", "", &[]);
    assert!(m.ellipsis_reading().contains("チェビシェフ多項式"), "{}", m.ellipsis_reading());
    assert!(m.ellipsis_reading().contains("T_{7}"), "{}", m.ellipsis_reading());
}

/// 利用者の定義が勝つ（2.2）: スライダー T₇・数列 T_n・関数 T を定義していれば、書いたとおり
#[test]
fn user_definitions_win_over_special_functions() {
    // T_7 = 2 のスライダーがあれば T_7(x) は 2x
    let a = run_with("y=T_7(x)", "", "T7", &[2.0, 0.0]);
    let b = run_with("y=2x", "", "", &[]);
    same_mesh(&a, &b, "T₇ = 2 の T_7(x)");
    assert_eq!(a.ellipsis_reading(), "", "定義したときは読み方の行を出さない");
    // 名前 T のスライダー（T_n の頭）でも書いたとおり（T7 は未定義のまま）
    let e = error_of("y=T_7(x)", "T(x)=x^2");
    assert!(e.contains("'T7'"), "{e}");
    // 数列 T_n を定義すると T_7 はその項
    same("y=T_7(x)", "y=49x", "T_(n)=n^2");
    // W・η のスライダー
    let a = run_with("y=W(x+1)", "", "W", &[3.0, 0.0]);
    let b = run_with("y=3(x+1)", "", "", &[]);
    same_mesh(&a, &b, "W = 3 の W(x+1)");
    // 2 つの引数・組の添字は今までどおり（J_f(x, y) は掛け算、行列の成分 A_(1, 2)）
    let e = error_of("z=J_(f)(x,y)", "");
    assert!(e.contains("J_(…) の添字"), "{e}");
    // 数字の添字の C_1^2 は定数 C₁ の 2 乗（組合せにしない）
    assert!(error_of("y=C_1^(2)x", "").contains("'C1'"), "{}", error_of("y=C_1^(2)x", ""));
}

/// 1 文字の名前 W(·)・η(·)（D2）と、Γ の導関数・超幾何関数・多重対数の値
#[test]
fn one_letter_special_functions_and_values() {
    same("z=Re(W(x+iy))", "z=Re(lambertW(x+i y))", "");
    same("z=abs( {eta} (x+iy))", "z=abs(dirichletEta(x+i y))", "");
    assert_eq!(value("W(1)"), 0.5671432904097838);
    assert!((value("{eta}(1)") - std::f64::consts::LN_2).abs() < 1e-12);
    // Γ'(x) = Γ(x)ψ(x)（latex.ts の \Gamma'(x) → gamma '(x)）
    assert!((value("((gamma '(1))/(gamma (1)))") + 0.5772156649015329).abs() < 1e-12);
    same("y=((gamma '(x))/(gamma (x)))", "y=gamma(x)digamma(x)/gamma(x)", "");
    // {}_2F_1(1/2, 1/2; 1; 1/2)（latex.ts が hyp2F1 にする）
    assert!((value("hyp2F1(((1)/(2)),((1)/(2)),1,((1)/(2)))") - 1.1803405990160962).abs() < 1e-12);
    same("z= Im ( polylog(2,x+iy) )", "z=Im(polylog(2,x+i y))", "");
    // 括弧の続かない Γ は変数（latex.ts の {Gamma}。#190）: スライダーで描ける
    let a = run_with("y(1-((1)/(x^(2)+y^(2))))+(({Gamma})/(2 pi)) ln sqrt(x^(2)+y^(2))=C", "", "Gamma,C", &[1.0, 0.0, 0.5, 0.0]);
    assert!(!a.positions().is_empty());
    // η を定義した行があれば η(·) は書いたとおり
    let e = error_of("y= {eta} (x)", "");
    assert!(e.is_empty(), "{e}");
}

// ---- RD6: 漸化式と常微分方程式の形（= 0 の漸化式・同じ行の初項・脱出時間の自動の図・最高階で解いていない形。D13） ----

/// 2D 表示（flat）でパラメータ付きの行を描く（`values` は名前ごとに実部・虚部）。定義の一覧には、画面と同じく行そのものも入れる
fn rd6_plot(src: &str, defs: &str, names: &str, values: &[f64]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(&if defs.is_empty() { src.to_string() } else { format!("{defs}\n{src}") });
    plot(src, &[-2.5, 1.0, -1.25, 1.25, -2.0, 2.0], 40, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn rd6_error(src: &str, defs: &str, params: &[(&str, f64)]) -> String {
    let p: graph_core::eval::Params = params.iter().map(|(k, v)| (k.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&format!("{defs}\n{src}"), &p));
    match graph_core::equation::compile_with(src, &p, &graph_core::equation::Space::standard()) {
        Ok(_) => String::new(),
        Err(e) => e,
    }
}

fn bits_equal(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()))
}

/// = 0 の形の漸化式（#454）は、一番大きい番号の項について解いた形と同じ点
#[test]
fn recurrence_written_as_zero() {
    let a = "a_(n+2)-5a_(n+1)+6a_(n)=0";
    let b = "a_(n+2)=5a_(n+1)-6a_(n)";
    let (ma, mb) = (rd6_plot(a, "", "a0,a1", &[1.0, 0.0, 2.0, 0.0]), rd6_plot(b, "", "a0,a1", &[1.0, 0.0, 2.0, 0.0]));
    assert!(!ma.positions().is_empty(), "{}", ma.kind());
    assert!(bits_equal(&ma.positions(), &mb.positions()), "{a} と {b} の点");
    assert_eq!(ma.kind(), mb.kind());
    // a_n = 2^n（a_0 = 1, a_1 = 2）: 点 (n, 2^n)
    let p = ma.positions();
    let finite: Vec<&[f32]> = p.chunks(3).filter(|q| q[0].is_finite()).collect();
    assert!(finite.len() >= 2, "{p:?}");
    for q in finite {
        assert_eq!(q[1], 2f32.powf(q[0]), "({}, {})", q[0], q[1]);
    }
    // 移項・係数のある形も（2a_(n+1) = a_(n) + a_(n+2) は a_(n+2) = 2a_(n+1) - a_(n)）
    let c = rd6_plot("2a_(n+1)=a_(n)+a_(n+2)", "", "a0,a1", &[1.0, 0.0, 2.0, 0.0]);
    let d = rd6_plot("a_(n+2)=2a_(n+1)-a_(n)", "", "a0,a1", &[1.0, 0.0, 2.0, 0.0]);
    assert!(bits_equal(&c.positions(), &d.positions()));
    // 初項が無ければ、今の「初項を定義してください」（スライダーを追加の道）。足す名前に添字の n は入らない
    let e = rd6_error(a, "", &[]);
    assert!(e.contains("初項 a_"), "{e}");
    let first = e.strip_prefix("変数 '").and_then(|r| r.split_once('\'')).map(|(n, _)| n.to_string()).unwrap();
    let names = graph_core::missing_names(&first);
    assert!(!names.split(',').any(|n| n == "n"), "{names}");
    // 添字と同じ名前 n のスライダーがあっても、主張でなく数列の定義
    let m = rd6_plot(a, "", "a0,a1,n", &[1.0, 0.0, 2.0, 0.0, 1.0, 0.0]);
    assert!(bits_equal(&m.positions(), &mb.positions()), "{}", m.kind());
    // 一番大きい番号の項について 1 次でない・座標を使う・項が 1 つだけの行は解かない（今までどおり）
    assert!(rd6_error("a_(n+1)^2-a_(n+1)-a_(n)=0", "", &[("a0", 1.0)]).contains("添字"));
    assert!(!rd6_error("y=a_(n+1)-a_(n)", "", &[("a0", 1.0)]).contains("初項"));
    // ほかの行が左辺の形で定義していれば、= 0 の行は定義にならない（その数列の規則は左辺の形の行だけ）
    let m = rd6_plot("a_(n+1)=a_(n)+1", "a_(n+2)-5a_(n+1)+6a_(n)=0", "a0", &[1.0, 0.0]);
    let q = m.positions();
    assert!(q.chunks(3).filter(|q| q[0].is_finite()).all(|q| q[1] == q[0] + 1.0), "{q:?}");
}

/// 同じ行の初項 `z_(n+1) = z_(n)^2 + (x+iy), z_0 = 0`（#127）は、初項・規則・escape(z_0, 100) の 3 行と同じ脱出時間の図
#[test]
fn same_row_start_draws_escape_time() {
    let row = "z_(n+1)=z_(n)^(2)+(x+iy), z_0=0";
    let m = rd6_plot(row, "", "", &[]);
    assert_eq!(m.fractal_info(), [0.0, 100.0, 256.0, 2.0], "{}", m.kind());
    assert!(m.kind().starts_with("脱出時間（z の漸化式・100 回まで・次数 2）"), "{}", m.kind());
    assert!(m.ellipsis_reading().contains("脱出時間の図（100 回）として描きました"), "{}", m.ellipsis_reading());
    // 3 行に分けた形（初項はスライダー z0 = 0）と、画素ごとの回数がビットまで同じ
    let xs: Vec<f64> = (0..41).map(|i| -2.5 + 3.5 * f64::from(i) / 40.0).collect();
    let ys: Vec<f64> = (0..41).map(|i| -1.25 + 2.5 * f64::from(i) / 40.0).collect();
    let (gx, gy): (Vec<f64>, Vec<f64>) = xs.iter().flat_map(|x| ys.iter().map(move |y| (*x, *y))).unzip();
    let one = {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(row, &Default::default()));
        graph_core::fractal::escape_rule_of_line("@escape(z_0,100)", &Default::default()).unwrap()
    };
    let p: graph_core::eval::Params = [("z0".to_string(), num_complex::Complex64::new(0.0, 0.0))].into_iter().collect();
    let three = {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("z_(n+1)=z_(n)^(2)+(x+iy)", &p));
        graph_core::fractal::escape_rule_of_line("@escape(z_0,100)", &p).unwrap()
    };
    let (va, vb) = (graph_core::fractal::escape_values(&one, &gx, &gy, 100, 256.0, 2), graph_core::fractal::escape_values(&three, &gx, &gy, 100, 256.0, 2));
    assert!(bits_equal(&va, &vb));
    assert!(va.iter().any(|v| *v < 0.0) && va.iter().any(|v| *v > 0.0), "中と外がある");
    // 3 行の形の escape の行の図と、GLSL の形が同じ（初項のスライダーの uniform だけが違う）
    let esc = rd6_plot("@escape(z_0,100)", "z_(n+1)=z_(n)^(2)+(x+iy)", "z0", &[0.0, 0.0]);
    assert_eq!(esc.fractal_info(), m.fractal_info());
    // 座標を使う初項（ジュリア集合 #128）は、別の行の座標の初項と GLSL まで同じ
    let julia = rd6_plot("z_(n+1)=z_(n)^(2)+(-0.7+0.27015i), z_0=x+iy", "", "", &[]);
    let julia3 = rd6_plot("@escape(z_0,100)", "z_(n+1)=z_(n)^(2)+(-0.7+0.27015i)\nz_0=x+iy", "", &[]);
    assert!(!julia.fractal_glsl().is_empty(), "{}", julia.kind());
    assert_eq!(julia.fractal_glsl(), julia3.fractal_glsl());
    assert_eq!(julia.fractal_info(), julia3.fractal_info());
}

/// 脱出時間の自動の図（D13）は、ほかの行がその数列を使うとき（画面が fractal_defs で知らせる）・3D 表示・座標を使わない漸化式では出ない
#[test]
fn automatic_escape_only_for_lone_coordinate_recurrences() {
    let rule = "z_(n+1)=z_(n)^(2)+x+i y";
    // 別の行の初項（スライダー z0）でも、規則の行だけなら自動の図
    let m = rd6_plot(rule, "", "z0", &[0.0, 0.0]);
    assert_eq!(m.fractal_info(), [0.0, 100.0, 256.0, 2.0], "{}", m.kind());
    // 脱出時間の行が使う（フラクタルの行だけが使う定義 z）・ほかの行も使う（~z）: 規則の行は何も描かない（今までどおり）
    for marker in ["z", "~z"] {
        graph_core::fractal_defs(marker);
        let m = rd6_plot(rule, "", "z0", &[0.0, 0.0]);
        assert!(m.fractal_info().is_empty(), "{marker}: {}", m.kind());
        assert!(m.positions().is_empty());
    }
    // 座標を使わない漸化式（#132 の形）は今までどおり数列の点
    let m = rd6_plot("z_(n+1)=(abs(Re(z_(n)))+i abs(Im(z_(n))))^(2)+c", "", "z1,c", &[1.0, 0.0, 1.0, 0.0]);
    assert!(m.fractal_info().is_empty());
    assert!(m.kind().contains("数列"), "{}", m.kind());
}

/// 最も高い階について解いていない t の形の常微分方程式（#182・#183）は、解いた形と同じ解曲線
#[test]
fn ode_not_solved_for_the_top_derivative() {
    let ode = |src: &str| rd6_plot(src, "", "mu,delta,gamma,omega", &[1.0, 0.0, 0.2, 0.0, 0.3, 0.0, 1.2, 0.0]);
    let pairs = [
        // ファン・デル・ポール（#182。\ddot x・\dot x は x''・x'）
        ("x''- mu (1-x^(2))x'+x=0", "x''= mu (1-x^(2))x'-x"),
        // ダフィング（#183。右辺に t）
        ("x''+ {delta} x'-x+x^(3)= {gamma} cos ( {omega} t)", "x''= {gamma} cos ( {omega} t)-{delta} x'+x-x^(3)"),
        // 係数のある最高階
        ("2x''+x=0", "x''=-x/2"),
    ];
    for (a, b) in pairs {
        assert_eq!(rd6_error(a, "", &[("mu", 1.0), ("delta", 0.2), ("gamma", 0.3), ("omega", 1.2)]), "", "{a}");
        let (ma, mb) = (ode(a), ode(b));
        assert!(!ma.positions().is_empty(), "{a}: {}", ma.kind());
        // 項の順が違うと、右辺の丸めが最後の桁で違う。画面で見えない差まで同じとする
        let (pa, pb) = (ma.positions(), mb.positions());
        assert_eq!(pa.len(), pb.len(), "{a} と {b} の解曲線の点の数");
        assert!(pa.iter().zip(&pb).all(|(x, y)| x.is_nan() && y.is_nan() || (x - y).abs() < 1e-4), "{a} と {b} の解曲線");
        assert_eq!(ma.kind(), mb.kind());
    }
    // 最も高い階について 1 次でなければ、今の y の形と同じ誤り。未知関数が 2 つの 1 本の式は今の誤り
    assert!(rd6_error("x''^(2)+x=0", "", &[]).contains("解いた形"), "{}", rd6_error("x''^(2)+x=0", "", &[]));
    assert!(rd6_error("x''+y'=0", "", &[]).contains("x' = 式 の形"));
}

// ---- RD7: 極限・評価・定義の記法（latex.ts が ↘・\lim_n・f(a+0)・縦棒の評価・[F]_{x=a}・d(x,y)・dμ・≔・≒ を今の文に書き直す）----

/// 計算エンジンだけで読んだ行の種類の文（パラメータ ps・定義 defs。主張の行なら「成り立つ（真）…」）
fn rd7_kind(src: &str, defs: &str, ps: &[(&str, f64)]) -> String {
    let params: graph_core::eval::Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    let p = graph_core::equation::compile_with(src, &params, &graph_core::equation::Space::standard()).unwrap_or_else(|e| panic!("{src}: {e}"));
    graph_core::expand::kind_label().unwrap_or_else(|| p.kind_label())
}

fn rd7_true(src: &str, defs: &str, ps: &[(&str, f64)]) {
    let k = rd7_kind(src, defs, ps);
    assert!(k.starts_with("成り立つ（真）"), "{src}: {k}");
}

fn rd7_false(src: &str, defs: &str, ps: &[(&str, f64)]) {
    let k = rd7_kind(src, defs, ps);
    assert!(k.starts_with("成り立たない（偽）"), "{src}: {k}");
}

/// ↘・↗（↓・↑ と同じ @lim の向き）と、矢印を略した \lim_n（n → ∞）の主張（#901・#905）
#[test]
fn rd7_arrows_and_bare_limit() {
    // \lim_{x\searrow0}\frac{\sin x}{x}=1, \lim_{x\nearrow0}e^{1/x}=0
    rd7_true("@lim(x,0,1) ((sin x)/(x))=1, @lim(x,0,-1) e^(1/x)=0", "", &[]);
    // 向きを逆にすると e^{1/x} は +∞ に発散する（向きの約束が逆になっていない）
    rd7_false("@lim(x,0,1) e^(1/x)=0", "", &[]);
    // \lim_{x\to\infty}\frac1x = \lim_{x\to+\infty}\frac1x と \lim_n \frac1n = 0
    rd7_true("@lim(x,∞) ((1)/(x))= @lim(x,+∞) ((1)/(x))", "", &[]);
    rd7_true("@lim(n,∞) ((1)/(n))=0", "", &[]);
    // 数列 a_n を定義すれば #905 の後半は真（未定義の a_n は RD3・RD4 の添字の名前の読みを待つ）
    rd7_true("@lim(n,∞) a_(n)= @lim(n,∞) a_(n)", "a_(n)=1/n", &[]);
}

/// 片側の値 f(a+0)・f(a-0)（latex.ts の `(@lim(t,a,±1) f(t))`。#904）
#[test]
fn rd7_one_sided_values() {
    // 床関数の 2 での跳び: f(2+0) − f(2−0) = 1
    rd7_true("( @lim(t,a,1) f(t))-( @lim(t,a,-1) f(t))=1", "f(x)=floor(x)", &[("a", 2.0)]);
    rd7_true("( @lim(t,2,1) f(t))=2, ( @lim(t,2,-1) f(t))=1", "f(x)=floor(x)", &[]);
    rd7_false("( @lim(t,2,-1) f(t))=2", "f(x)=floor(x)", &[]);
    // 符号関数の 0 での跳び（f(+0) − f(−0) = 2）
    rd7_true("( @lim(t,0,1) f(t))-( @lim(t,0,-1) f(t))=2", "f(x)=sign(x)", &[]);
    // #904 の並び（道具が足す f(x) = x・a = 1 の上）
    rd7_true(
        "( @lim(t,a,1) f(t))-( @lim(t,a,-1) f(t))=( @lim(t,a,1) f(t))-( @lim(t,a,-1) f(t))=( @lim(t,a,1) f(t))-( @lim(t,a,-1) f(t))",
        "f(x)=x",
        &[("a", 1.0)],
    );
    // 座標の式の中でも使える: y = x + f(2−0) は y = x + 1 と同じ線
    same("y=x+( @lim(t,2,-1) f(t))", "y=x+1", "f(x)=floor(x)");
}

/// 縦棒の評価 \left.F\right|_a^b（→ @evaldiff）と、下だけの [F]_{x=a}（→ @at）の値（#918・#920）
#[test]
fn rd7_evaluation_bars() {
    // #918: [F]_a^b = F|_a^b = [F]_{x=a}^{x=b}（F(x) = x³、a = 1、b = 2 で 7）
    rd7_true("@evaldiff(F(x),a,b) = @evaldiff(F(x),a,b) = @evaldiff(F(x),a,b,x)", "F(x)=x^3", &[("a", 1.0), ("b", 2.0)]);
    rd7_true("@evaldiff(F(x),a,b)=7", "F(x)=x^3", &[("a", 1.0), ("b", 2.0)]);
    // 下だけの [f(x)]_{x=3} は点での値
    rd7_true("@at(f(x),x,3)=9", "f(x)=x^2", &[]);
    // [d/dx x²]_{x=a} = 2a（a = 1.5）
    rd7_true("@at(@diff(x) x^(2),x,a)=3", "", &[("a", 1.5)]);
}

/// 重積分の d(x,y)・dμ（latex.ts が dx\,dy・dA にする）の値が、dx\,dy と同じ（#915）
#[test]
fn rd7_area_elements() {
    let dxdy = value("@intset((x,y),0<=x<=1,0<=y<=2; {d_x},{d_y})(x y)");
    let da = value("@intset((x,y),0<=x<=1,0<=y<=2; {d_A})(x y)");
    assert!((dxdy - 1.0).abs() < 1e-9, "{dxdy}");
    assert!((da - dxdy).abs() < 1e-12, "{da} と {dxdy}");
    // ≒（latex.ts が ≈ にする）は書いた桁で比べる（#935 の項目）
    rd7_true("pi ≈3.14≈3.14159", "", &[]);
    rd7_false("pi ≈3.15", "", &[]);
}

// ---- RD3: 添字・飾りの付いた名前と \bm（文書 21 の RD3） ----

/// ギリシャ文字 + 数字の添字 `{omega}_0`（latex.ts の \omega_0）は 1 つの名前 omega0。#474 の減衰振動は、値を入れた形と同じ解曲線
#[test]
fn subscripted_greek_names() {
    let a = run_with("y''+2{zeta}{omega}_0y'+{omega}_0^(2)y=0", "", "zeta,omega0", &[0.3, 0.0, 2.0, 0.0]);
    let b = run_with("y''+2{zeta}*2y'+4y=0", "", "zeta", &[0.3, 0.0]);
    same_mesh(&a, &b, "ω₀ = 2 の減衰振動");
    // 決めていなければ、名前 omega0（スライダーを足す誤り）。行 {omega}_0 = 2 はパラメータの定義
    let e = error_of("y={omega}_0x", "");
    assert!(e.contains("'omega0'"), "{e}");
    assert!(error_of("y''+2{zeta}{omega}_0y'+{omega}_0^(2)y=0", "").contains("'zeta'"));
    let p = graph_core::equation::compile("{omega}_0=2").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.kind_label(), "パラメータ");
    // 座標の名前の文字 θ・φ に添字を付けた名前は、座標ではなく別の名前（関数の名前 φ₁(x) も）
    same("y={phi}_1(x)", "y=x^2", "{phi}_1(x)=x^(2)");
    assert!(error_of("y={theta}_0x", "").contains("'theta0'"));
    // ギリシャ文字の名前のベクトルの成分は今までどおり（α = (1, 2, 3) の α₂ = 2）
    same("y={alpha}_2 x", "y=2x", "{alpha}=(1,2,3)");
}

/// 名前 + ギリシャ文字の添字の関数 δ_ε(x)（latex.ts の {delta_varepsilon}。#401）は、書いた式と同じ
#[test]
fn subscripted_function_names() {
    let def = "{delta_varepsilon}(x)=((1)/({varepsilon} sqrt(pi)))e^(-(x/{varepsilon})^(2))";
    let a = run_with("y={delta_varepsilon}(x)", def, "varepsilon", &[0.5, 0.0]);
    let b = run_with("y=((1)/({varepsilon} sqrt(pi)))e^(-(x/{varepsilon})^(2))", "", "varepsilon", &[0.5, 0.0]);
    same_mesh(&a, &b, "δ_ε(x)");
    // 大文字の添字の名前 k_B のスライダー
    let a = run_with("y={k_B}x", "", "k_B", &[2.0, 0.0]);
    let b = run_with("y=2x", "", "", &[]);
    same_mesh(&a, &b, "k_B = 2");
}

/// 閉球 \overline{B}_2(\bm 0) = \{\bm x \in ℝ³ | ‖\bm x‖ ≤ 2\}（#69。latex.ts が名前 {bar_B2} と座標の組にする）は半径 2 の球
#[test]
fn closed_ball_of_bold_coordinates() {
    let src = "{bar_B2}=⦃(x,y,z)∣((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(@norm((x,y,z))<=2)⦄";
    let e = error_of(src, src);
    assert!(e.is_empty(), "{e}");
    let m = run(src, src).unwrap_or_else(|e| panic!("{e}"));
    let p = m.positions();
    assert!(!p.is_empty());
    let r = p.chunks(3).map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()).fold(0.0f32, f32::max);
    assert!((1.9..=2.0 + 1e-3).contains(&r), "半径 {r}");
    // 集合の定義の後ろにカンマで式を並べた行（#369）は、読み取りの誤りでなく行を分ける案内
    let e = error_of("B_1=⦃(x,y,z)∣x<1⦄,{bar_B_infty}((0,0,0),1)", "");
    assert!(e.contains("集合の定義は、1 行に 1 つだけ"), "{e}");
}

// ---- RD9: 種類の判定の誤り（桁落ちで f64 の値が 0 になる式を恒等式と誤る・なぞった線の頂点の近くの孤立した点）----

/// 2D 表示で描いた行の種類と、孤立した点（長さの無い部分）の数（表示範囲 [−d, d]、陰関数の格子 `ires`）
fn rd9_draw(src: &str, d: f64, ires: u32) -> (String, usize) {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let mut m = plot(src, &[-d, d, -d, d, -d, d], 64, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    let mut pos = m.positions();
    pos.extend_from_slice(&[f32::NAN; 3]);
    pos.extend(m.take_extra());
    let v: Vec<&[f32]> = pos.chunks_exact(3).collect();
    let dots = (0..v.len().saturating_sub(1))
        .filter(|&k| v[k][0].is_finite() && v[k] == v[k + 1] && (k == 0 || v[k - 1][0].is_nan()) && v.get(k + 2).is_none_or(|n| n[0].is_nan()))
        .count();
    (m.kind(), dots)
}

/// 10²⁰ + y = 10²⁰ + x² は f64 で両辺がちょうど同じになるが、恒等式ではない（#486・#656・#658）。
/// 文書 22 の RC4 からは、両辺の差を厳密の道でまとめた式で曲線を描く（前は「桁落ちで 0 になり、形を描けません」）。本当の恒等式は今どおり（#925）
#[test]
fn rd9_cancellation_is_not_an_identity() {
    for src in ["10^(20)+(x^(2)+y^(2)-1)=10^(20)", "10^(20)+y=10^(20)+x^(2)", "10^(30)+y=10^(30)+x^(2)"] {
        let (kind, _) = rd9_draw(src, 2.0, 24);
        assert_eq!(kind, "陰関数の曲線", "{src}");
    }
    for src in ["x^2+y^2=x^2+y^2", "sin(x)^2+cos(x)^2=1", "e^x=exp(x)", "(2[x+(y-1)^(2)])=(2(x+(y-1)^(2)))", "sqrt(x)=sqrt(x)", "10^(20)+x=x+10^(20)"] {
        let (kind, _) = rd9_draw(src, 3.0, 24);
        assert!(kind.starts_with("陰関数（恒等式"), "{src}: {kind}");
    }
}

/// 主張の行（RD8）の恒等式の確かめにも同じ確かめ直しが効く: 桁落ちの関係は恒等式から外れ、今の道（陰関数）で描く
/// （文書 22 の RC4 からは、まとめた式 y − x² = 0 の曲線）
#[test]
fn rd9_cancellation_in_claim_rows() {
    // 前は両方を恒等式として塗った
    let (kind, _) = rd9_draw("e^x=exp(x), 10^(20)+y=10^(20)+x^(2)", 3.0, 24);
    assert!(kind.starts_with("陰関数の曲線") && kind.contains("恒等式: e^x = exp(x)") && !kind.contains("桁落ち"), "{kind}");
    // 本当の恒等式の並びは今どおり塗る
    let (kind, _) = rd9_draw("e^x=exp(x), 10^(20)+y=y+10^(20)", 3.0, 24);
    assert!(kind.starts_with("陰関数（恒等式"), "{kind}");
}

/// 2 つの葉が出会う原点（(x² + y²)² = 4xy²。#885）は、なぞった線が通るので孤立した点と数えない。
/// 本当に孤立した点（y² = x²(x − 1) と x² + y² = 0 の原点・(x² + y²)(y − 1) = 0 の原点）は今どおり 1 個
#[test]
fn rd9_dots_on_the_traced_curve() {
    for ires in [24, 40, 64, 128] {
        assert_eq!(rd9_draw("(x^(2)+y^(2))^(2)=4xy^(2)", 3.0, ires).1, 0, "格子 {ires}");
        for src in ["y^2=x^2(x-1)", "x^2+y^2=0", "(x^2+y^2)(y-1)=0"] {
            assert_eq!(rd9_draw(src, 3.0, ires).1, 1, "{src} 格子 {ires}");
        }
    }
}

/// 確かめ直しの時間（1 行 5 ms 以下。release の測り。文書 22 の RC4 からは、桁落ちの判定・厳密の道でまとめる・まとめた式の曲線を作るまで）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測るテスト（node scripts/timing.mjs で流す）")]
fn rd9_recheck_is_fast() {
    for src in ["10^(20)+y=10^(20)+x^(2)", "10^(30)+y=10^(30)+x^(2)", "10^(20)+(x^(2)+y^(2)-1)=10^(20)"] {
        rd9_draw(src, 2.0, 24);
        let mut ms: Vec<f64> = (0..7)
            .map(|_| {
                let t = std::time::Instant::now();
                rd9_draw(src, 2.0, 24);
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        println!("{src}: 中央値 {:.2} ms", ms[3]);
        assert!(ms[3] <= 5.0, "{src}: {:.2} ms", ms[3]);
    }
}

// ---- RD4: 偏微分の添字 f_x・f_{yx}・D_k f、下降階乗 (n)_r（D15）、内部の名前 '#1' の漏れ、未定義の f' の案内 ----

/// 定義 `defs` を入れて、定数の式の値
fn rd4_value(src: &str, defs: &str) -> f64 {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 定義 `defs` を入れて、行の種類（誤りなら Err）と読み方の文
fn rd4_kind(src: &str, defs: &str) -> (Result<String, String>, Vec<String>) {
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    graph_core::ellipsis::take_readings();
    let k = graph_core::equation::compile_with(src, &params, &graph_core::equation::Space::standard()).map(|p| p.kind_label());
    (k, graph_core::ellipsis::take_readings().into_iter().map(|r| r.latex).collect())
}

const RD4_F: &str = "f(x,y)=x^3 y^2";
const RD4_POINTS: [(f64, f64); 5] = [(1.5, -0.7), (0.3, 2.0), (-1.2, 0.8), (2.5, 1.1), (-0.4, -1.9)];

/// f(x, y) = x³y² の f_{yx} = ∂/∂x(∂f/∂y) = 6x²y・f_x = 3x²y²・f_{yy} = 2x³・D_2 f = 2x³y（5 点で 1e-12 以内）
#[test]
fn rd4_partial_subscripts() {
    for (x, y) in RD4_POINTS {
        let at = |e: &str| rd4_value(&format!("@at({e},x,{x},y,{y})"), RD4_F);
        let close = |got: f64, want: f64, what: &str| assert!((got - want).abs() <= 1e-12 * (1.0 + want.abs()), "{what} ({x}, {y}): {got} と {want}");
        close(at("f_(yx)"), 6.0 * x * x * y, "f_yx");
        close(at("f_(y x)"), 6.0 * x * x * y, "f_y x");
        close(at("f_(xy)"), 6.0 * x * x * y, "f_xy");
        close(at("f_(x)"), 3.0 * x * x * y * y, "f_x");
        close(at("f_(yy)"), 2.0 * x * x * x, "f_yy");
        close(at("@pdiff(2) f"), 2.0 * x * x * x * y, "D_2 f");
        close(at("@pdiff(1) f"), 3.0 * x * x * y * y, "D_1 f");
        // D_k f(a, b) は点での値（latex.ts の @at の形）
        close(rd4_value(&format!("@at(@pdiff(1) f,x,{x},y,{y})"), RD4_F), 3.0 * x * x * y * y, "D_1 f(a, b)");
    }
    // 仮引数の名前によらない（D_1 は 1 番目の引数。座標に当てはめる）
    assert_eq!(rd4_value("@at(f_(x),x,2,y,3)", "f(u,v)=u^2 v"), 12.0);
    assert_eq!(rd4_value("@at(@pdiff(2) f,x,2,y,3)", "f(u,v)=u^2 v"), 4.0);
    // 描く行と、明示の形が同じ（f_{yx} は 6x²y の面）
    same("z=f_(yx)", "z=@diff(x) @diff(y) f(x,y)", RD4_F);
    // 読み方の行
    let (k, notes) = rd4_kind("z=f_(yx)", RD4_F);
    assert!(k.is_ok(), "{k:?}");
    assert!(notes.iter().any(|n| n.contains("を偏微分") && n.contains(r"\partial^{2} f") && n.contains(r"\partial x\,\partial y")), "{notes:?}");
    let (_, notes) = rd4_kind("z=@pdiff(1) f", RD4_F);
    assert!(notes.iter().any(|n| n.contains("1 番目の変数")), "{notes:?}");
}

/// 未定義の f の f_x・D_1 f・f'(x) は名前の誤り（画面が「f(x) の定義を追加」・「f のスライダーを追加」を出す。#922・#954・#927）。
/// 未定義の数列の項 a_n は、何を定義すればよいかを言う（#905）
#[test]
fn rd4_undefined_names() {
    for src in ["z=f_(x)", "z=@pdiff(1) f", "y=f'(x)", "y=f'(x)+f''(x)+f^((3))(x)", "y=f^((2))(x)"] {
        assert!(error_of(src, "").starts_with("変数 'f' はここでは使えません"), "{src}: {}", error_of(src, ""));
    }
    assert!(error_of("y=a_(n)", "").contains("a_(…) の添字: a が定義されていません"), "{}", error_of("y=a_(n)", ""));
    // #922 の行は読める（名前の誤りだけ）
    let e = error_of("@diff(x) f = @diff(x) f=f_(x)= @pdiff(1) f , @diff(x) @diff(y) f =f_(yx)= @diff(x) @diff(y) f", "");
    assert!(e.is_empty() || e.starts_with("変数 'f'"), "{e}");
    // 定義を足せば描ける（f(x) = x³ なら f' + f'' + f''' = 3x² + 6x + 6）
    same("y=f'(x)+f''(x)+f^((3))(x)", "y=3x^2+6x+6", "f(x)=x^3");
    // スライダー f は定数（∂f/∂x = 0。∂_x f と同じ）
    let mut params = graph_core::eval::Params::new();
    params.insert("f".into(), num_complex::Complex64::new(2.0, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    assert_eq!(graph_core::equation::eval_constant_with("f_(x)+f", &params).map(|v| v.0), Ok(2.0));
}

/// 壊さないもの: 数列の項 a_n・a_(n+1)、ベクトルの成分、添字の付いた名前の関数 f_1(x)（RD3）、座標の名前のプライム、名前 D_1 の定義（2.2）
#[test]
fn rd4_keeps_other_subscripts() {
    assert_eq!(rd4_value("a_(5)", "a_(n)=n^2"), 25.0);
    same("y=f_1(x)", "y=x^2", "f_1(x)=x^2");
    // a の添字に座標の名前を書くと今どおり数列の誤り（偏微分にしない）
    assert!(error_of("y=a_(x)", "a_(n)=n^2").contains("a の添字に x"), "{}", error_of("y=a_(x)", "a_(n)=n^2"));
    // 名前 D1 をスライダーにしていれば D_1 f は掛け算（D1 · f。2.2）。していなければ偏微分（スライダー f は定数なので 0）
    let mut params = graph_core::eval::Params::new();
    params.insert("D1".into(), num_complex::Complex64::new(3.0, 0.0));
    params.insert("f".into(), num_complex::Complex64::new(2.0, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let e = graph_core::parser::parse("@pdiff(1) f").unwrap();
    let got = graph_core::expand::expand(&e, &params).unwrap();
    let mut vars = Vec::new();
    got.collect_vars(&mut vars);
    assert_eq!(vars, ["D1", "f"], "{got:?}");
    params.remove("D1");
    assert_eq!(graph_core::expand::expand(&e, &params).unwrap(), graph_core::parser::Expr::Num(0.0));
}

/// 下降階乗 (n)_r = n(n−1)⋯(n−r+1)（D15）: (5)_2 = 20・(7)_3 = 210・(4.5)_2 = 15.75・(x)_3 = x(x−1)(x−2)。読み方の行
#[test]
fn rd4_falling_factorial() {
    assert_eq!(value("@falling(5,2)"), 20.0);
    assert_eq!(value("@falling(7,3)"), 210.0);
    assert!((value("@falling(4.5,2)") - 15.75).abs() < 1e-12);
    assert_eq!(value("@falling(6,0)"), 1.0);
    for x in [2.5, -1.25, 0.75, 3.0, 10.5] {
        let got = value(&format!("@falling({x},3)"));
        let want = x * (x - 1.0) * (x - 2.0);
        assert!((got - want).abs() <= 1e-12 * (1.0 + want.abs()), "({x})_3: {got} と {want}");
    }
    let (k, notes) = rd4_kind("y=@falling(x,3)", "");
    assert!(k.is_ok(), "{k:?}");
    assert!(notes.iter().any(|n| n.contains("を下降階乗")), "{notes:?}");
    // #934 の (n)_r = nPr(n, r)（n = 5, r = 2）
    assert_eq!(value("@falling(5,2)"), value("nPr(5,2)"));
}

/// Σ の端が引数の定義（#447 のスターリング数 S(n, k) = (1/k!) Σ_{j=0}^{k} (−1)^{k−j} C(k, j) jⁿ）: 定義の行に内部の名前 '#1' の誤りを出さない
/// （整数の引数でだけ値があるので描かない）。S(5, 2) = 15・S(7, 3) = 301（Wolfram の StirlingS2）、S(x, 2) = (2^x − 2)/2 は描ける
#[test]
fn rd4_sum_bound_argument() {
    let s = "S(n,k)=((1)/(k!)) @sum(j,0,k) (-1)^(k-j) nCr(k,j) j^(n)";
    let (k, _) = rd4_kind(s, s);
    let k = k.unwrap_or_else(|e| panic!("{e}"));
    assert!(!k.contains('#'), "{k}");
    assert!(graph_core::expand::def_line_label().is_some_and(|l| l.contains("整数の引数")), "{:?}", graph_core::expand::def_line_label());
    assert!((rd4_value("S(5,2)", s) - 15.0).abs() < 1e-12);
    assert!((rd4_value("S(7,3)", s) - 301.0).abs() < 1e-12 * 301.0);
    assert!((rd4_value("S(5,2)", s) - value("stirling(5,2)")).abs() < 1e-12);
    for x in [0.5, 1.5, 2.25, 3.0] {
        let want = (2f64.powf(x) - 2.0) / 2.0;
        let got = rd4_value(&format!("S({x},2)"), s);
        assert!((got - want).abs() <= 1e-12 * (1.0 + want.abs()), "S({x}, 2): {got} と {want}");
    }
    let (k, _) = rd4_kind("y=S(x,2)", s);
    assert!(k.is_ok(), "{k:?}");
    // 1 つの引数の g(n) = Σ_{j=1}^{n} j も同じ（前は '#0'）
    let g = "g(n)=@sum(j,1,n) j";
    let (k, _) = rd4_kind(g, g);
    assert!(k.is_ok(), "{k:?}");
    assert_eq!(rd4_value("g(10)", g), 55.0);
    // 座標を Σ の端にした呼び出しは、階段のグラフ（bg1。前は誤り）
    let (k, _) = rd4_kind("y=g(x)", g);
    assert!(k.is_ok(), "{k:?}");
}

/// #934 の主張の行 nCr(n, r) = C_n^r, nPr(n, r) = A_n^r = (n)_r, …（等式 6 本）: n, r を決めていなければ名前の誤り
/// （前は「等式が多すぎます」で、スライダーを足すボタンが出なかった）、スライダーにすれば「成り立つ（真）」
#[test]
fn rd4_permutation_claim() {
    let row = "nCr(n,r) = nCr(n,r) =C_(n)^(r), nPr(n,r) =A_(n)^(r)= @falling(n,r) , nCr((n)+(r)-1,r) = nCr(n+r-1,r)";
    let space = graph_core::equation::Space::standard();
    let mut params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let e = graph_core::equation::compile_with(row, &params, &space).err().unwrap_or_default();
    assert!(e.starts_with("変数 'n' はここでは使えません"), "{e}");
    for (n, r) in [(5.0, 2.0), (7.0, 3.0), (4.0, 4.0)] {
        params.insert("n".into(), num_complex::Complex64::new(n, 0.0));
        params.insert("r".into(), num_complex::Complex64::new(r, 0.0));
        let k = graph_core::equation::compile_with(row, &params, &space).map(|_| graph_core::expand::kind_label().unwrap_or_default());
        assert!(k.as_deref().is_ok_and(|k| k.starts_with("成り立つ（真）")), "n = {n}, r = {r}: {k:?}");
    }
    // 偽の並びは偽（(n)_r は上昇階乗ではない）
    let k = graph_core::equation::compile_with("nPr(n,r) = pochhammer(n,r)", &params, &space).map(|_| graph_core::expand::kind_label().unwrap_or_default());
    assert!(k.as_deref().is_ok_and(|k| k.contains("成り立たない")), "{k:?}");
}

// ---- RD11: 定数のベクトル場・積分だけの行・ラプラス変換の (s)・先置きの積分・newton(式, z)（文書 21 の RD11。D10・D11）----

/// 表示（flat: 2D か 3D）とパラメータで描く（定義の一覧には、画面と同じく行そのものも入れる）
fn rd11_plot(src: &str, defs: &str, flat: bool, ps: &[(&str, f64)]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(&if defs.is_empty() { src.to_string() } else { format!("{defs}\n{src}") });
    let names: Vec<&str> = ps.iter().map(|(n, _)| *n).collect();
    let values: Vec<f64> = ps.iter().flat_map(|(_, v)| [*v, 0.0]).collect();
    plot(src, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// ∇× を座標を使う場に掛けた行は、値が定数の組 (0, 0, 2) でもベクトル場（#197。前は「点」）。∇ も同じ。
/// ベクトル場の定義の行 F(x, y, z) = (1, 0, 0) も。座標を使わない組・点での値は今どおり点
#[test]
fn rd11_constant_vector_fields() {
    for flat in [false, true] {
        for (src, defs) in [("@rot (-y,x,0)", ""), ("@grad (x+2y-z)", ""), ("@rot F", "F(x,y,z)=(-y,x,0)"), ("F(x,y,z)=(1,0,0)", "")] {
            let m = rd11_plot(src, defs, flat, &[]);
            // 定義の行は「F の定義（ベクトル場）」
            assert!(m.kind().starts_with("ベクトル場") || m.kind() == "F の定義（ベクトル場）", "{src} flat={flat}: {}", m.kind());
            assert!(!m.positions().is_empty(), "{src} flat={flat}: 矢印が無い");
        }
        // 座標を使う場はもとからベクトル場
        assert!(rd11_plot("@rot (-yz,x,0)", "", flat, &[]).kind().starts_with("ベクトル場"));
    }
    for src in ["(0,0,2)", "(1,2)", "@at(@rot (-y,x,0),x,1,y,2,z,3)"] {
        let k = rd11_plot(src, "", false, &[]).kind();
        assert!(!k.starts_with("ベクトル場"), "{src}: {k}");
    }
}

/// 先に dφ を書いた積分の中身は右の全部（D10。latex.ts が ∫_0^{2π} dφ ∫_0^π sin θ dθ ∫_0^R r² φ dr を下の文に書き直す）:
/// 中身が φ によっても値は 4π²R³/3（R = 1 で 13.15947253478581。Wolfram で確かめた）。後ろに d を並べた明示の形と同じ
#[test]
fn rd11_leading_differential_takes_everything_right() {
    let want = 4.0 * std::f64::consts::PI.powi(2) / 3.0;
    assert!((want - 13.15947253478581).abs() < 1e-12);
    let a = value("@int(phi,0,2 pi)(@int(theta,0,pi)(sin theta) @int(r,0,1)(r^(2) phi))");
    let b = value("@int(phi,0,2 pi)(@int(theta,0,pi)(@int(r,0,1)(r^(2) phi sin theta)))");
    assert!((a - want).abs() < 1e-9, "{a}");
    assert!((b - want).abs() < 1e-9, "{b}");
    // 前の文（右の積分 1 つだけを括弧で包む）も、計算エンジンが続けて書いた積を積分の中身に入れるので値は同じだった（文の形をそろえた）
    let old = value("@int(phi,0,2 pi)(@int(theta,0,pi)(sin theta)) @int(r,0,1)(r^(2) phi)");
    assert!((old - want).abs() < 1e-9, "{old}");
}

/// \mathcal{L}\{f\}(s) の後ろの括弧は「s での値」（latex.ts が @at(@laplace(t)(f),x,s) にする。#399）。
/// L{t²}(2) = 2/2³ = 1/4、L{sin t}(1) = 1/2。#399 の主張 L{f}(s) = ∫_0^∞ f(t)e^{−st} dt は真
#[test]
fn rd11_laplace_value_at_s() {
    assert!((value("@at(@laplace(t)(t^(2)),x,2)") - 0.25).abs() < 1e-12);
    assert!((value("@at(@laplace(t)( sin t),x,1)") - 0.5).abs() < 1e-12);
    for s in [1.0, 2.0, 0.5] {
        rd7_true("@at(@laplace(t)(f),x,s)= @int(t,0,∞)(f(t)e^(-st))", "f(x)=x", &[("s", s)]);
        rd7_true("@at(@laplace(t)(f),x,s)= @int(t,0,∞)(f(t)e^(-st))", "f(x)=x^2+1", &[("s", s)]);
    }
    rd7_false("@at(@laplace(t)(t),x,2)=1", "", &[]);
}

/// newton(z^3 - 1, z)（1 つ目が式・2 つ目が変数。#131）は、f(z) = z^3 − 1 と newton(f, 50) と同じ図（根の点・説明の回数）。
/// 3 つ目に回数・4 つ目に緩和係数。関数の名前の形は今どおり
#[test]
fn rd11_newton_written_expression() {
    let written = rd11_plot("@newton (z^(3)-1,z)", "", true, &[]);
    let named = rd11_plot("@newton (f,50)", "f(z)=z^3-1", true, &[]);
    assert_eq!(written.kind(), "ニュートン法（z^(3)-1 = 0・50 回まで・根 3 個）");
    assert_eq!(named.kind(), "ニュートン法（f(z) = 0・50 回まで・根 3 個）");
    assert!(bits_equal(&written.positions(), &named.positions()));
    let k = rd11_plot("@newton (w^(2)+1,w,20,0.5)", "", true, &[]).kind();
    assert!(k.starts_with("ニュートン法（w^(2)+1 = 0・20 回まで・a = 0.5"), "{k}");
    // 座標を使う式は誤り（式の文字に (z) を付けない）
    assert_eq!(error_of("@newton (z^(3)-x,z)", ""), "ニュートン法の z^(3)-x に座標 x・y は使えません（z とスライダーだけの式にしてください）");
    // 2 つ目が変数でない・式が変数を使わない形は、今どおりの案内
    for src in ["@newton (z^(3)-1,50)", "@newton (z^(3)-1,w)"] {
        let e = error_of(src, "");
        assert!(e.starts_with("ニュートン法は newton(f, 50)"), "{src}: {e}");
    }
}

/// 積分で始まる値だけの行は、高さがその値の平面を描かない（D11。種類「積分の値」。画面が「∫ 積分を描く」の図を出して始める）。
/// 値・使うスライダーは今どおり。積分で始まらない定数の行・x を使う積分は今どおり
#[test]
fn rd11_integral_value_rows_draw_no_plane() {
    for flat in [false, true] {
        for (src, v) in [("@int(x,0,pi)(sin (x))", 2.0), ("@intset((x,y),x^(2)+y^(2)<=1; {d_x},{d_y})((2-x^(2)-y^(2)))", 1.5 * std::f64::consts::PI)] {
            let m = rd11_plot(src, "", flat, &[]);
            assert_eq!(m.kind(), "積分の値", "{src} flat={flat}");
            assert!(m.positions().is_empty(), "{src} flat={flat}");
            let vals = m.values();
            assert!((vals[5] - v).abs() < 1e-6, "{src}: {vals:?}");
        }
        let m = rd11_plot("@int(x,0,a)(x)", "", flat, &[("a", 3.0)]);
        assert_eq!(m.kind(), "積分の値");
        assert!((m.values()[5] - 4.5).abs() < 1e-9);
        assert!(m.used_params().split(',').any(|n| n == "a"), "{}", m.used_params());
    }
    // 積分で始まらない定数の行は今どおり（3D は平面）
    let m = rd11_plot("2+@int(x,0,pi)(sin (x))", "", false, &[]);
    assert_ne!(m.kind(), "積分の値");
    assert!(!m.positions().is_empty());
    // x を使う積分（累積関数）も今どおり
    assert_ne!(rd11_plot("@int(t,0,x)(t)", "", false, &[]).kind(), "積分の値");
    // 印は行ごと: 積分の行の次に描いた極限の行（行を読む道が違う）は、今どおり値の平面
    rd11_plot("@int(x,0,pi)(sin (x))", "", false, &[]);
    assert!(!rd11_plot("@lim(x,1) 2x", "", false, &[]).positions().is_empty());
}

// ---- RD12: 論理の行（D12）。番号は真理値表を手で確かめた値 ----

/// 458: `minterms(x1 ∧ ¬x2 ∨ x3)`。変数は名前の順 x1, x2, x3（x1 が最上位の桁）。
/// 真になるのは x3 = 1（001・011・101・111 = 1, 3, 5, 7）と x1 = 1 かつ x2 = 0（100・101 = 4, 5）で、合わせて 1, 3, 4, 5, 7
#[test]
fn rd12_minterms_of_formula() {
    use graph_core::exact::bool_notation::{kind_label, parse_line};
    let line = parse_line("@minterms (x_1∧¬x_2∨x_3)").unwrap();
    assert_eq!(line.vars, ["x1", "x2", "x3"]);
    assert_eq!(line.on, [1, 3, 4, 5, 7]);
    assert!(line.of_formula);
    let (label, name) = kind_label("@minterms (x_1∧¬x_2∨x_3)").unwrap();
    assert!(label.starts_with("最小項の番号 Σm(1, 3, 4, 5, 7)"), "{label}");
    assert_eq!(name, None);
    // 文字で打っても同じ（積が和より強い）
    let line = parse_line("@minterms(x_1*conj(x_2)+x_3)");
    assert_eq!(line.map(|l| l.on).ok(), Some(vec![1, 3, 4, 5, 7]));
    // 番号の並びは今までどおり（式ではない）。変数の順が無ければ A, B, … と読む
    assert!(!parse_line("@minterms(1,3)").unwrap().of_formula);
}

/// 6: `\sum m(0,1,2,5,8,9,10)` は変数の名前が無くても 4 変数 A, B, C, D（10 = 1010 まで入る最小の桁数）。
/// 最小積和形は B'C' + B'D' + A'C'D（0, 1, 8, 9 = B'C'、0, 2, 8, 10 = B'D'、1, 5 = A'C'D）
#[test]
fn rd12_sum_m_without_header() {
    use graph_core::exact::bool_notation::parse_line;
    let line = parse_line("@minterms(0,1,2,5,8,9,10)").unwrap();
    assert_eq!(line.vars, ["A", "B", "C", "D"]);
    assert_eq!(line.on, [0, 1, 2, 5, 8, 9, 10]);
    // 最大項: ΠM(0, 2) は 2 変数で 0, 2 だけが偽 = 真は 1, 3
    let line = parse_line("@maxterms(0,2)").unwrap();
    assert_eq!(line.vars, ["A", "B"]);
    assert_eq!(line.on, [1, 3]);
    // ドントケア付き: 番号 7 まで = 3 変数
    let line = parse_line("@minterms(1,3)+@dontcare(7)").unwrap();
    assert_eq!(line.vars, ["A", "B", "C"]);
    assert_eq!((line.on, line.dc), (vec![1, 3], vec![7]));
    // 左辺があればその順（今までどおり）。名前のある変数と番号を混ぜるのは今までどおり誤り
    assert_eq!(parse_line("F(P,Q)=@minterms(3)").unwrap().vars, ["P", "Q"]);
    assert!(parse_line("@minterms(1)+A").is_err());
    // 描く道: 読めて、種類は論理式
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    assert!(graph_core::equation::compile("@boolean(@minterms(0,1,2,5,8,9,10))").is_ok());
    assert!(graph_core::expand::kind_label().unwrap_or_default().starts_with("論理式（変数 A, B, C, D）"));
}
