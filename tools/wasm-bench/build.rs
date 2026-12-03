// JIT の試作（機能 jit）の wasm32 のビルドでは、JIT のモジュールが import する libm の関数（core/src/eval/jit.rs の jit_*）を
// WASM から書き出す（実行ファイルの #[no_mangle] の関数は、言わないと書き出されない）
const EXPORTS: &[&str] = &[
    "jit_sin", "jit_cos", "jit_tan", "jit_sec", "jit_csc", "jit_cot", "jit_asin", "jit_acos", "jit_atan", "jit_sinh", "jit_cosh",
    "jit_tanh", "jit_asinh", "jit_acosh", "jit_atanh", "jit_exp", "jit_ln", "jit_log10", "jit_sinc", "jit_round", "jit_powi",
    "jit_powf", "jit_mod",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let wasm = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");
    if wasm && std::env::var_os("CARGO_FEATURE_JIT").is_some() {
        for name in EXPORTS {
            println!("cargo:rustc-link-arg-bins=--export={name}");
        }
    }
}
