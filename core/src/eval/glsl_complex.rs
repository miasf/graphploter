//! 命令列から複素数の値の GLSL を作る（文書 3 `docs/plan-fractal-hyperbolic.md` の F1）。
//!
//! 実数の道（[`super::glsl`]。計画 12 章の G3）と同じく 1 命令 1 行にし、値は `vec2`（`x` が実部、`y` が虚部）。
//! 作るのは値の関数 `vec2 F(float p[N])` だけ（二重数・区間は作らない）。入力の変数は実数で、`vec2(p[k], 0.0)` として読む
//! （複素数の変数 $z$ は、呼び出し側が $z = u + iv$ の 2 つの実数の変数にしてコンパイルする。文書 3 の 2.3）。
//! パラメータ（スライダーの文字）は実数の道と同じく uniform の配列（既定 `uParam`）から読む。
//!
//! 計算は Rust の複素数の評価器（`Func::call`・`eval.rs` の `binop`・`pow`。中身は `num_complex` 0.4）と同じ式にする:
//!
//! - 関数の引数の虚部の $-0$ は $+0$ とみなす（Rust の `Func::call` がそろえる）。GPU では符号付きの 0 が当てにならないので、
//!   GLSL は $-0$ を作らないことには頼らず、虚部が 0 なら（符号によらず）**切れ目の上側**を選ぶ:
//!   偏角は $(-\pi, \pi]$（負の実軸の上で $+\pi$）、`ln`・`sqrt`・累乗の主値もこの偏角から作る
//! - 逆三角関数・逆双曲線関数は、`num_complex` の中の式が途中で $-0$ を作り、切れ目の上の値が「上側」とは限らない
//!   （`asin` は $(1, \infty)$ で下側の値）。切れ目の上の点（虚部か実部がちょうど 0）は、Rust と同じ側へ $10^{-30}$ だけずらしてから計算する
//! - `floor`・`ceil`・`round` は実部と虚部をそれぞれ丸める、`min`・`max` は実部で比べる、`mod` は両方が実数なら実数の余り、
//!   `sign` は $z / \lvert z\rvert$（Rust と同じ。実数にしか意味の無い関数でも、複素数の値をそのまま返す）
//! - 表に無い関数（特殊関数・場合分け・点ごとの極限）は `Err("… は GPU の描き方では使えません")`。呼び出し側は CPU の予備の道へ
//!
//! 32 ビットの都合で Rust と式を変えた所（値は同じ）: 割り算と絶対値は大きいほうの成分で割ってから計算する（$\lvert b\rvert^2$ のあふれを防ぐ）、
//! `sqrt` は偏角を半分にする代わりに桁落ちしない代数の式、`sinh` は $\lvert x\rvert < 0.5$ で級数、`tan`・`tanh` は
//! 分母を $\cos 2x + \cosh 2y = 2(\cos^2 x + \sinh^2 y)$ にして桁落ちを防ぎ、虚部（`tanh` は実部）の絶対値が 20 を超えたら漸近の式、
//! `sin`・`cos` は `gp_sc`（実数の道と同じ精度の良い版）、偏角は組み込みの `atan(y, x)` の代わりに Cephes の `atanf` の多項式。

use super::glsl::{lit, snippets, unsupported, Slot, Snip};
use super::{Code, Op, Program, MAX_GLSL_OPS};
use crate::functions::Func;
use crate::parser::BinOp;
use std::fmt::Write;

use super::GlslOptions;

/// 作った複素数の GLSL
#[derive(Debug, Clone, PartialEq)]
pub struct GlslComplex {
    /// 下請けの関数（使うものだけ。実数の道の `gp_sc` なども含む）
    pub prelude: String,
    /// パラメータの uniform の宣言（パラメータが無ければ空）
    pub uniforms: String,
    /// `vec2 F(float p[N])`
    pub value: String,
    /// 引数の配列の長さ N（パラメータを除いた変数の数。0 個のときも配列は長さ 1）
    pub inputs: usize,
    /// パラメータの数（uniform の配列の長さ）
    pub params: usize,
}

impl GlslComplex {
    /// 全部をつないだもの（`#version` と `precision` は付けない）
    pub fn source(&self) -> String {
        format!("{}{}{}", self.prelude, self.uniforms, self.value)
    }
}

impl Program {
    /// 複素数の値の GLSL にする（文書 3 の F1）。実数だけの式も扱える（値は虚部 0 の `vec2`）。
    /// 表に無い関数（特殊関数・場合分けなど）と点ごとの極限を使う式、命令が [`MAX_GLSL_OPS`] より多い式は `Err`
    pub fn to_glsl_complex(&self, opts: &GlslOptions) -> Result<GlslComplex, String> {
        to_glsl_complex(&self.code, self.vars.len(), opts).map(|(g, _)| g)
    }
}

/// いくつかの式を 1 つのシェーダーに入れる複素数の GLSL（下請けの関数は 1 回だけ。[`super::glsl_bundle`] と同じ形）。
/// `items` は (式, 関数の名前)、`params` は uniform にする変数の番号（uniform の宣言は呼び出し側が 1 回だけ書く）。
/// 戻り値は GLSL と、式ごとの引数の配列の長さ
pub fn glsl_complex_bundle(items: &[(&Program, &str)], params: &[usize]) -> Result<(String, Vec<usize>), String> {
    let mut used: Vec<&'static str> = Vec::new();
    let mut body = String::new();
    let mut lens = Vec::with_capacity(items.len());
    for (p, name) in items {
        let (g, u) = to_glsl_complex(&p.code, p.vars.len(), &GlslOptions { name: name.to_string(), params: params.to_vec(), ..Default::default() })?;
        for n in u {
            if !used.contains(&n) {
                used.push(n);
            }
        }
        body.push_str(&g.value);
        lens.push(g.inputs.max(1));
    }
    Ok((format!("{}{body}", prelude_for(&used)), lens))
}

/// GPU の複素数の道で使える 1 引数の関数か
fn complex_fn1(f: Func) -> bool {
    use Func::*;
    matches!(
        f,
        Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp
            | Ln | Log10 | Sqrt | Abs | Sinc | Floor | Ceil | Round | Sign | Re | Im | Conj | Arg
    )
}

/// 同じく 2 引数の関数（`surd` は指数が変数でもよい）
fn complex_fn2(f: Func) -> bool {
    matches!(f, Func::Min | Func::Max | Func::Mod | Func::Guard | Func::Surd)
}

/// 定数の整数の指数をくり返しの掛け算（2 乗と掛け算の入れ子）にする上限。超えたら `gc_powi`（ループ）
const INLINE_POW: u32 = 16;

/// [`Program::to_glsl_complex`] と、使った下請けの名前
fn to_glsl_complex(code: &Code, nvars: usize, opts: &GlslOptions) -> Result<(GlslComplex, Vec<&'static str>), String> {
    for op in &code.ops {
        match op {
            Op::Limit(..) => return Err("座標を使う極限は GPU の描き方では使えません".into()),
            Op::Sweep(..) => return Err("範囲で動かした最小・最大は GPU の描き方では使えません".into()),
            Op::Root(..) => return Err(super::glsl::ROOT_ON_GPU.into()),
            Op::Call1(f, _) if !complex_fn1(*f) => return Err(unsupported(*f)),
            Op::Call2(f, _, _) if !complex_fn2(*f) => return Err(unsupported(*f)),
            Op::CallN(f, _) => return Err(unsupported(*f)),
            _ => {}
        }
    }
    if code.ops.len() > MAX_GLSL_OPS {
        return Err(format!("式が大きすぎて GPU の描き方では使えません（命令 {} 個。上限 {MAX_GLSL_OPS}）", code.ops.len()));
    }
    // 変数 → 引数の配列の何番目か、uniform の何番目か（実数の道と同じ）
    let mut slot: Vec<Slot> = Vec::with_capacity(nvars);
    let mut n_in = 0;
    for k in 0..nvars {
        if let Some(j) = opts.params.iter().position(|&p| p == k) {
            slot.push(Slot::Param(j));
        } else {
            slot.push(Slot::Input(n_in));
            n_in += 1;
        }
    }
    let n_par = opts.params.len();
    let arr = n_in.max(1);
    let u = &opts.param_uniform;
    let name = &opts.name;
    let out = code.outs[0];

    // 定数の NaN・無限大（`lit` が gp_nan()・gp_inf() と書く）と `guard` が使う
    let mut used: Vec<&'static str> = vec!["gp_inf", "gp_nan"];
    let mut need = |n: &'static str| {
        if !used.contains(&n) {
            used.push(n);
        }
    };
    // 整数の定数の指数（Rust の `pow` と同じ条件: 虚部が 0、小数部が 0、絶対値が 1024 以下 → `powi`）
    let int_exp = |i: usize| match code.ops[i] {
        Op::Const(c) if c.im == 0.0 && c.re.fract() == 0.0 && c.re.abs() <= 1024.0 => Some(c.re as i32),
        _ => None,
    };

    let mut val = format!("vec2 {name}(float p[{arr}]) {{\n");
    for (i, op) in code.ops.iter().enumerate() {
        let e = match op {
            Op::Const(c) => format!("vec2({}, {})", lit(c.re), lit(c.im)),
            Op::Var(k) => match slot[*k] {
                Slot::Input(j) => format!("vec2(p[{j}], 0.0)"),
                Slot::Param(j) => format!("vec2({u}[{j}], 0.0)"),
            },
            Op::Neg(a) => format!("-c{a}"),
            Op::Bin(BinOp::Add, a, b) => format!("c{a} + c{b}"),
            Op::Bin(BinOp::Sub, a, b) => format!("c{a} - c{b}"),
            Op::Bin(BinOp::Mul, a, b) => {
                need("gc_mul");
                format!("gc_mul(c{a}, c{b})")
            }
            Op::Bin(BinOp::Div, a, b) => {
                need("gc_div");
                format!("gc_div(c{a}, c{b})")
            }
            Op::Bin(BinOp::Pow, a, b) => match int_exp(*b) {
                Some(0) => "vec2(1.0, 0.0)".into(),
                Some(n) if n.unsigned_abs() <= INLINE_POW => {
                    // 負の指数は、先に逆数にしてから掛ける（Rust の `powi` と同じ順）
                    let base = if n < 0 {
                        need("gc_inv");
                        let _ = writeln!(val, "  vec2 c{i}i = gc_inv(c{a});");
                        format!("c{i}i")
                    } else {
                        format!("c{a}")
                    };
                    pow_chain(n.unsigned_abs(), &base, &mut need)
                }
                Some(n) => {
                    need("gc_powi");
                    format!("gc_powi(c{a}, {n})")
                }
                None => {
                    need("gc_pow");
                    format!("gc_pow(c{a}, c{b})")
                }
            },
            Op::Call1(f, a) => match f {
                Func::Re => format!("vec2(c{a}.x, 0.0)"),
                Func::Im => format!("vec2(c{a}.y, 0.0)"),
                Func::Conj => format!("vec2(c{a}.x, -c{a}.y)"),
                Func::Floor => format!("floor(c{a})"),
                Func::Ceil => format!("ceil(c{a})"),
                Func::Abs => {
                    need("gc_abs");
                    format!("vec2(gc_abs(c{a}), 0.0)")
                }
                Func::Arg => {
                    need("gc_arg");
                    format!("vec2(gc_arg(c{a}), 0.0)")
                }
                _ => {
                    let n = fn1_name(*f);
                    need(n);
                    format!("{n}(c{a})")
                }
            },
            Op::Call2(Func::Min, a, b) => format!("(c{b}.x < c{a}.x ? c{b} : c{a})"),
            Op::Call2(Func::Max, a, b) => format!("(c{b}.x > c{a}.x ? c{b} : c{a})"),
            Op::Call2(Func::Guard, a, b) => format!("(c{b}.x >= 0.0 ? c{a} : vec2(gp_nan()))"),
            Op::Call2(Func::Mod, a, b) => {
                need("gc_mod");
                format!("gc_mod(c{a}, c{b})")
            }
            Op::Call2(Func::Surd, a, b) => {
                need("gc_surd");
                format!("gc_surd(c{a}, c{b})")
            }
            Op::Call2(..) | Op::CallN(..) | Op::Limit(..) | Op::Sweep(..) | Op::Root(..) => unreachable!("確かめてある"),
        };
        let _ = writeln!(val, "  vec2 c{i} = {e};");
    }
    let _ = writeln!(val, "  return c{out};\n}}");

    let uniforms = if n_par > 0 { format!("uniform float {u}[{n_par}];\n") } else { String::new() };
    let prelude = prelude_for(&used);
    Ok((GlslComplex { prelude, uniforms, value: val, inputs: n_in, params: n_par }, used))
}

/// $x^n$（$1 \le n \le$ [`INLINE_POW`]）を 2 乗と掛け算の入れ子の式にする（同じ部分式を 2 回書かない）
fn pow_chain(n: u32, x: &str, need: &mut impl FnMut(&'static str)) -> String {
    if n == 1 {
        return x.to_string();
    }
    if n % 2 == 0 {
        need("gc_sq");
        format!("gc_sq({})", pow_chain(n / 2, x, need))
    } else {
        need("gc_mul");
        format!("gc_mul({}, {x})", pow_chain(n - 1, x, need))
    }
}

/// 1 引数の関数の下請けの名前（`Re`・`floor` などその場で書くものを除く）
fn fn1_name(f: Func) -> &'static str {
    use Func::*;
    match f {
        Sin => "gc_sin",
        Cos => "gc_cos",
        Tan => "gc_tan",
        Sec => "gc_sec",
        Csc => "gc_csc",
        Cot => "gc_cot",
        Asin => "gc_asin",
        Acos => "gc_acos",
        Atan => "gc_atan",
        Sinh => "gc_sinh",
        Cosh => "gc_cosh",
        Tanh => "gc_tanh",
        Asinh => "gc_asinh",
        Acosh => "gc_acosh",
        Atanh => "gc_atanh",
        Exp => "gc_exp",
        Ln => "gc_ln",
        Log10 => "gc_log10",
        Sqrt => "gc_sqrt",
        Sinc => "gc_sinc",
        Round => "gc_round",
        Sign => "gc_sign",
        _ => unreachable!("表に無い関数"),
    }
}

/// 使う下請けと、その前提を並べる。`gc_` は複素数の表、それ以外（`gp_sc`・`gp_nan`・`gf_round` など）は実数の道の表から引く。
/// 実数の表のものを先に（その表の順で）、次に複素数の表のものを（この表の順で）置く
fn prelude_for(names: &[&str]) -> String {
    let real = snippets();
    let cx = complex_snippets();
    let find = |n: &str| -> (bool, usize) {
        if let Some(k) = cx.iter().position(|s| s.name == n) {
            (true, k)
        } else if let Some(k) = real.iter().position(|s| s.name == n) {
            (false, k)
        } else {
            panic!("GLSL の下請け {n} が無い")
        }
    };
    let mut want_real = vec![false; real.len()];
    let mut want_cx = vec![false; cx.len()];
    let mut stack: Vec<&str> = names.to_vec();
    while let Some(n) = stack.pop() {
        let (is_cx, k) = find(n);
        let (want, deps) = if is_cx { (&mut want_cx[k], cx[k].deps) } else { (&mut want_real[k], real[k].deps) };
        if !*want {
            *want = true;
            stack.extend(deps.iter().copied());
        }
    }
    let mut s = String::new();
    for (sn, w) in real.iter().zip(&want_real).chain(cx.iter().zip(&want_cx)) {
        if *w {
            s.push_str(&sn.code);
            if !sn.code.ends_with('\n') {
                s.push('\n');
            }
        }
    }
    s
}

fn complex_snippets() -> &'static [Snip] {
    static ALL: std::sync::OnceLock<Vec<Snip>> = std::sync::OnceLock::new();
    ALL.get_or_init(build_complex_snippets)
}

/// 複素数の下請けの関数の表（前提が先に来る順）
fn build_complex_snippets() -> Vec<Snip> {
    use super::glsl::snip;
    vec![
        // GC_TINY: 切れ目の上の点をずらす幅（f32 の正規化数で、引数の大きさを掛けても 0 にならない）
        snip("gc_const", &[], "const float GC_PI = 3.141592653589793;\nconst float GC_TINY = 1e-30;"),
        snip("gc_mul", &[], "vec2 gc_mul(vec2 a, vec2 b) { return vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x); }"),
        snip("gc_sq", &["gc_mul"], "vec2 gc_sq(vec2 a) { return gc_mul(a, a); }"),
        // 割り算: 割る数を大きいほうの成分で割ってから（|b|² が 32 ビットであふれないように。Rust は f64 で、あふれたときだけ Smith の方法）
        snip(
            "gc_div",
            &[],
            "vec2 gc_div(vec2 a, vec2 b) { float m = max(abs(b.x), abs(b.y)); vec2 c = b / m; return vec2(dot(a, c), a.y * c.x - a.x * c.y) / (m * dot(c, c)); }",
        ),
        snip("gc_inv", &["gc_div"], "vec2 gc_inv(vec2 a) { return gc_div(vec2(1.0, 0.0), a); }"),
        // 絶対値（hypot と同じく、大きいほうの成分で割ってから）
        snip(
            "gc_abs",
            &["gp_inf"],
            r#"
float gc_abs(vec2 a) {
  float m = max(abs(a.x), abs(a.y));
  if (m == 0.0 || !(m < gp_inf())) return m;
  vec2 s = a / m;
  return m * sqrt(dot(s, s));
}"#,
        ),
        // 偏角 (−π, π]。虚部が 0 なら符号によらず上側（負の実軸で +π。Rust は引数の虚部の −0 を +0 にそろえる）。
        // 組み込みの atan(y, x) は Direct3D で絶対誤差 4e-5 ほど（RTX 2060・Chrome で ln・累乗の誤差がそこで決まっていた）ので、
        // Cephes の atanf と同じ多項式で計算する: min/max で [0, 1] に寄せ、tan(π/8) を超えたら (t − 1)/(t + 1) + π/4
        snip(
            "gc_arg",
            &["gc_const"],
            r#"
float gc_arg(vec2 a) {
  if (a.y == 0.0) {
    if (a.x < 0.0) return GC_PI;
    if (a.x >= 0.0) return 0.0;
  }
  float ax = abs(a.x);
  float ay = abs(a.y);
  float t = min(ax, ay) / max(ax, ay);
  float o = 0.0;
  if (t > 0.41421356237309503) { t = (t - 1.0) / (t + 1.0); o = 0.7853981633974483; }
  float z = t * t;
  float r = (((8.05374449538e-2 * z - 1.38776856032e-1) * z + 1.99777106478e-1) * z - 3.33329491539e-1) * z * t + t + o;
  if (ay > ax) r = 1.5707963267948966 - r;
  if (a.x < 0.0) r = GC_PI - r;
  return a.y < 0.0 ? -r : r;
}"#,
        ),
        snip(
            "gc_ln",
            &["gc_abs", "gc_arg", "gp_nan", "gp_inf"],
            "vec2 gc_ln(vec2 a) { float r = gc_abs(a); return vec2(r > 0.0 ? log(r) : (r == 0.0 ? -gp_inf() : gp_nan()), gc_arg(a)); }",
        ),
        snip("gc_log10", &["gc_ln"], "vec2 gc_log10(vec2 a) { return gc_ln(a) / 2.302585092994046; }"),
        snip("gc_exp", &["gp_sc"], "vec2 gc_exp(vec2 a) { return exp(a.x) * gp_sc(a.y).yx; }"),
        // 平方根の主値（実部 ≥ 0）。虚部が 0 の負の数は +i√|x|（上側）。桁落ちしない形: t = √((|z| + |x|)/2)
        snip(
            "gc_sqrt",
            &["gc_abs"],
            r#"
vec2 gc_sqrt(vec2 a) {
  float r = gc_abs(a);
  if (r == 0.0) return vec2(0.0);
  float t = sqrt(0.5 * r + 0.5 * abs(a.x));
  return a.x >= 0.0 ? vec2(t, a.y / (2.0 * t)) : vec2(abs(a.y) / (2.0 * t), a.y < 0.0 ? -t : t);
}"#,
        ),
        // 整数乗（|n| ≤ 1024。2 進のくり返しの 2 乗。負の指数は先に逆数。Rust の powi と同じ）
        snip(
            "gc_powi",
            &["gc_mul", "gc_inv"],
            r#"
vec2 gc_powi(vec2 a, int n) {
  if (n == 0) return vec2(1.0, 0.0);
  vec2 b = n < 0 ? gc_inv(a) : a;
  int m = n < 0 ? -n : n;
  vec2 r = vec2(0.0);
  bool has = false;
  for (int i = 0; i < 11; i++) {
    if ((m & 1) == 1) { r = has ? gc_mul(r, b) : b; has = true; }
    m >>= 1;
    if (m == 0) break;
    b = gc_mul(b, b);
  }
  return r;
}"#,
        ),
        // 0 以上の実数の実数乗（Rust の f64::powf と同じ: 0^正 = 0、0^0 = 1、0^負 = ∞）
        snip(
            "gc_rpow",
            &["gp_inf", "gp_nan"],
            "float gc_rpow(float x, float e) { return x > 0.0 ? pow(x, e) : (x == 0.0 ? (e > 0.0 ? 0.0 : (e == 0.0 ? 1.0 : gp_inf())) : gp_nan()); }",
        ),
        // 累乗（Rust の eval.rs の pow と同じ場合分け）: 整数乗 → 実数の底の大きな整数乗 → 0 以上の実数の実数乗 → 0 の累乗 → e^{b Log a}。
        // 最後に、実数どうしの累乗で、虚部が誤差でないのに 1e-9 より小さいもの（偏角で符号が入れ替わる）は定義しない
        snip(
            "gc_pow",
            &["gc_powi", "gc_rpow", "gc_ln", "gc_exp", "gc_mul", "gp_nan"],
            r#"
vec2 gc_pow(vec2 a, vec2 b) {
  if (b.y == 0.0) {
    if (abs(b.x) <= 1024.0 && fract(b.x) == 0.0) return gc_powi(a, int(b.x));
    if (a.y == 0.0 && fract(b.x) == 0.0) {
      float m = gc_rpow(abs(a.x), b.x);
      return vec2(a.x < 0.0 && mod(b.x, 2.0) != 0.0 ? -m : m, 0.0);
    }
    if (a.y == 0.0 && a.x >= 0.0) return vec2(gc_rpow(a.x, b.x), 0.0);
  }
  if (a == vec2(0.0)) return b.x > 0.0 ? a : vec2(gp_nan());
  vec2 r = gc_exp(gc_mul(b, gc_ln(a)));
  if (a.y == 0.0 && b.y == 0.0 && abs(r.y) <= 1e-9 && abs(r.y) > 1e-9 * abs(r.x)) return vec2(gp_nan());
  return r;
}"#,
        ),
        // n 乗根 surd(x, n): x が実数で n が奇数の整数なら実数の根（surd(−8, 3) = −2）、それ以外は主値 x^(1/n)
        snip(
            "gc_surd",
            &["gc_rpow", "gc_pow", "gc_div"],
            r#"
vec2 gc_surd(vec2 a, vec2 n) {
  if (a.y == 0.0 && n.y == 0.0 && fract(n.x) == 0.0 && abs(n.x) <= 9007199254740992.0 && mod(abs(n.x), 2.0) == 1.0) {
    float r = gc_rpow(abs(a.x), 1.0 / n.x);
    return vec2(a.x < 0.0 ? -r : r, 0.0);
  }
  return gc_pow(a, gc_div(vec2(1.0, 0.0), n));
}"#,
        ),
        // (sinh x, cosh x)。|x| < 0.5 の sinh は級数（e^x − e^{−x} の桁落ちを避ける。sinc で小さい z で割るため）
        snip(
            "gc_shch",
            &[],
            r#"
vec2 gc_shch(float x) {
  float e = exp(abs(x));
  float c = 0.5 * (e + 1.0 / e);
  float x2 = x * x;
  float s = abs(x) < 0.5 ? x * (1.0 + x2 / 6.0 * (1.0 + x2 / 20.0 * (1.0 + x2 / 42.0 * (1.0 + x2 / 72.0)))) : sign(x) * 0.5 * (e - 1.0 / e);
  return vec2(s, c);
}"#,
        ),
        snip("gc_sin", &["gp_sc", "gc_shch"], "vec2 gc_sin(vec2 a) { vec2 t = gp_sc(a.x); vec2 h = gc_shch(a.y); return vec2(t.x * h.y, t.y * h.x); }"),
        snip("gc_cos", &["gp_sc", "gc_shch"], "vec2 gc_cos(vec2 a) { vec2 t = gp_sc(a.x); vec2 h = gc_shch(a.y); return vec2(t.y * h.y, -t.x * h.x); }"),
        snip("gc_sinh", &["gp_sc", "gc_shch"], "vec2 gc_sinh(vec2 a) { vec2 h = gc_shch(a.x); vec2 t = gp_sc(a.y); return vec2(h.x * t.y, h.y * t.x); }"),
        snip("gc_cosh", &["gp_sc", "gc_shch"], "vec2 gc_cosh(vec2 a) { vec2 h = gc_shch(a.x); vec2 t = gp_sc(a.y); return vec2(h.y * t.y, h.x * t.x); }"),
        // tan z = (sin 2x + i sinh 2y) / (cos 2x + cosh 2y)（Rust と同じ式）を、分母の桁落ちしない形
        // (sin x cos x + i sinh y cosh y) / (cos² x + sinh² y) で計算する（極の近くで cos 2x + cosh 2y ≈ 0 が桁落ちし、
        // RTX 2060 で相対誤差 4e-5 だった）。|y| > 20 は (4 sin x cos x · e^{−2|y|}, sign y)（sinh² のあふれを避ける）
        snip(
            "gc_tan",
            &["gp_sc", "gc_shch"],
            r#"
vec2 gc_tan(vec2 a) {
  vec2 t = gp_sc(a.x);
  if (abs(a.y) > 20.0) return vec2(4.0 * t.x * t.y * exp(-2.0 * abs(a.y)), sign(a.y));
  vec2 h = gc_shch(a.y);
  return vec2(t.x * t.y, h.x * h.y) / (t.y * t.y + h.x * h.x);
}"#,
        ),
        // tanh z = (sinh 2x + i sin 2y) / (cosh 2x + cos 2y) を同じく (sinh x cosh x + i sin y cos y) / (sinh² x + cos² y)。
        // |x| > 20 は (sign x, 4 sin y cos y · e^{−2|x|})
        snip(
            "gc_tanh",
            &["gp_sc", "gc_shch"],
            r#"
vec2 gc_tanh(vec2 a) {
  vec2 t = gp_sc(a.y);
  if (abs(a.x) > 20.0) return vec2(sign(a.x), 4.0 * t.x * t.y * exp(-2.0 * abs(a.x)));
  vec2 h = gc_shch(a.x);
  return vec2(h.x * h.y, t.x * t.y) / (h.x * h.x + t.y * t.y);
}"#,
        ),
        snip("gc_sec", &["gc_div", "gc_cos"], "vec2 gc_sec(vec2 a) { return gc_div(vec2(1.0, 0.0), gc_cos(a)); }"),
        snip("gc_csc", &["gc_div", "gc_sin"], "vec2 gc_csc(vec2 a) { return gc_div(vec2(1.0, 0.0), gc_sin(a)); }"),
        snip("gc_cot", &["gc_div", "gc_sin", "gc_cos"], "vec2 gc_cot(vec2 a) { return gc_div(gc_cos(a), gc_sin(a)); }"),
        // 逆三角関数・逆双曲線関数（num_complex と同じ式）。切れ目の上の点は、Rust と同じ側へ GC_TINY だけずらす:
        // asin・acos は (1, ∞) で下・(−∞, −1) で上、atan・asinh は虚軸の (i, i∞) で右・(−i∞, −i) で左、
        // acosh は (−∞, 1) で上、atanh は (1, ∞) で下・(−∞, −1) で上
        snip(
            "gc_asin",
            &["gc_const", "gc_sqrt", "gc_ln", "gc_mul"],
            r#"
vec2 gc_asin(vec2 a) {
  if (a.y == 0.0 && abs(a.x) > 1.0) a.y = a.x > 0.0 ? -GC_TINY : GC_TINY;
  vec2 l = gc_ln(gc_sqrt(vec2(1.0, 0.0) - gc_mul(a, a)) + vec2(-a.y, a.x));
  return vec2(l.y, -l.x);
}"#,
        ),
        snip(
            "gc_acos",
            &["gc_const", "gc_sqrt", "gc_ln", "gc_mul"],
            r#"
vec2 gc_acos(vec2 a) {
  if (a.y == 0.0 && abs(a.x) > 1.0) a.y = a.x > 0.0 ? -GC_TINY : GC_TINY;
  vec2 s = gc_sqrt(vec2(1.0, 0.0) - gc_mul(a, a));
  vec2 l = gc_ln(vec2(-s.y, s.x) + a);
  return vec2(l.y, -l.x);
}"#,
        ),
        snip(
            "gc_atan",
            &["gc_const", "gc_ln"],
            r#"
vec2 gc_atan(vec2 a) {
  if (a.x == 0.0 && abs(a.y) > 1.0) a.x = a.y > 0.0 ? GC_TINY : -GC_TINY;
  vec2 iz = vec2(-a.y, a.x);
  vec2 d = gc_ln(vec2(1.0, 0.0) + iz) - gc_ln(vec2(1.0, 0.0) - iz);
  return vec2(d.y, -d.x) * 0.5;
}"#,
        ),
        snip(
            "gc_asinh",
            &["gc_const", "gc_sqrt", "gc_ln", "gc_mul"],
            r#"
vec2 gc_asinh(vec2 a) {
  if (a.x == 0.0 && abs(a.y) > 1.0) a.x = a.y > 0.0 ? GC_TINY : -GC_TINY;
  return gc_ln(a + gc_sqrt(vec2(1.0, 0.0) + gc_mul(a, a)));
}"#,
        ),
        snip(
            "gc_acosh",
            &["gc_const", "gc_sqrt", "gc_ln"],
            r#"
vec2 gc_acosh(vec2 a) {
  if (a.y == 0.0 && a.x < 1.0) a.y = GC_TINY;
  return 2.0 * gc_ln(gc_sqrt((a + vec2(1.0, 0.0)) * 0.5) + gc_sqrt((a - vec2(1.0, 0.0)) * 0.5));
}"#,
        ),
        snip(
            "gc_atanh",
            &["gc_const", "gc_ln"],
            r#"
vec2 gc_atanh(vec2 a) {
  if (a.y == 0.0 && abs(a.x) > 1.0) a.y = a.x > 0.0 ? -GC_TINY : GC_TINY;
  return (gc_ln(vec2(1.0, 0.0) + a) - gc_ln(vec2(1.0, 0.0) - a)) * 0.5;
}"#,
        ),
        snip("gc_sign", &["gc_abs"], "vec2 gc_sign(vec2 a) { float n = gc_abs(a); return n == 0.0 ? a : a / n; }"),
        // sinc: |z| が小さい所は 1 − z²/6（Rust は 1e-8 未満。32 ビットでは 1e-4 未満で同じ値）
        snip(
            "gc_sinc",
            &["gc_abs", "gc_mul", "gc_div", "gc_sin"],
            "vec2 gc_sinc(vec2 a) { return gc_abs(a) < 1e-4 ? vec2(1.0, 0.0) - gc_mul(a, a) / 6.0 : gc_div(gc_sin(a), a); }",
        ),
        // 実部・虚部をそれぞれ 0.5 は 0 から遠い側へ丸める（Rust の round と同じ）
        snip("gc_round", &["gf_round"], "vec2 gc_round(vec2 a) { return vec2(gf_round(a.x), gf_round(a.y)); }"),
        // 余り: 両方が実数なら b と同じ符号の実数の余り（b = 0 は定義しない）、それ以外は a − b·floor(a / b)（floor は成分ごと）
        snip(
            "gc_mod",
            &["gc_mul", "gc_div", "gp_nan"],
            r#"
vec2 gc_mod(vec2 a, vec2 b) {
  if (a.y == 0.0 && b.y == 0.0) return vec2(b.x == 0.0 ? gp_nan() : a.x - b.x * floor(a.x / b.x), 0.0);
  return a - gc_mul(b, floor(gc_div(a, b)));
}"#,
        ),
    ]
}
