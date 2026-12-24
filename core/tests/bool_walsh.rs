//! ブール関数のスペクトル・雑音安定性・多重線形の拡張（文書 32 の BA4）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Role, Scene};
use sets::Sets;
use view::{points, Sheet};

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

/// 新しい行・保存した行のどちらでも、この値（NaN は値なし）
#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let kind = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        let v = c.mesh(&row).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{kind}）"));
        assert!((got - want).abs() < 1e-9 || got.is_nan() && want.is_nan(), "{text} = {got}（答え {want}）");
    }
}

#[track_caller]
fn truth(text: &str, want: bool) {
    let (c, row) = rows(text, true);
    let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{text}: {k}");
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

/// 厳密値の LaTeX
#[track_caller]
fn exact(text: &str, want: &str) {
    let parts: Vec<&str> = text.split(" ; ").collect();
    let params = graph_core::eval::Params::new();
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse(&parts.join("\n"), &params));
    assert_eq!(graph_core::exact::evaluate(parts[parts.len() - 1], &params).latex, want, "{text}");
}

/// z = … の行の、点 (x, y) での値
#[track_caller]
fn surface(text: &str, at: &[(f64, f64, f64)]) {
    let parts: Vec<&str> = text.split(" ; ").collect();
    let mut s = Sheet::new(&parts);
    for p in &parts {
        if let Some((n, v)) = p.split_once('=').and_then(|(n, v)| Some((n, v.parse::<f64>().ok()?))) {
            s = s.param(n, v);
        }
    }
    let look = s.read(parts.len() - 1).unwrap_or_else(|e| panic!("{text}: {e}"));
    let graph_core::equation::Plot::Explicit { axis: 2, prog, .. } = look.plot else { panic!("{text}: z = f(x, y) でない（{}）", look.kind) };
    for (x, y, want) in at {
        let mut out = [0.0];
        prog.eval_batch_real(&[&[*x], &[*y]], &mut out);
        assert!((out[0] - want).abs() < 1e-12, "{text}: ({x}, {y}) で {}（答え {want}）", out[0]);
    }
}

const F: &str = "f(x,y,z)=(x∧¬y)∨z";
const MAJ: &str = "m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x)";

// ---------------------------------------------------------------------------
// 係数
// ---------------------------------------------------------------------------

/// 後ろの括弧の外の累乗は、係数に掛かる（前は「ベクトルのべき」の誤り）
#[test]
fn powers_of_coefficients() {
    value(&format!("{F} ; {{walsh}}(f)(0,0,1)^(2)"), 9.0 / 16.0);
    value(&format!("{F} ; 1-{{walsh}}(f)(0,0,1)^2"), 7.0 / 16.0);
    value(&format!("{F} ; @sumset(s; s∈⦃0,1⦄^(3)) {{walsh}}(f)(s)^(2)"), 1.0);
    // 影響度との関係: Inf_i = Σ_{S∋i} c²。f は 1/4, 1/4, 3/4、多数決はどれも 1/2
    for (i, want) in [(1, 0.25), (2, 0.25), (3, 0.75)] {
        value(&format!("{F} ; @sumset(s; s∈⦃0,1⦄^(3)) s_{i} {{walsh}}(f)(s)^(2)"), want);
        value(&format!("{MAJ} ; @sumset(s; s∈⦃0,1⦄^(3)) s_{i} {{walsh}}(m)(s)^(2)"), 0.5);
    }
    truth(&format!("{F} ; {{walsh}}(f)(0,0,1)^2=9/16"), true);
    truth(&format!("{F} ; {{walsh}}(f)(0,0,1)^2=3/4"), false);
    truth(&format!("{F} ; {{walsh}}(f)(1,1,0)={{walsh}}(f)(1,0,1)"), true);
    truth(&format!("{F} ; {{walsh}}(f)(1,1,0)={{walsh}}(f)(0,1,1)"), false);
}

/// 名前を付けた係数の関数・式をそのまま渡した係数・引数の名前
#[test]
fn named_coefficients() {
    value(&format!("{F} ; W={{walsh}}(f) ; W(0,0,1)"), 0.75);
    value(&format!("{F} ; W={{walsh}}(f) ; W(0,0,1)^2"), 9.0 / 16.0);
    value(&format!("{F} ; W(a,b,c)={{walsh}}(f) ; W(0,1,1)"), -0.25);
    // x∧y の係数は 1/2, 1/2, 1/2, −1/2
    value("{walsh}(x∧y)(1,1)", -0.5);
    value("{walsh}(x∧y)(0,1)", 0.5);
    // 式の変数は座標の順: y∧¬x は 01 だけ 1。S = x の係数は (1 − 1·(−1) + …)/4: 並び +1, −1, +1, +1 と模様 +1, +1, −1, −1 で −1/2
    value("{walsh}(y∧¬x)(1,0)", -0.5);
    value("{walsh}(y∧¬x)(0,1)", 0.5);
    // 定義の関数の引数の順は、左辺の順
    value("g(b,a)=a∧¬b ; {walsh}(g)(1,0)", -0.5);
    // 定数 1 の係数は、組が空のときだけ −1
    value("g(x,y)=x∨¬x ; {walsh}(g)(0,0)", -1.0);
    value("g(x,y)=x∨¬x ; {walsh}(g)(1,0)", 0.0);
    error("{walsh}(h)", "定義されていません");
    error("f(x,y)=x+y ; {walsh}(f)", "0・1 の関数ではありません");
}

/// 組を 1 つの文字で受ける、教科書の定義。成分を並べて呼んでも、組で呼んでも同じ
#[test]
fn definitions_with_one_letter() {
    let dot = "w(s)=2^(-3) @sumset(x; x∈⦃0,1⦄^(3)) (-1)^(f(x)+s*x)";
    let sum = "w(s)=2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) (-1)^(f(v)+ @sum(i,1,3) s_(i)v_(i))";
    let one = "w(s)=2^(-3) @sumset(w; w∈⦃0,1⦄^(3)) (-1)^(f(w)+s_1w_1+s_2w_2+s_3w_3)";
    for def in [dot, sum, one] {
        for (s, want) in [("0,0,0", -0.25), ("0,0,1", 0.75), ("0,1,1", -0.25), ("1,1,1", 0.25)] {
            value(&format!("{F} ; {def} ; w({s})"), want);
            value(&format!("{F} ; {def} ; w(({s}))"), want);
        }
    }
    value(&format!("{F} ; {dot} ; @sumset(s; s∈⦃0,1⦄^(3)) w(s)^(2)"), 1.0);
    truth(&format!("{F} ; {dot} ; @forall(s∈⦃0,1⦄^(3)) w(s)={{walsh}}(f)(s)"), true);
    truth(&format!("{F} ; {dot} ; @forall(s∈⦃0,1⦄^(3)) w(s)={{walsh}}(f)(s)^2"), false);
    // 引数が数のままの関数は開かない
    value("g(r)= @sumset(v; v∈⦃0,1⦄^(2)) r^(v_1+v_2) ; g(0.5)", 2.25);
}

// ---------------------------------------------------------------------------
// 多重線形の拡張
// ---------------------------------------------------------------------------

#[test]
fn extensions() {
    // x∨y は x + y − xy、x⊕y は x + y − 2xy、x∧¬y は x − xy
    surface("f(x,y)=x∨y ; z={mle}(f)", &[(0.5, 0.5, 0.75), (0.2, 0.5, 0.6), (1.0, 0.3, 1.0), (0.0, 0.0, 0.0)]);
    surface("f(x,y)=x⊕y ; z={mle}(f)", &[(0.5, 0.5, 0.5), (0.2, 0.5, 0.5), (1.0, 0.25, 0.75), (0.25, 0.25, 0.375)]);
    surface("z={mle}(x⊕y)", &[(1.0, 0.25, 0.75), (0.25, 0.25, 0.375)]);
    surface("f(x,y)=x∧¬y ; z={mle}(f)", &[(0.5, 0.25, 0.375)]);
    // 引数の名前が座標でない関数も、座標に当てはめる
    surface("f(p,q)=p∧¬q ; z={mle}(f)", &[(0.5, 0.25, 0.375)]);
    surface("f(x,y)=x∨y ; z=2{mle}(f)+1", &[(0.5, 0.5, 2.5)]);
    surface("f(x,y)=x∨y ; g(x,y)=x∧y ; z={mle}(f)-{mle}(g)", &[(0.5, 0.25, 0.5)]);
    // 1 変数だけの関数は横だけで決まる
    surface("f(x)=¬x ; z={mle}(f)", &[(0.25, 5.0, 0.75)]);
    let g = format!("{F} ; g(x,y,z)={{mle}}(f)");
    // x(1−y) + z − x(1−y)z: 中心は 1/4 + 1/2 − 1/8
    value(&format!("{g} ; g(1/2,1/2,1/2)"), 0.625);
    value(&format!("{g} ; g(0.5,0,0.25)"), 0.625);
    value(&format!("{F} ; {{mle}}(f)(0.5,0.5,0.5)"), 0.625);
}

/// 同じ入力が 2 回出る式でも、∧ を積に替えただけのものにしない
#[test]
fn repeated_inputs() {
    value("f(x)=x∧x ; g(x)={mle}(f) ; g(0.3)", 0.3);
    truth("f(x)=x∧x ; g(x)={mle}(f) ; g(0.3)=0.09", false);
    truth("f(x)=x∧x ; g(x)={mle}(f) ; g(0.3)=0.3", true);
    value("f(x)=x∨¬x ; {mle}(f)(0.3)", 1.0);
    value("f(x)=x∧¬x ; {mle}(f)(0.3)", 0.0);
    // (x∧y)∨(x∧¬y) = x
    value("f(x,y)=(x∧y)∨(x∧¬y) ; {mle}(f)(0.3,0.8)", 0.3);
    value("f(x,y)=(x⊕y)⊕y ; {mle}(f)(0.3,0.8)", 0.3);
    // 独立な入力の確率を、全部の組の重みで足したもの
    truth("f(x,y)=x∨y ; {mle}(f)(0.3,0.8)=0.3*0.2+0.7*0.8+0.3*0.8", true);
    truth("f(x,y)=x∨y ; {mle}(f)(0.3,0.8)=0.3+0.8", false);
}

/// 左辺の引数の順・名前。`g(y,x)=mle(f)` は f の式の x, y に合わせる（∂f/∂x の定義と同じ）
#[test]
fn argument_orders() {
    let f = "f(x,y)=x∧¬y";
    value(&format!("{f} ; g(x,y)={{mle}}(f) ; g(1,0)"), 1.0);
    value(&format!("{f} ; g(y,x)={{mle}}(f) ; g(0,1)"), 1.0);
    value(&format!("{f} ; g(y,x)={{mle}}(f) ; g(1,0)"), 0.0);
    value(&format!("{f} ; g(p,q)={{mle}}(f) ; g(1,0)"), 1.0);
    value(&format!("{f} ; g={{mle}}(f) ; g(1,0)"), 1.0);
    value(&format!("{f} ; g(x,y)=2{{mle}}(f) ; g(1,0)"), 2.0);
    value(&format!("{f} ; g(p,q)={{mle}}(p∧¬q) ; g(1,0.25)"), 0.75);
    error(&format!("{f} ; g(y,x)=2{{mle}}(f) ; g(1,0)"), "引数を");
    error(&format!("{f} ; g(x)={{mle}}(f) ; g(1)"), "関数");
    error("f(x,y)=x*y+x ; z={mle}(f)", "0・1 の関数ではありません");
    error("f=(1,2) ; z={mle}(f)", "関数ではありません");
}

/// 教科書の定義 Σ_b f(b) Π x_i^{b_i}(1−x_i)^{1−b_i} と同じ
#[test]
fn definitions_of_the_extension() {
    let g = "g(p)= @sumset(b; b∈⦃0,1⦄^(2)) f(b) @prod(i,1,2) p_(i)^(b_(i))(1-p_(i))^(1-b_(i))";
    value(&format!("f(x,y)=x⊕y ; {g} ; g((0.5,0.25))"), 0.5);
    value(&format!("f(x,y)=x∨y ; {g} ; g(0.5,0.25)"), 0.625);
    truth(&format!("f(x,y)=x∨y ; {g} ; g(0.5,0.25)={{mle}}(f)(0.5,0.25)"), true);
    truth(&format!("f(x,y)=x∨y ; {g} ; g(0.5,0.25)={{mle}}(f)(0.25,0.75)"), false);
    let h = "h(x,y)= @sumset(b; b∈⦃0,1⦄^(2)) f(b)x^(b_1)(1-x)^(1-b_1)y^(b_2)(1-y)^(1-b_2)";
    value(&format!("f(x,y)=x∨y ; {h} ; h(0.5,0.25)"), 0.625);
}

/// 拡張の偏微分は f|ₓ₌₁ − f|ₓ₌₀ の期待値で、差分の XOR の拡張とは違う（+1 と −1 が打ち消す）
#[test]
fn derivatives_are_not_xor() {
    let f = "f(x,y)=x⊕y";
    // ∂(x + y − 2xy)/∂x = 1 − 2y
    surface(&format!("{f} ; g(x,y)={{mle}}(f) ; z= @diff(x) g(x,y)"), &[(0.5, 0.5, 0.0), (0.2, 0.0, 1.0), (0.2, 1.0, -1.0)]);
    surface(&format!("{f} ; z= @diff(x) {{mle}}(f)"), &[(0.5, 0.5, 0.0), (0.2, 1.0, -1.0)]);
    // D_x f はいつも 1
    surface(&format!("{f} ; z={{mle}}( @diff(x) f)"), &[(0.5, 0.5, 1.0), (0.2, 1.0, 1.0)]);
    // 単調な x∨y では同じ 1 − y
    surface("f(x,y)=x∨y ; z= @diff(x) {mle}(f)", &[(0.5, 0.25, 0.75)]);
    surface("f(x,y)=x∨y ; z={mle}( @diff(x) f)", &[(0.5, 0.25, 0.75)]);
}

// ---------------------------------------------------------------------------
// 雑音安定性
// ---------------------------------------------------------------------------

#[test]
fn stability() {
    value(&format!("{F} ; {{Stab}}_(((1)/(2)))(f)"), 59.0 / 128.0);
    value(&format!("{MAJ} ; {{Stab}}_(0.5)(m)"), 13.0 / 32.0);
    value("g(x,y,z)=x⊕y⊕z ; {Stab}_(0.5)(g)", 0.125);
    // ρ = 1 は 1、ρ = 0 は平均の 2 乗（f は (−1/4)²）、ρ = −1 は偶数次 − 奇数次
    value(&format!("{F} ; {{Stab}}_1(f)"), 1.0);
    value(&format!("{F} ; {{Stab}}_0(f)"), 1.0 / 16.0);
    value(&format!("{F} ; {{Stab}}_(-1)(f)"), 0.25 - 0.75);
    value(&format!("rho=0.5 ; {F} ; {{Stab_rho}}(f)"), 59.0 / 128.0);
    value("{Stab}_(0.5)(x⊕y)", 0.25);
    // 添字が無ければ ρ の関数
    value(&format!("{F} ; {{Stab}}(f)(0.5)"), 59.0 / 128.0);
    value(&format!("{F} ; S={{Stab}}(f) ; S(0.5)"), 59.0 / 128.0);
    value(&format!("{F} ; S(r)={{Stab}}_(r)(f) ; S(0.5)"), 59.0 / 128.0);
    value(&format!("{F} ; S(r)={{Stab}}(f) ; S(0.5)"), 59.0 / 128.0);
    truth(&format!("{F} ; {{Stab}}_(0.5)(f)=59/128"), true);
    truth(&format!("{F} ; {{Stab}}_(0.5)(f)=13/32"), false);
    truth(&format!("{MAJ} ; {{Stab}}_(0.5)(m)=0.5"), false);
    error("f(x,y)=x+y ; {Stab}_(0.5)(f)", "0・1 の関数ではありません");
    error("f(x,y)=x∧y ; {Stab}_(0.5)(f,f)", "Stab_ρ(f)");
}

/// 定義: x と、各成分を確率 (1−ρ)/2 で反転した y の、(−1)^{f(x)}(−1)^{f(y)} の平均
#[test]
fn definitions_of_stability() {
    // y = v ⊕ u と書く形・w と書く形・場合の数だけで書く形。ρ = 1/2 なら反転は 1/4
    let flips = "2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) @sumset(u; u∈⦃0,1⦄^(3)) (-1)^(f(v)+f(v⊕u))(3/4)^(3-u_1-u_2-u_3)(1/4)^(u_1+u_2+u_3)";
    let pairs = "2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) @sumset(w; w∈⦃0,1⦄^(3)) (-1)^(f(v))(-1)^(f(w)) @prod(i,1,3) (3/4)^(1-(v_(i)⊕w_(i)))(1/4)^(v_(i)⊕w_(i))";
    let first = "2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) @sumset(w; w∈⦃0,1⦄^(3)) (-1)^(f(v)+f(w))(3/4)^(3-(v_1⊕w_1)-(v_2⊕w_2)-(v_3⊕w_3))(1/4)^((v_1⊕w_1)+(v_2⊕w_2)+(v_3⊕w_3))";
    let squares = "@sumset(s; s∈⦃0,1⦄^(3)) (1/2)^(s_1+s_2+s_3) {walsh}(f)(s)^(2)";
    for def in [flips, pairs, first, squares] {
        value(&format!("{F} ; {def}"), 59.0 / 128.0);
        value(&format!("f(x,y,z)=(x∧y)∨(y∧z)∨(z∧x) ; {def}"), 13.0 / 32.0);
    }
}

/// 短い名前の答えも、定義の行と同じ分数で出る
#[test]
fn exact_values() {
    let g = "g(p)= @sumset(b; b∈⦃0,1⦄^(2)) f(b) @prod(i,1,2) p_(i)^(b_(i))(1-p_(i))^(1-b_(i))";
    exact(&format!("f(x,y)=x∨y ; {g} ; g(1/2,1/3)"), r"\frac{2}{3}");
    let pairs = "2^(-2) @sumset(v; v∈⦃0,1⦄^(2)) @sumset(w; w∈⦃0,1⦄^(2)) (-1)^(f(v)+f(w)) @prod(i,1,2) (2/3)^(1-(v_(i)⊕w_(i)))(1/3)^(v_(i)⊕w_(i))";
    exact(&format!("f(x,y)=x∧y ; {pairs}"), r"\frac{4}{9}");
    exact(&format!("{F} ; {{Stab}}_(((1)/(2)))(f)"), r"\frac{59}{128}");
    exact(&format!("{F} ; {{walsh}}(f)(0,0,1)"), r"\frac{3}{4}");
    exact(&format!("{F} ; {{walsh}}(f)(0,0,0)"), r"-\frac{1}{4}");
    exact(&format!("{F} ; W={{walsh}}(f) ; W(0,0,1)^2"), r"\frac{9}{16}");
    exact(&format!("{F} ; {{mle}}(f)(1/2,1/2,1/2)"), r"\frac{5}{8}");
    exact("f(x,y)=x∨y ; g(p,q)={mle}(f) ; g(1/2,1/3)", r"\frac{2}{3}");
    exact("f(x,y)=x∧¬y ; g(y,x)={mle}(f) ; g(1/3,1/2)", r"\frac{1}{3}");
    exact("f(x,y)=x∨y ; g(p,q)={mle}(p∧q) ; g(1/2,1/3)", r"\frac{1}{6}");
    exact("f(x,y)=x∧y ; S(r)={Stab}_(r)(f) ; S(1/3)", r"\frac{4}{9}");
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

fn spectrum(text: &str) -> Scene {
    let parts: Vec<&str> = text.split(" ; ").collect();
    Sheet::new(&parts).scene(parts.len() - 1)
}

fn note(s: &Scene, part: &str) {
    assert!(s.notes.iter().any(|n| n.contains(part)), "{part} が無い: {:?}", s.notes);
}

/// 棒の高さ（左から。0 からの向きつき）
fn heights(s: &Scene) -> Vec<f64> {
    points(&s.fills[0]).chunks(6).map(|b| b[2][1]).collect()
}

#[test]
fn bars_by_degree() {
    let s = spectrum(&format!("{F} ; {{walsh}}(f)"));
    assert!(s.kind.contains("3 変数") && s.kind.contains("係数 8 個"), "{}", s.kind);
    // ∅, x, y, z, xy, xz, yz, xyz
    assert_eq!(heights(&s), [-0.25, 0.25, -0.25, 0.75, 0.25, 0.25, -0.25, 0.25]);
    assert!(s.fills[0].tags[3].contains("組 z") && s.fills[0].tags[3].contains("3/4"), "{:?}", s.fills[0].tags);
    assert_eq!(s.fills[0].pick, "wpick");
    note(&s, "0 次 1/16・1 次 11/16・2 次 3/16・3 次 1/16（合計 1）");
    note(&s, "x 1/4・y 1/4・z 3/4");
    note(&s, "いちばん大きい係数: z の 3/4");
    // 左から右へ重ならずに並び、次数の間が少し広い
    let mids: Vec<f64> = points(&s.fills[0]).chunks(6).map(|b| 0.5 * (b[0][0] + b[1][0])).collect();
    let gaps: Vec<f64> = mids.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().all(|g| *g > 0.0) && gaps[0] > gaps[1] * 1.5 && (gaps[1] - gaps[2]).abs() < 1e-9 && gaps[3] > gaps[2] * 1.5);
    // 名前だけの行・定義の行・式の行・3D も同じ棒
    for text in [format!("{F} ; W={{walsh}}(f) ; W"), format!("{F} ; W={{walsh}}(f)"), "{walsh}((x∧¬y)∨z)".into()] {
        assert_eq!(heights(&spectrum(&text)), heights(&s), "{text}");
    }
    let solid = Sheet::new(&[F, "{walsh}(f)"]).solid().scene(1);
    let top: Vec<f64> = points(&solid.fills[0]).chunks(6).map(|b| b[2][2]).collect();
    assert!(top == heights(&s) && points(&solid.fills[0]).iter().all(|p| p[1] == 0.0));
}

/// ▶: 大きい順に足すと、二乗和が 1 に近づき、最後は (−1)^f
#[test]
fn frames_add_the_largest_first() {
    let s = spectrum(&format!("{MAJ} ; {{walsh}}(m)"));
    let f = s.frames.as_ref().unwrap();
    // 0 でない係数は 4 個（1/2, 1/2, 1/2, −1/2）
    assert_eq!(f.times, [0.0, 1.0, 2.0, 3.0, 4.0]);
    assert_eq!(f.at, 4);
    assert!(f.texts[1].contains("二乗和 1/4") && f.texts[4].contains("二乗和 1、") && f.texts[4].contains("ずれ 0"), "{:?}", f.texts);
    assert_eq!(s.graphs[0].series[0].ys, [0.0, 0.25, 0.5, 0.75, 1.0]);
    // 下の棒: 初めは高さ 0、最後は f = 0 なら +1、f = 1 なら −1（000 と 111）
    let bars = f.tracks.last().unwrap();
    let one = bars.data.len() / 5;
    let height = |frame: usize, x: usize| bars.data[one * frame + 18 * x + 7] - bars.data[one * frame + 18 * x + 1];
    assert!((height(0, 0)).abs() < 1e-12 && (height(4, 0) - 1.0).abs() < 1e-12 && (height(4, 7) + 1.0).abs() < 1e-12);
    // 1 個足した所（x の 1/2）: 000 は 1/2、111 は −1/2
    assert!((height(1, 0) - 0.5).abs() < 1e-12 && (height(1, 7) + 0.5).abs() < 1e-12);
    // 足した分を出さない
    let off = Sheet::new(&[MAJ, "{walsh}(m)"]).set("wsum", false).scene(1);
    assert_eq!(off.fills.len(), 1);
}

/// 棒を選ぶと、模様 (−1)^{S·x} を立方体に重ね、f と符号の違う頂点を囲む。係数 = (同じ − 違う)/2ⁿ
#[test]
fn patterns_on_the_cube() {
    let at = |k: usize| Sheet::new(&[F, "{walsh}(f)"]).set("wpick", k).scene(1);
    // 3 番目の棒は z: (8 − 2·1)/8 = 3/4
    let s = at(3);
    note(&s, "同じ頂点 7 個 − 違う頂点 1 個 = 6");
    let count = |s: &Scene, role: Role| s.points.iter().filter(|l| l.role == role).map(|l| l.len()).sum::<usize>();
    assert_eq!((count(&s, Role::Closed), count(&s, Role::Open)), (4, 4));
    // 違う頂点は 1 個（四角 1 つ = 6 点）: f(1,0,0) = 1 なのに z = 0
    let warn = s.lines.iter().find(|l| l.role == Role::Warn).unwrap();
    assert_eq!(warn.len(), 6);
    // ∅ の模様は全部 +1: f = 0 の 3 個と同じ
    let s = at(0);
    note(&s, "同じ頂点 3 個 − 違う頂点 5 個 = −2");
    assert_eq!((count(&s, Role::Closed), count(&s, Role::Open)), (0, 8));
    // 範囲の外の番号・消した番号は何も重ねない
    for s in [at(8), spectrum(&format!("{F} ; {{walsh}}(f)"))] {
        assert!(s.points.is_empty());
        note(&s, "棒をたたくと");
    }
}

/// 変数の数を変えて: 1 変数・定数・多い変数
#[test]
fn sizes() {
    assert_eq!(heights(&spectrum("f(x)=x∧x ; {walsh}(f)")), [0.0, 1.0]);
    assert_eq!(heights(&spectrum("f(x,y)=x∨¬x ; {walsh}(f)")), [-1.0, 0.0, 0.0, 0.0]);
    let names = ["a", "b", "c", "d", "g", "h", "k", "l", "m", "p", "q", "s"];
    // 6 変数の偶奇: いちばん右の棒だけ
    let s = spectrum(&format!("f({})={} ; {{walsh}}(f)", names[..6].join(","), names[..6].join("⊕")));
    let h = heights(&s);
    assert!(h.len() == 64 && h[63] == 1.0 && h[..63].iter().all(|v| *v == 0.0));
    // 12 変数（4096 個）: まとめて描くと言う。▶ は無し
    let s = spectrum(&format!("f({})={} ; {{walsh}}(f)", names.join(","), names.join("∧")));
    note(&s, "まとめて");
    assert!(s.frames.is_none() && s.fills.len() == 1);
    // 小さい図には、合わせるボタン
    assert!(s.actions.iter().any(|a| matches!(a.what, Act::Zoom(_))));
}

/// `mle(f)` だけの行: 0〜1 の曲面と、角の点（● は 1、○ は 0）
#[test]
fn extension_rows() {
    let sheet = Sheet::new(&["f(x,y)=x∨y", "{mle}(f)"]).solid();
    let s = sheet.over(1);
    let of = |s: &Scene, role: Role| s.points.iter().filter(|l| l.role == role).flat_map(points).collect::<Vec<_>>();
    assert_eq!(of(&s, Role::Open), [[0.0, 0.0, 0.0]]);
    assert_eq!(of(&s, Role::Closed), [[0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]]);
    note(&s, "x + y − xy");
    assert!(s.actions.iter().any(|a| matches!(a.what, Act::Zoom(_))));
    let mut near = Sheet::new(&["f(x,y)=x∨y", "{mle}(f)"]).solid();
    near.view = [-0.2, 1.2, -0.2, 1.2, -0.2, 1.2];
    assert!(near.over(1).actions.is_empty());
    // 3 変数は切り口。z = 1/2 の角の値は f(a,b,0) と f(a,b,1) の平均
    let s = Sheet::new(&[F, "{mle}(f)"]).solid().over(1);
    note(&s, "z = 0.5 の切り口");
    assert_eq!(of(&s, Role::Result), [[0.0, 0.0, 0.5], [0.0, 1.0, 0.5], [1.0, 1.0, 0.5]]);
    assert_eq!(of(&s, Role::Closed), [[1.0, 0.0, 1.0]]);
    let s = Sheet::new(&[F, "{mle}(f)"]).set("mat2", 0).solid().over(1);
    assert_eq!(of(&s, Role::Open).len(), 3);
    // 1 変数は曲線
    let s = Sheet::new(&["f(x)=¬x", "{mle}(f)"]).over(1);
    assert_eq!((of(&s, Role::Closed), of(&s, Role::Open)), (vec![[0.0, 1.0, 0.0]], vec![[1.0, 0.0, 0.0]]));
    let e = Sheet::new(&["{mle}(x∧y∧z)"]).error(0);
    assert!(e.contains("f(x, y, z)"), "{e}");
    // Stab(f) だけの行は曲線
    assert!(Sheet::new(&[F, "{Stab}(f)"]).kind(1).contains("y = f(x"));
}

/// f の中のスライダーを動かしても、式の形（GLSL）は変わらない
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let row = "{mle}(f)(x,y)>c";
    let at = |a: f64, c: f64| rows(&format!("a={a} ; c={c} ; f(x,y)=(x∧a)⊕y ; {row}"), true).0.mesh(row);
    let first = at(0.0, 0.25);
    assert!(!first.gpu2d_glsl().is_empty());
    assert!(at(1.0, 0.25).gpu2d_glsl() == first.gpu2d_glsl());
    assert!(at(1.0, 0.75).gpu2d_glsl() == first.gpu2d_glsl());
    // 値は正しい: a = 1 なら x ⊕ y、a = 0 なら y
    value("a=1 ; f(x,y)=(x∧a)⊕y ; {mle}(f)(0.5,0.25)", 0.5);
    value("a=0 ; f(x,y)=(x∧a)⊕y ; {mle}(f)(0.5,0.25)", 0.25);
    error("a=0.5 ; f(x,y)=(x∧a)⊕y ; {mle}(f)(0.5,0.25)", "0・1 の関数ではありません");
}

/// 周波数のスペクトル・利用者の同じ名前は、今までどおり
#[test]
fn old_readings_stay() {
    assert!(spectrum("g(x)=sin(2pi x) ; {spectrum}(g)").kind.contains("スペクトル"));
    value("{mle}(x)=x^2 ; {mle}(3)", 9.0);
    value("{walsh}(x)=x+1 ; {walsh}(3)", 4.0);
    // 名前だけの行 W が、係数の関数でなければ今までどおり
    value("W=3 ; W+1", 4.0);
}
