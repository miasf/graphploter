//! 複素数の GLSL の比べるテスト（文書 3 の F1。`npm run test:gpu` の `tools/gpu-g3/complex.cjs`）用:
//! 式ごとに、`Program::to_glsl_complex` の GLSL と、点での Rust の値を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example glsl_complex_fixture -- <出力先.json>   （GLSL_ONE="式" で 1 式の GLSL だけを標準出力に）
//! ```
//!
//! - 乱数の点（1000 個）: $z = u + iv$ は円板 $\lvert z\rvert \le 4$ の中で一様、ほかの変数 $x, y$ は $[-2, 2]$。f32 に丸めた値（GPU と同じ入力）
//! - 主値の切れ目の点（切れ目のある式だけ）: 切れ目の線分の上の 40 点ずつ、すぐ上・下（切れ目に垂直に $\pm 10^{-6}$）と、ちょうど上（$+0$ と $-0$）
//! - パラメータ `a` を使う式は、`a` を uniform にした GLSL と、その値（`a = 1.3`）

use graph_core::eval::{GlslOptions, Program};
use graph_core::parser::parse;
use num_complex::Complex64 as C;
use std::fmt::Write;

/// 切れ目の線分。`R(a, b)` は実軸の $[a, b]$（上下に虚部をずらす）、`I(a, b)` は虚軸の $[a, b]$（左右に実部をずらす）
#[derive(Clone, Copy)]
enum Cut {
    R(f64, f64),
    I(f64, f64),
}
use Cut::{I, R};

/// (式（z は u + iv）, 切れ目, 精度の確かめに使うか)
const CASES: &[(&str, &[Cut], bool)] = &[
    // 四則と整数乗
    ("z^2 + 0.3 - 0.5*i", &[], true),
    ("z^3 - 2*z + 1", &[], true),
    ("(z^2 - 1)/(z^2 + 1)", &[], true),
    ("1/z", &[], true),
    ("z^5 - z^(-2)", &[], true),
    ("z^16", &[], true),
    ("z^17", &[], true),
    ("z^(-3)", &[], true),
    // 整数でない累乗（主値）
    ("z^0.5", &[R(-3.95, -0.05)], true),
    ("z^(1/3)", &[R(-3.95, -0.05)], true),
    ("z^2.5", &[R(-3.95, -0.05)], true),
    ("z^i", &[R(-3.95, -0.05)], true),
    ("z^(1+i)", &[R(-3.95, -0.05)], true),
    ("2^z", &[], true),
    ("z^z", &[R(-3.95, -0.05)], true),
    // 指数・対数・平方根
    ("exp(z)", &[], true),
    ("ln(z)", &[R(-3.95, -0.05)], true),
    ("ln(-z)", &[R(0.05, 3.95)], true),
    ("log(z)", &[R(-3.95, -0.05)], true),
    ("sqrt(z)", &[R(-3.95, -0.05)], true),
    ("sqrt(z^2 - 1)", &[R(-0.95, -0.05), R(0.05, 0.95), I(0.05, 3.95), I(-3.95, -0.05)], true),
    // 三角関数・双曲線関数
    ("sin(z)", &[], true),
    ("cos(z)", &[], true),
    ("tan(z)", &[], true),
    ("sec(z)", &[], true),
    ("csc(z)", &[], true),
    ("cot(z)", &[], true),
    ("sinh(z)", &[], true),
    ("cosh(z)", &[], true),
    ("tanh(z)", &[], true),
    // 逆三角関数・逆双曲線関数（切れ目の上は Rust と同じ側）
    ("asin(z)", &[R(1.05, 3.95), R(-3.95, -1.05)], true),
    ("acos(z)", &[R(1.05, 3.95), R(-3.95, -1.05)], true),
    ("atan(z)", &[I(1.05, 3.95), I(-3.95, -1.05)], true),
    ("asinh(z)", &[I(1.05, 3.95), I(-3.95, -1.05)], true),
    ("acosh(z)", &[R(-3.95, 0.95)], true),
    ("atanh(z)", &[R(1.05, 3.95), R(-3.95, -1.05)], true),
    // 複素数の関数・実数にしか意味の無い関数（Rust と同じく成分ごと・実部で比べる）
    ("conj(z) + Re(z) - Im(z)*i", &[], true),
    ("abs(z) + arg(z)*i", &[R(-3.95, -0.05)], true),
    ("sign(z)", &[], true),
    ("sinc(z)", &[], true),
    ("floor(z) + ceil(z)*i", &[], true),
    ("round(2*z)", &[], true),
    ("mod(z, 1.5)", &[], true),
    ("mod(u, 1.5) + mod(v, -0.7)*i", &[], true),
    ("min(z, 1+i) + max(z, -1)", &[], true),
    ("surd(u, 3) + surd(v, 2)", &[], true),
    // フラクタルで使う形
    ("((z^2 + 0.3*i)^2 + 0.3*i)^2 + 0.3*i", &[], true),
    ("z - (z^3 - 1)/(3*z^2)", &[], true),
    ("exp(-z^2) * sin(3*z)", &[], true),
    ("z^2 + x + y*i", &[], true),
    ("exp(z) + x*z + y*i", &[], true),
    ("z^2 + a*i", &[], true),
    ("sin(a*z) + a", &[], true),
];

const PARAM_A: f64 = 1.3;
const DELTA: f64 = 1e-6;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// 式の中の単独の `z` を `(u+v*i)` に置き換える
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

fn num(v: f64) -> String {
    if v.is_finite() {
        format!("{v:e}")
    } else {
        "null".into()
    }
}

fn f32r(v: f64) -> f64 {
    (v as f32) as f64
}

/// 式の変数（u, v と、使っていれば x, y, a）と、uniform にする番号
fn setup(src: &str) -> (Program, Vec<&'static str>, Vec<usize>) {
    let e = parse(&subst(src)).unwrap_or_else(|er| panic!("{src}: {er:?}"));
    let mut vars = vec!["u", "v"];
    for w in ["x", "y"] {
        if e.uses_var(w) {
            vars.push(w);
        }
    }
    let mut params = vec![];
    if e.uses_var("a") {
        params.push(vars.len());
        vars.push("a");
    }
    let p = Program::compile(&e, &vars).unwrap_or_else(|er| panic!("{src}: {er}"));
    (p, vars, params)
}

fn main() {
    if let Ok(src) = std::env::var("GLSL_ONE") {
        let (p, _, params) = setup(&src);
        println!("{}", p.to_glsl_complex(&GlslOptions { params, ..Default::default() }).unwrap().source());
        return;
    }
    let path = std::env::args().nth(1).expect("使い方: glsl_complex_fixture <出力先.json>");
    let mut rng = Lcg(20261210);
    let mut js = String::from("[\n");
    for (ci, &(src, cuts, strict)) in CASES.iter().enumerate() {
        let (p, vars, params) = setup(src);
        let g = p.to_glsl_complex(&GlslOptions { params: params.clone(), ..Default::default() }).unwrap_or_else(|er| panic!("{src}: {er}"));
        let nin = vars.len() - params.len();
        // 点（入力の変数の値）と種類（r: 乱数、c+・c-: 切れ目のすぐ上・下、c0・c-0: ちょうど上の +0・−0）
        let mut pts: Vec<Vec<f64>> = Vec::new();
        let mut kinds: Vec<&str> = Vec::new();
        for _ in 0..1000 {
            let r = 4.0 * rng.next().sqrt();
            let t = std::f64::consts::TAU * rng.next();
            let mut q = vec![f32r(r * t.cos()), f32r(r * t.sin())];
            for _ in 2..nin {
                q.push(f32r(4.0 * rng.next() - 2.0));
            }
            pts.push(q);
            kinds.push("r");
        }
        for &cut in cuts {
            let (a, b, real) = match cut {
                R(a, b) => (a, b, true),
                I(a, b) => (a, b, false),
            };
            for k in 0..40 {
                let s = f32r(a + (b - a) * (k as f64 + 0.5) / 40.0);
                for (off, kind) in [(DELTA, "c+"), (-DELTA, "c-"), (0.0, "c0"), (-0.0, "c-0")] {
                    let off = f32r(off);
                    let mut q = if real { vec![s, off] } else { vec![off, s] };
                    for _ in 2..nin {
                        q.push(f32r(4.0 * rng.next() - 2.0));
                    }
                    pts.push(q);
                    kinds.push(kind);
                }
            }
        }
        // Rust の値
        let n = pts.len();
        let cols: Vec<Vec<f64>> = (0..vars.len()).map(|k| pts.iter().map(|q| if k < nin { q[k] } else { PARAM_A }).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let mut vals = vec![C::new(0.0, 0.0); n];
        p.eval_batch(&refs, &mut vals);

        let mut s = String::new();
        let pv = if params.is_empty() { String::new() } else { num(PARAM_A) };
        let _ = write!(s, "{{\"src\":{:?},\"strict\":{strict},\"nin\":{nin},\"params\":[{pv}],\"glsl\":{:?},", src, g.source());
        s.push_str("\"points\":[");
        for (i, q) in pts.iter().enumerate() {
            let xs: Vec<String> = q.iter().map(|&v| format!("{v:e}")).collect();
            let _ = write!(s, "{}[{}]", if i > 0 { "," } else { "" }, xs.join(","));
        }
        s.push_str("],\"kinds\":[");
        let ks: Vec<String> = kinds.iter().map(|k| format!("{k:?}")).collect();
        s.push_str(&ks.join(","));
        s.push_str("],\"values\":[");
        for (i, v) in vals.iter().enumerate() {
            let sep = if i > 0 { "," } else { "" };
            if v.re.is_finite() && v.im.is_finite() {
                let _ = write!(s, "{sep}[{},{}]", num(v.re), num(v.im));
            } else {
                let _ = write!(s, "{sep}null");
            }
        }
        s.push_str("]}");
        js.push_str(&s);
        js.push_str(if ci + 1 < CASES.len() { ",\n" } else { "\n" });
    }
    js.push_str("]\n");
    std::fs::write(&path, js).unwrap();
    eprintln!("{} 式を {path} に書き出した", CASES.len());
}
