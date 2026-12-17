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
