//! 脱出時間の GPU の材質の比べるテスト（文書 3 の F2。`npm run test:gpu` の `tools/gpu-f2/check.mjs`）用:
//! 式ごとに、計算エンジンが作る GLSL（`fStart`・`fStep`。[`graph_core::fractal::escape_gpu_of_line`]）と uniform の値、
//! 基準の実装（[`graph_core::fractal::escape_raster`]）の画素ごとの回数 $n$（整数）と $\nu$ を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example escape_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `n[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - `timing` は 1 コマの時間を測る図（$1920 \times 1080$・$N = 1000$ のマンデルブロ集合。基準の値は付けない）

use graph_core::eval::Params;
use graph_core::fractal::{degree, escape_gpu_of_line, escape_raster, escape_rule_of_line};
use num_complex::Complex64 as C;
use std::fmt::Write;

const MANDELBROT: &str = "z_(n+1) = z_(n)^2 + x + i y";
const JULIA: &str = "z_(n+1) = z_(n)^2 + c\nz_0 = x + i y";

struct Case {
    name: &'static str,
    /// 精度の確かめに使うか（99 % 以上の一致を求める）
    strict: bool,
    defs: &'static str,
    line: &'static str,
    /// スライダー（名前, 実部, 虚部）と、複素数のスライダーの名前
    params: &'static [(&'static str, f64, f64)],
    complex: &'static [&'static str],
    radius: f64,
    rect: [f64; 4],
    w: usize,
    h: usize,
}

const CASES: &[Case] = &[
    Case {
        name: "マンデルブロ集合（N = 256・R = 2）",
        strict: true,
        defs: MANDELBROT,
        line: "@escape(z_0, 256)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 2.0,
        rect: [-2.5, 1.0, -1.3125, 1.3125],
        w: 160,
        h: 120,
    },
    Case {
        name: "マンデルブロ集合（N = 256・R = 256）",
        strict: true,
        defs: MANDELBROT,
        line: "@escape(z_0, 256)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-2.5, 1.0, -1.3125, 1.3125],
        w: 160,
        h: 120,
    },
    Case {
        name: "マンデルブロ集合の縁の拡大（N = 256・R = 256）",
        strict: true,
        defs: MANDELBROT,
        line: "@escape(z_0, 256)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-0.80, -0.70, 0.05, 0.125],
        w: 160,
        h: 120,
    },
    Case {
        name: "初項のスライダー z₀ = 0.3（N = 256）",
        strict: true,
        defs: MANDELBROT,
        line: "@escape(z_0, 256)",
        params: &[("z0", 0.3, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-2.5, 1.0, -1.3125, 1.3125],
        w: 160,
        h: 120,
    },
    // 細い樹状のジュリア集合: 画素の多くが境目の近くにあり、32 ビットの計算の丸めで軌道がずれて回数が変わる（一致は 98.7 % ほど）。参考
    Case {
        name: "ジュリア集合 c = −0.8 + 0.156i（N = 256）",
        strict: false,
        defs: JULIA,
        line: "@escape(z_0, 256)",
        params: &[("c", -0.8, 0.156)],
        complex: &["c"],
        radius: 256.0,
        rect: [-1.6, 1.6, -1.2, 1.2],
        w: 160,
        h: 120,
    },
    Case {
        name: "ジュリア集合 c = 0.285 + 0.01i（同じ GLSL で uniform だけ変える）",
        strict: true,
        defs: JULIA,
        line: "@escape(z_0, 256)",
        params: &[("c", 0.285, 0.01)],
        complex: &["c"],
        radius: 256.0,
        rect: [-1.6, 1.6, -1.2, 1.2],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ + c（N = 128・次数 3）",
        strict: true,
        defs: "z_(n+1) = z_(n)^3 + x + i y",
        line: "@escape(z_0, 128)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-1.6, 1.6, -1.2, 1.2],
        w: 160,
        h: 120,
    },
    Case {
        name: "e^z + c（N = 64・次数なし。参考）",
        strict: false,
        defs: "z_(n+1) = exp(z_(n)) + x + i y",
        line: "@escape(z_0, 64)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-4.0, 2.0, -2.25, 2.25],
        w: 160,
        h: 120,
    },
];

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c => o.push(c),
        }
    }
    o
}

fn nums<T: std::fmt::Display>(v: impl IntoIterator<Item = T>) -> String {
    v.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

/// 1 つの図の GLSL と uniform の値（と、`with_values` なら基準の画素の値）
fn case_json(c: &Case, with_values: bool, max_iter_override: Option<u32>) -> String {
    let p: Params = c.params.iter().map(|(k, re, im)| (k.to_string(), C::new(*re, *im))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p));
    let complex: Vec<String> = c.complex.iter().map(|s| s.to_string()).collect();
    let gpu = escape_gpu_of_line(c.line, &p, &complex).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    // 基準の実装は、GPU と同じく f32 に丸めたスライダーの値で計算する（ジュリア集合は c の丸め 10⁻⁸ ほどで境目の画素の回数が変わる）
    let p32: Params = p.iter().map(|(k, v)| (k.clone(), C::new(f64::from(v.re as f32), f64::from(v.im as f32)))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p32));
    let rule = escape_rule_of_line(c.line, &p32).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let d = degree(&rule.step);
    let max_iter = max_iter_override.unwrap_or(rule.max_iter);
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"strict\":{},\"glsl\":\"{}\",\"maxIter\":{},\"radius\":{},\"degree\":{},\"values\":[{}],\"rect\":[{}],\"w\":{},\"h\":{}",
        esc(c.name),
        c.strict,
        esc(&gpu.glsl),
        max_iter,
        c.radius,
        d,
        nums(gpu.values.iter()),
        nums(c.rect.iter()),
        c.w,
        c.h
    );
    if with_values {
        let n = escape_raster(&rule, c.rect, c.w, c.h, max_iter, c.radius, 0);
        let nu = escape_raster(&rule, c.rect, c.w, c.h, max_iter, c.radius, d);
        let _ = write!(s, ",\"n\":[{}],\"nu\":[{}]", nums(n.nu.iter()), nums(nu.nu.iter()));
    }
    s.push('}');
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = CASES.iter().map(|c| case_json(c, true, None)).collect();
    // 1 コマの時間（16:9 の表示範囲・N = 1000）
    let timing = Case {
        name: "マンデルブロ集合 1920 × 1080・N = 1000",
        strict: false,
        defs: MANDELBROT,
        line: "@escape(z_0, 1000)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        radius: 256.0,
        rect: [-2.5, 1.0, -0.984375, 0.984375],
        w: 1920,
        h: 1080,
    };
    let json = format!("{{\"cases\":[{}],\"timing\":{}}}", cases.join(","), case_json(&timing, false, None));
    std::fs::write(&out, json).expect("書き出せない");
}
