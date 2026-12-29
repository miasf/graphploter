//! 命令列 → 複素数の GLSL（文書 3 の F1。`core/src/eval/glsl_complex.rs`）の物差しと、
//! 実数の GLSL（`Program::to_glsl`）の出力が 1 文字も変わっていないことのスナップショット。
//!
//! GPU で実際に計算して Rust の値と比べるのは `npm run test:gpu`（`tools/gpu-g3/complex.cjs`）。ここでは文字列の形・誤り・
//! 主値の切れ目での Rust 側の値（GLSL が合わせる相手）を確かめる。

use graph_core::eval::{glsl_bundle, glsl_prelude_all, GlslOptions, Program};
use graph_core::parser::{parse_system, BinOp, Expr, Rel};
use num_complex::Complex64 as C;

// ---------------------------------------------------------------------------
// 実数の GLSL のスナップショット
// ---------------------------------------------------------------------------

/// `core/examples/glsl_fixture.rs` の CASES と同じ式（G3 の答え合わせの 65 式）と、複素数の式（実数の道では誤りになる）
const REAL_CASES: &[&str] = &[
    "x^2+y^2+z^2-4",
    "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x)",
    "(sqrt(x^2+y^2)-3)^2+z^2-0.04",
    "z (x^2+y^2) - 1",
    "tan(x) - z",
    "1/x - z",
    "exp(-x^2) sin(5y) - z",
    "sec(x) - z",
    "csc(y) + x",
    "cot(x) - y",
    "asin(x/5) + acos(y/5) - z",
    "atan(x y) - z",
    "sinh(x) - cosh(y) + z",
    "tanh(x z) - y",
    "asinh(x) + acosh(abs(y) + 1) - z",
    "atanh(x/6) - z",
    "ln(x^2 + 1) - z",
    "log(abs(x) + 0.5) + y",
    "sqrt(abs(x y)) - z",
    "sinc(x) - y",
    "floor(x) + ceil(y) - z",
    "round(x z) - y",
    "sign(x) + sign(y - z)",
    "min(x, y) - max(y, z)",
    "x^3 - y^(-2) + z^0",
    "x^(1/3) - z",
    "abs(x)^1.5 - y",
    "(x + 2)^(-0.5) - z",
    "abs(x)^y - z",
    "-x / (y - 0.3) + z",
    "Re(x) + Im(y) + conj(z)",
    "cos(3x) cos(3y) - z",
    "sin(x)^2 + cos(y)^2 - 1 - z",
    "exp(x) - y z",
    "mod(x y, z) - 1",
    "mod(x, 2) + y",
    "x / (y z)",
    "sqrt(x) + ln(y) - z",
    "(x - 1)^(1.5) + asin(y/3)",
    "sqrt(x)+sqrt(y)+sqrt(z)=3",
    "max(abs(x),max(abs(y),abs(z))) = 4",
    "abs(x)+abs(y)+abs(z)=6",
    "x^2+y^2 = z^2",
    "x y z = 1",
    "sin(x) sin(y) sin(z) = 0.001",
    "x y = 0.0001",
    "x^2 y^2 + y^2 z^2 + z^2 x^2 = 1",
    "ln(x) + ln(y) + ln(z) = 1",
    "tan(x) = z y",
    "arcsin(x/5) + arcsin(y/5) = z",
    "sin(40/(x^2+y^2+z^2+1)) = 0.5",
    "x^(2/3) + y^(2/3) + z^(2/3) = 4",
    "z^2 = sin(x) sin(y)",
    "sqrt(36 - x^2 - y^2) - z = 0",
    "1/(x y) - z = 0",
    "(x^2+y^2+z^2-16)^2 = 0",
    "x^2+y^2+z^2 = 0.0001",
    "floor(x) = z",
    "floor(x y) = z floor(z)",
    "a x^2 + y^2 - z^a",
    "sin(a x) - y",
    "sin(100 x) - y",
    "(x + 1000)^2 - (x + 999)^2 - 2 x",
    "exp(x) exp(y) exp(z) - 1",
    "x^8 + y^8 + z^8 - 1",
    // 誤りになる式（誤りの文も変えない）
    "x^2 + i y",
    "arg(x) + y",
    "gamma(x) - y",
    "surd(x, 2) - y",
    "cbrt(x) - y",
];

/// 陰関数の式は 左辺 − 右辺（glsl_fixture と同じ）
fn field(src: &str) -> Expr {
    let chains = parse_system(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    let c = &chains[0];
    if c.rels == [Rel::Eq] {
        Expr::Bin(BinOp::Sub, Box::new(c.exprs[0].clone()), Box::new(c.exprs[1].clone()))
    } else {
        c.exprs[0].clone()
    }
}

/// 64 ビットの FNV-1a（スナップショットは全文ではなくこの値で持つ。全文は 1 式で数十 kB になる）
fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// 実数の GLSL の出力（値・二重数・区間・下請け・uniform を全部つないだもの。誤りなら誤りの文）を、名前ごとに並べる
fn real_outputs() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for &src in REAL_CASES {
        let e = field(src);
        let uses_a = e.uses_var("a");
        let vars: &[&str] = if uses_a { &["x", "y", "z", "a"] } else { &["x", "y", "z"] };
        let p = Program::compile(&e, vars).unwrap_or_else(|er| panic!("{src}: {er}"));
        let opts = GlslOptions { params: if uses_a { vec![3] } else { vec![] }, ..Default::default() };
        let text = match p.to_glsl(&opts) {
            Ok(g) => format!("{}|{}|{}", g.source(), g.inputs, g.params),
            Err(er) => format!("Err: {er}"),
        };
        out.push((src.to_string(), text));
        // 名前を変えた版（1 つのシェーダーに式をいくつも入れるとき）
        if src == "x^2+y^2+z^2-4" {
            let g = p.to_glsl(&GlslOptions { name: "gR".into(), param_uniform: "uP".into(), ..Default::default() }).unwrap();
            out.push(("名前 gR・uniform uP".into(), g.source()));
        }
    }
    out.push(("glsl_prelude_all".into(), glsl_prelude_all()));
    // まとめ（gpu2d.rs が使う形）
    let ps: Vec<Program> = ["x^2+y^2-1", "sin(x) - y", "a x - y"]
        .iter()
        .map(|s| Program::compile(&field(s), &["x", "y", "a"]).unwrap())
        .collect();
    let items: Vec<(&Program, &str)> = ps.iter().zip(["f0", "f1", "f2"]).collect();
    let (body, lens) = glsl_bundle(&items, &[2]).unwrap();
    out.push(("glsl_bundle".into(), format!("{body}|{lens:?}")));
    out
}

const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/glsl_real_snapshot.txt");

/// 実数の GLSL（`to_glsl`・`glsl_bundle`・`glsl_prelude_all`）の出力が、F1 の前（2026-12-10、本線 031cfa8）と 1 文字も変わらない。
/// 作り直すときは `GLSL_SNAPSHOT_WRITE=1 cargo test --test glsl_complex real_glsl_unchanged`（実数の GLSL を直したときだけ）
#[test]
fn real_glsl_unchanged() {
    let outs = real_outputs();
    let lines: Vec<String> = outs.iter().map(|(name, text)| format!("{:016x} {:>7} {name}", fnv(text), text.len())).collect();
    if std::env::var("GLSL_SNAPSHOT_WRITE").is_ok() {
        std::fs::write(SNAPSHOT, lines.join("\n") + "\n").unwrap();
        return;
    }
    let want = std::fs::read_to_string(SNAPSHOT).expect("スナップショットが無い");
    let want: Vec<&str> = want.lines().collect();
    assert_eq!(want.len(), lines.len(), "式の数が違う");
    let bad: Vec<String> = want.iter().zip(&lines).filter(|(w, g)| **w != g.as_str()).map(|(w, g)| format!("  前: {w}\n  今: {g}")).collect();
    assert!(bad.is_empty(), "実数の GLSL の出力が変わった:\n{}", bad.join("\n"));
}

// ---------------------------------------------------------------------------
// 複素数の GLSL
// ---------------------------------------------------------------------------

/// 式の中の単独の `z` を `(u+v*i)` に置き換える（複素数の変数は 2 つの実数の変数にしてコンパイルする。文書 3 の 2.3）
fn subst(src: &str) -> String {
    let cs: Vec<char> = src.chars().collect();
    let mut s = String::new();
    for (k, &ch) in cs.iter().enumerate() {
        let letter = |j: Option<&char>| j.is_some_and(|c| c.is_ascii_alphabetic());
        if ch == 'z' && !letter(k.checked_sub(1).and_then(|j| cs.get(j))) && !letter(cs.get(k + 1)) {
            s.push_str("(u+v*i)");
        } else {
            s.push(ch);
        }
    }
    s
}

/// 複素数の色分けの式なので、実数の式の約束（文書 22 の D11）を切ってコンパイルする（`plot` も色分けの行では切る）
fn prog(src: &str, vars: &[&str]) -> Program {
    let s = subst(src);
    graph_core::eval::with_real_strict(false, || Program::compile(&field(&s), vars)).unwrap_or_else(|e| panic!("{s}: {e}"))
}

/// 1 点での Rust の値（入力は変数の順）
fn at(p: &Program, args: &[f64]) -> C {
    let cols: Vec<[f64; 1]> = args.iter().map(|&a| [a]).collect();
    let refs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&refs, &mut out);
    out[0]
}

fn zf(src: &str, re: f64, im: f64) -> C {
    at(&prog(src, &["u", "v"]), &[re, im])
}

fn glsl(src: &str, vars: &[&str], params: Vec<usize>) -> Result<graph_core::eval::GlslComplex, String> {
    prog(src, vars).to_glsl_complex(&GlslOptions { params, ..Default::default() })
}

/// 1 命令 1 行の `vec2`、入力は `vec2(p[k], 0.0)`、パラメータは uniform、整数乗は掛け算の入れ子
#[test]
fn complex_glsl_shape() {
    let p = prog("z^2 + x + y*i", &["u", "v", "x", "y"]);
    let g = p.to_glsl_complex(&GlslOptions::default()).unwrap();
    assert!(g.value.starts_with("vec2 F(float p[4]) {\n"), "{}", g.value);
    for k in 0..4 {
        assert!(g.value.contains(&format!("vec2(p[{k}], 0.0)")), "{}", g.value);
    }
    assert!(g.value.contains("vec2(0.0, 1.0)"), "虚数単位の定数: {}", g.value);
    assert!(g.value.contains("gc_sq("), "z² は 2 乗: {}", g.value);
    let lines = g.value.lines().filter(|l| l.starts_with("  vec2 c")).count();
    assert_eq!(lines, p.op_count(), "1 命令 1 行: {}", g.value);
    assert!(g.value.trim_end().ends_with(&format!("return c{};\n}}", p.op_count() - 1)), "{}", g.value);
    assert_eq!((g.inputs, g.params), (4, 0));
    assert!(g.uniforms.is_empty());
    assert!(g.prelude.contains("vec2 gc_mul(") && !g.prelude.contains("gc_pow(") && !g.prelude.contains("gc_ln("), "使うものだけ: {}", g.prelude);
    assert_eq!(g.source(), format!("{}{}", g.prelude, g.value));

    // パラメータは uniform（スライダーを動かしても作り直さない）
    let g = glsl("z^2 + a", &["u", "v", "a"], vec![2]).unwrap();
    assert!(g.value.starts_with("vec2 F(float p[2]) {\n"), "{}", g.value);
    assert!(g.value.contains("vec2(uParam[0], 0.0)"), "{}", g.value);
    assert_eq!(g.uniforms, "uniform float uParam[1];\n");
    assert_eq!((g.inputs, g.params), (2, 1));
    // 名前と uniform の名前
    let g = prog("z^3", &["u", "v"]).to_glsl_complex(&GlslOptions { name: "fStep".into(), ..Default::default() }).unwrap();
    assert!(g.value.starts_with("vec2 fStep(float p[2]) {\n"), "{}", g.value);
    assert!(g.value.contains("gc_mul(gc_sq(c"), "z³ = z²·z: {}", g.value);

    // 指数の道: 16 以下の整数は入れ子、それを超える整数はループ、負の整数は先に逆数、それ以外は e^{b Log a}
    let v = |src: &str| glsl(src, &["u", "v"], vec![]).unwrap();
    assert!(v("z^16").value.contains("gc_sq(gc_sq(gc_sq(gc_sq(c"), "{}", v("z^16").value);
    assert!(v("z^17").value.contains("gc_powi(c") && v("z^17").value.contains(", 17)"), "{}", v("z^17").value);
    let g = v("z^(-3)");
    assert!(g.value.contains("= gc_inv(c") && g.value.contains("gc_mul(gc_sq(c"), "{}", g.value);
    assert!(v("z^0.5").value.contains("gc_pow(c"));
    assert!(v("z^z").value.contains("gc_pow(c"));
    assert!(v("z^i").value.contains("gc_pow(c"));
    // 三角関数は実数の道の精度の良い sin・cos（gp_sc）を使う
    let g = v("sin(z)");
    assert!(g.prelude.contains("vec2 gp_sc(float x)") && g.prelude.contains("vec2 gc_sin("), "{}", g.prelude);
    // 偏角は (−π, π]、虚部 0 の負の実数で +π
    let g = v("ln(z)");
    assert!(g.prelude.contains("if (a.x < 0.0) return GC_PI;"), "{}", g.prelude);
    // 前提の関数は 1 回ずつ
    let g = v("asin(z) + acos(z) + sqrt(z) + z^0.3");
    assert_eq!(g.prelude.matches("vec2 gc_ln(").count(), 1);
    assert_eq!(g.prelude.matches("float gc_abs(").count(), 1);
    // 関数ごとの書き方
    for (src, want) in [
        ("Re(z)", ".x, 0.0)"),
        ("conj(z)", "-c"),
        ("abs(z)", "vec2(gc_abs("),
        ("arg(z)", "vec2(gc_arg("),
        ("floor(z)", "floor(c"),
        ("round(z)", "gc_round(c"),
        ("min(z, 1)", ".x < c"),
        ("mod(z, 1.5)", "gc_mod(c"),
        ("exp(z)", "gc_exp(c"),
        ("log(z)", "gc_log10(c"),
        ("tanh(z)", "gc_tanh(c"),
        ("atanh(z)", "gc_atanh(c"),
        ("sinc(z)", "gc_sinc(c"),
        ("sign(z)", "gc_sign(c"),
    ] {
        let g = v(src);
        assert!(g.value.contains(want), "{src}: {}", g.value);
    }
    // 畳み込まれた定数の無限大・NaN も、宣言した下請けで書く
    let g = v("z + ln(0) + 0/0");
    assert!(g.value.contains("gp_inf()") && g.prelude.contains("float gp_inf()") && g.prelude.contains("float gp_nan()"), "{}{}", g.prelude, g.value);
    // 実数だけの式も扱える（n 乗根は実数の根）
    let g = glsl("surd(u, 3) + v", &["u", "v"], vec![]).unwrap();
    assert!(g.value.contains("gc_surd(c"), "{}", g.value);
}

/// 1 つのシェーダーに式をいくつも入れる（fStart・fStep）。下請けは 1 回だけ
#[test]
fn complex_glsl_bundle() {
    let a = prog("0", &["u", "v", "x", "y"]);
    let b = prog("z^2 + x + y*i", &["u", "v", "x", "y"]);
    let c = prog("z - (z^3 - 1)/(3 z^2)", &["u", "v", "x", "y"]);
    let (src, lens) = graph_core::eval::glsl_complex_bundle(&[(&a, "fStart"), (&b, "fStep"), (&c, "fNewton")], &[]).unwrap();
    assert_eq!(lens, vec![4, 4, 4]);
    assert_eq!(src.matches("vec2 gc_mul(").count(), 1, "{src}");
    for n in ["vec2 fStart(float p[4])", "vec2 fStep(float p[4])", "vec2 fNewton(float p[4])", "vec2 gc_div("] {
        assert!(src.contains(n), "{n}: {src}");
    }
}

/// 表に無い関数・点ごとの極限・大きすぎる式は誤り（呼び出し側は CPU の予備の道へ）
#[test]
fn complex_glsl_errors() {
    for (src, name) in [
        ("gamma(z)", "gamma"),
        ("besselJ(0, z)", "besselJ"),
        ("zeta(z) + 1", "zeta"),
        ("erf(z)", "erf"),
        ("nCr(z, 2)", "nCr"),
        ("lambertW(z)", "lambertW"),
        ("gcd(u, v)", "gcd"),
    ] {
        let e = glsl(src, &["u", "v"], vec![]).expect_err(src);
        assert_eq!(e, format!("{name} は GPU の描き方では使えません"), "{src}");
    }
    // 命令が上限（2000）を超える
    // （項の数は、スタックで決まる式の深さの限り（core/src/depth.rs）より少なく）
    let big: Vec<String> = (1..=900).map(|k| format!("sin({k} u + v*i)")).collect();
    let e = glsl(&big.join(" + "), &["u", "v"], vec![]).expect_err("大きい式");
    assert!(e.starts_with("式が大きすぎて GPU の描き方では使えません（命令 "), "{e}");
    // 実数の道は、複素数の式を今までどおり断る（F1 で変えない）
    let e = prog("z^2", &["u", "v"]).to_glsl(&GlslOptions::default()).expect_err("実数の道");
    assert_eq!(e, "複素数を使う式は GPU の描き方では使えません");
}

/// 主値の切れ目での Rust の値（GLSL が合わせる相手）。`ln`・`sqrt`・`arg`・累乗は偏角 (−π, π]:
/// 負の実軸のすぐ上（虚部 +10⁻⁶）は上側、すぐ下は下側、ちょうど上（虚部 +0 でも −0 でも）は上側
#[test]
fn branch_cut_rust_side() {
    let pi = std::f64::consts::PI;
    for x in [-3.7f64, -2.0, -0.5, -0.1] {
        for (src, upper) in [
            ("ln(z)", C::new(x.abs().ln(), pi)),
            ("log(z)", C::new(x.abs().log10(), pi / std::f64::consts::LN_10)),
            ("sqrt(z)", C::new(0.0, x.abs().sqrt())),
            ("arg(z)", C::new(pi, 0.0)),
            ("z^0.5", C::new(0.0, x.abs().sqrt())),
            ("z^(1/3)", C::from_polar(x.abs().cbrt(), pi / 3.0)),
            ("z^i", C::new((-pi).exp(), 0.0) * C::from_polar(1.0, x.abs().ln())),
        ] {
            let tol = 1e-5 * upper.norm().max(1.0);
            for im in [1e-6, 0.0, -0.0] {
                let v = zf(src, x, im);
                assert!((v - upper).norm() < tol, "{src} at {x}{im:+e}i: {v} （上側 {upper}）");
            }
            let below = zf(src, x, -1e-6);
            // 下側は上側の共役（実数の係数の関数）。arg は −π、z^i は共役にならないので比べない
            let want = if src == "arg(z)" { C::new(-pi, 0.0) } else { upper.conj() };
            assert!((below - want).norm() < tol || src == "z^i", "{src} at {x} − 10⁻⁶i: {below}");
            assert!((below - upper).norm() > 0.1, "{src} at {x} − 10⁻⁶i が上側と同じ: {below}");
        }
    }
    // 符号を変えた 0（−(4 + 0i) = −4 − 0i）の負の数も上側（Rust の Func::call が虚部の −0 を +0 にそろえる）
    let v = at(&prog("sqrt(-u) + ln(-u)", &["u"]), &[4.0]);
    assert!((v - C::new(4f64.ln(), 2.0 + pi)).norm() < 1e-12, "{v}");
    // 実数だけの式（実数の道から複素数に計算し直す所）も同じ
    let v = at(&prog("sqrt(u)", &["u"]), &[-4.0]);
    assert_eq!(v, C::new(0.0, 2.0));
}

/// 逆三角関数・逆双曲線関数の切れ目の上（虚部か実部がちょうど 0）の Rust の値が、GLSL がずらす側（`gc_asin` などの GC_TINY）の極限と同じ。
/// 反対側の極限とは違う（切れ目で値が飛ぶ）
#[test]
fn inverse_functions_cut_side() {
    // (式, 切れ目の上の点, Rust と同じ側へずらす向き)
    let cases: &[(&str, (f64, f64), (f64, f64))] = &[
        ("asin(z)", (2.0, 0.0), (0.0, -1.0)),
        ("asin(z)", (3.5, 0.0), (0.0, -1.0)),
        ("asin(z)", (-2.0, 0.0), (0.0, 1.0)),
        ("acos(z)", (2.0, 0.0), (0.0, -1.0)),
        ("acos(z)", (-3.0, 0.0), (0.0, 1.0)),
        ("atan(z)", (0.0, 2.0), (1.0, 0.0)),
        ("atan(z)", (0.0, -1.5), (-1.0, 0.0)),
        ("asinh(z)", (0.0, 2.0), (1.0, 0.0)),
        ("asinh(z)", (0.0, -3.0), (-1.0, 0.0)),
        ("acosh(z)", (0.5, 0.0), (0.0, 1.0)),
        ("acosh(z)", (-2.0, 0.0), (0.0, 1.0)),
        ("atanh(z)", (2.0, 0.0), (0.0, -1.0)),
        ("atanh(z)", (-1.5, 0.0), (0.0, 1.0)),
        // 合成した式の切れ目（z² − 1 が負の実数）: sqrt の引数の虚部 ±0 は上側
        ("sqrt(z^2 - 1)", (0.5, 0.0), (0.0, 1.0)),
        ("sqrt(z^2 - 1)", (-0.5, 0.0), (0.0, -1.0)),
    ];
    for &(src, (x, y), (dx, dy)) in cases {
        let on = zf(src, x, y);
        let same = zf(src, x + 1e-12 * dx, y + 1e-12 * dy);
        let other = zf(src, x - 1e-12 * dx, y - 1e-12 * dy);
        assert!((on - same).norm() < 1e-9, "{src} at {x}+{y}i: {on}、ずらした側 {same}");
        assert!((on - other).norm() > 0.1, "{src} at {x}+{y}i: {on}、反対側 {other} と同じ");
    }
}

/// 実数にしか意味の無い関数の、複素数での Rust の値（GLSL はこれに合わせる。指示書の「虚部が 0 の所だけ実数」とは違う）
#[test]
fn real_only_functions_on_complex() {
    assert_eq!(zf("floor(z)", 1.5, -2.5), C::new(1.0, -3.0));
    assert_eq!(zf("ceil(z)", 1.5, -2.5), C::new(2.0, -2.0));
    assert_eq!(zf("round(z)", 1.5, -2.5), C::new(2.0, -3.0));
    assert_eq!(zf("min(z, 1)", 0.5, 3.0), C::new(0.5, 3.0));
    assert_eq!(zf("max(z, 1)", 0.5, 3.0), C::new(1.0, 0.0));
    let s = zf("sign(z)", 3.0, 4.0);
    assert!((s - C::new(0.6, 0.8)).norm() < 1e-15);
    // mod: 両方が実数なら実数の余り（b と同じ符号）、そうでなければ a − b·floor(a / b)（成分ごとの floor）
    assert_eq!(zf("mod(u, -1.5)", 4.0, 0.0), C::new(-0.5, 0.0));
    let m = zf("mod(z, 1.5)", 4.0, 2.0);
    assert!((m - C::new(1.0, 2.0 - 1.5)).norm() < 1e-12, "{m}");
}
