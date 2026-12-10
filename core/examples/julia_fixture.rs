//! ジュリア集合の小窓の材質の比べるテスト（文書 3 の F4。`npm run test:gpu` の `tools/gpu-f4/check.mjs`）用:
//! マンデルブロ集合の形の行ごとに、計算エンジンが作る GLSL（F2 と同じ `fStart`・`fStep`。[`graph_core::fractal::escape_gpu_of_line`]）と uniform の値、
//! 小窓の点 $c$、基準の実装（[`graph_core::fractal::julia_raster`]: 初項 $z_0 = $ 画素・規則の座標 $= c$）の画素ごとの回数 $n$（整数）と $\nu$ を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example julia_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `n[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - $c$ とスライダーは、GPU と同じく 32 ビットに丸めた値で基準を計算する
//! - `timing` は小窓の 1 コマの時間を測る図（$240 \times 180$・$480 \times 360$（画素密度 2）・$N = 1000$。基準の値は付けない）

use graph_core::eval::Params;
use graph_core::fractal::{degree, escape_gpu_of_line, escape_rule_of_line, julia_raster};
use num_complex::Complex64 as C;
use std::fmt::Write;

const MANDELBROT: &str = "z_(n+1) = z_(n)^2 + x + i y";
/// 小窓の表示範囲（文書 3 の F4。[−2, 2] × [−1.5, 1.5] に固定）
const WINDOW: [f64; 4] = [-2.0, 2.0, -1.5, 1.5];

struct Case {
    name: &'static str,
    /// 精度の確かめに使うか（99 % 以上の一致を求める）
    strict: bool,
    defs: &'static str,
    max_iter: u32,
    /// 小窓の点 c
    c: (f64, f64),
    rect: [f64; 4],
    w: usize,
    h: usize,
}

const CASES: &[Case] = &[
    Case { name: "c = −1（N = 256）", strict: true, defs: MANDELBROT, max_iter: 256, c: (-1.0, 0.0), rect: WINDOW, w: 160, h: 120 },
    Case { name: "c = −0.123 + 0.745i（同じ GLSL）", strict: true, defs: MANDELBROT, max_iter: 256, c: (-0.123, 0.745), rect: WINDOW, w: 160, h: 120 },
    Case { name: "c = 0.285 + 0.01i（同じ GLSL）", strict: true, defs: MANDELBROT, max_iter: 256, c: (0.285, 0.01), rect: WINDOW, w: 160, h: 120 },
    Case { name: "c = 0.5（外の点。粉のようにばらばら）", strict: true, defs: MANDELBROT, max_iter: 256, c: (0.5, 0.0), rect: WINDOW, w: 160, h: 120 },
    Case { name: "c = −1 の拡大（[−0.5, 0.5] × [−0.375, 0.375]）", strict: true, defs: MANDELBROT, max_iter: 256, c: (-1.0, 0.0), rect: [-0.5, 0.5, -0.375, 0.375], w: 160, h: 120 },
    Case { name: "マルチブロ z³ + c・c = 0.4i（N = 128）", strict: true, defs: "z_(n+1) = z_(n)^3 + x + i y", max_iter: 128, c: (0.0, 0.4), rect: WINDOW, w: 160, h: 120 },
    Case { name: "トリコーン conj(z)² + c・c = −0.6 + 0.3i（N = 128）", strict: true, defs: "z_(n+1) = conj(z_(n))^2 + x + i y", max_iter: 128, c: (-0.6, 0.3), rect: WINDOW, w: 160, h: 120 },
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
fn case_json(c: &Case, with_values: bool) -> String {
    let p: Params = [("z0".to_string(), C::new(0.0, 0.0))].into_iter().collect();
    let line = format!("@escape(z_0, {})", c.max_iter);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p));
    let gpu = escape_gpu_of_line(&line, &p, &[]).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let rule = escape_rule_of_line(&line, &p).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let d = degree(&rule.step);
    // GPU の uniform は 32 ビット
    let c32 = C::new(f64::from(c.c.0 as f32), f64::from(c.c.1 as f32));
    let radius = 256.0;
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"strict\":{},\"glsl\":\"{}\",\"maxIter\":{},\"radius\":{},\"degree\":{},\"values\":[{}],\"c\":[{},{}],\"rect\":[{}],\"w\":{},\"h\":{}",
        esc(c.name),
        c.strict,
        esc(&gpu.glsl),
        c.max_iter,
        radius,
        d,
        nums(gpu.values.iter()),
        c.c.0,
        c.c.1,
        nums(c.rect.iter()),
        c.w,
        c.h
    );
    if with_values {
        let n = julia_raster(&rule, c32, c.rect, c.w, c.h, c.max_iter, radius, 0);
        let nu = julia_raster(&rule, c32, c.rect, c.w, c.h, c.max_iter, radius, d);
        let _ = write!(s, ",\"n\":[{}],\"nu\":[{}]", nums(n.nu.iter()), nums(nu.nu.iter()));
    }
    s.push('}');
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = CASES.iter().map(|c| case_json(c, true)).collect();
    // 小窓の 1 コマの時間（N = 1000。内側の多い c = −1 と、うさぎ c = −0.123 + 0.745i。CSS の 240 × 180 と、画素密度 2 の 480 × 360）
    let mut timing = Vec::new();
    for (w, h) in [(240, 180), (480, 360)] {
        for (name, cc) in [("c = −1", (-1.0, 0.0)), ("c = −0.123 + 0.745i", (-0.123, 0.745))] {
            let label: &'static str = Box::leak(format!("小窓 {w} × {h}・N = 1000・{name}").into_boxed_str());
            timing.push(case_json(&Case { name: label, strict: false, defs: MANDELBROT, max_iter: 1000, c: cc, rect: WINDOW, w, h }, false));
        }
    }
    let json = format!("{{\"cases\":[{}],\"timing\":[{}]}}", cases.join(","), timing.join(","));
    std::fs::write(&out, json).expect("書き出せない");
}
