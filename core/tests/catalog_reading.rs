//! 式・概念集の読み取り（文書 21。`docs/plan-catalog-reading.md`）。latex.ts が書き直した計算エンジンの文が、
//! 書き直した明示の形と同じ答え（メッシュがビットまで同じ・同じ値）になること。LaTeX → 文は `web/src/lib/latexCatalog.test.ts`
//!
//! RD1: 関数の名前。sech・csch・coth とその逆関数（読むときに 1/cosh x・arcosh(1/x) に書き換える）、
//! ISO・仏・露の長い別名（arsinh・argsh・cosec など。文字で打っても読む。D4）、lb x = log₂ x（D5）、知らない名前 {名前}（D3）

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
