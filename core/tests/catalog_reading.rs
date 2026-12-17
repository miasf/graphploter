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
        assert!(bits_equal(&ma.positions(), &mb.positions()), "{a} と {b} の解曲線");
        assert_eq!(ma.kind(), mb.kind());
    }
    // 最も高い階について 1 次でなければ、今の y の形と同じ誤り。未知関数が 2 つの 1 本の式は今の誤り
    assert!(rd6_error("x''^(2)+x=0", "", &[]).contains("解いた形"), "{}", rd6_error("x''^(2)+x=0", "", &[]));
    assert!(rd6_error("x''+y'=0", "", &[]).contains("x' = 式 の形"));
}
