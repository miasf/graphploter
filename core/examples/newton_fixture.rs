//! ニュートン法の図の GPU の材質の比べるテスト（文書 3 の F3。`npm run test:gpu` の `tools/gpu-f3/check.mjs`）用:
//! 式ごとに、計算エンジンが作る GLSL（`fStart`・`fStep`。[`graph_core::fractal::newton_gpu_of_line`]）と uniform の値・根、
//! 基準の実装（[`graph_core::fractal::newton_values`]）の画素ごとの根の番号・回数 $k$ を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example newton_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `root[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - 根は表示範囲から探す（[`graph_core::fractal::newton_roots`]。画面と同じ）
//! - `timing` は 1 コマの時間を測る図（$1920 \times 1080$ の $z^3 - 1$。基準の値は付けない）

use graph_core::eval::Params;
use graph_core::fractal::{newton_gpu_of_line, newton_roots, newton_rule_of_line, newton_values, NEWTON_EPS};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    /// 精度の確かめに使うか（根の番号の 99 % 以上の一致を求める）
    strict: bool,
    defs: &'static str,
    line: &'static str,
    /// スライダー（名前, 実部, 虚部）と、複素数のスライダーの名前
    params: &'static [(&'static str, f64, f64)],
    complex: &'static [&'static str],
    rect: [f64; 4],
    w: usize,
    h: usize,
}

const CASES: &[Case] = &[
    Case {
        name: "z³ − 1（N = 50）",
        strict: true,
        defs: "f(z) = z^3 - 1",
        line: "@newton(f, 50)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − 1 の境目の拡大（[−0.85, −0.75] × [−0.0375, 0.0375]。−2^(−1/3) の近く）",
        strict: true,
        defs: "f(z) = z^3 - 1",
        line: "@newton(f, 50)",
        params: &[],
        complex: &[],
        rect: [-0.85, -0.75, -0.0375, 0.0375],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − a（a = 1。スライダー）",
        strict: true,
        defs: "f(z) = z^3 - a",
        line: "@newton(f, 50)",
        params: &[("a", 1.0, 0.0)],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − a（a = 8。同じ GLSL で uniform だけ変える）",
        strict: true,
        defs: "f(z) = z^3 - a",
        line: "@newton(f, 50)",
        params: &[("a", 8.0, 0.0)],
        complex: &[],
        rect: [-4.0, 4.0, -3.0, 3.0],
        w: 160,
        h: 120,
    },
    Case {
        name: "z⁵ − 1（N = 80）",
        strict: true,
        defs: "f(z) = z^5 - 1",
        line: "@newton(f, 80)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − 2z + 2（0 の近くは周期 2 で着かない）",
        strict: true,
        defs: "f(z) = z^3 - 2z + 2",
        line: "@newton(f, 50)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − c（複素数のスライダー c = 1 + i）",
        strict: true,
        defs: "f(z) = z^3 - c",
        line: "@newton(f, 50)",
        params: &[("c", 1.0, 1.0)],
        complex: &["c"],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "sin z（N = 50）",
        strict: true,
        defs: "f(z) = sin(z)",
        line: "@newton(f, 50)",
        params: &[],
        complex: &[],
        rect: [-4.0, 4.0, -3.0, 3.0],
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

/// 1 つの図の GLSL・uniform の値・根（と、`with_values` なら基準の画素の値）
fn case_json(c: &Case, with_values: bool) -> String {
    let p: Params = c.params.iter().map(|(k, re, im)| (k.to_string(), C::new(*re, *im))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p));
    let complex: Vec<String> = c.complex.iter().map(|s| s.to_string()).collect();
    let gpu = newton_gpu_of_line(c.line, &p, &complex).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    // 基準の実装は、GPU と同じく f32 に丸めたスライダーの値で計算する
    let p32: Params = p.iter().map(|(k, v)| (k.clone(), C::new(f64::from(v.re as f32), f64::from(v.im as f32)))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p32));
    let rule = newton_rule_of_line(c.line, &p32).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let roots = newton_roots(&rule, c.rect);
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"strict\":{},\"glsl\":\"{}\",\"maxIter\":{},\"eps\":{},\"roots\":[{}],\"values\":[{}],\"rect\":[{}],\"w\":{},\"h\":{}",
        esc(c.name),
        c.strict,
        esc(&gpu.glsl),
        rule.rule.max_iter,
        NEWTON_EPS,
        nums(roots.iter().flat_map(|z| [z.re, z.im])),
        nums(gpu.values.iter()),
        nums(c.rect.iter()),
        c.w,
        c.h
    );
    if with_values {
        let [x0, x1, y0, y1] = c.rect;
        let (dx, dy) = ((x1 - x0) / c.w as f64, (y1 - y0) / c.h as f64);
        let mut xs = Vec::with_capacity(c.w * c.h);
        let mut ys = Vec::with_capacity(c.w * c.h);
        for j in 0..c.h {
            for i in 0..c.w {
                xs.push(x0 + (i as f64 + 0.5) * dx);
                ys.push(y0 + (j as f64 + 0.5) * dy);
            }
        }
        let v = newton_values(&rule.rule, &roots, &xs, &ys, rule.rule.max_iter);
        let _ = write!(s, ",\"root\":[{}],\"count\":[{}],\"nu\":[{}]", nums(v.root.iter()), nums(v.count.iter()), nums(v.nu.iter()));
    }
    s.push('}');
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = CASES.iter().map(|c| case_json(c, true)).collect();
    // 1 コマの時間（16:9 の表示範囲）
    let timing = Case {
        name: "z³ − 1 1920 × 1080・N = 50",
        strict: false,
        defs: "f(z) = z^3 - 1",
        line: "@newton(f, 50)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.125, 1.125],
        w: 1920,
        h: 1080,
    };
    let json = format!("{{\"cases\":[{}],\"timing\":{}}}", cases.join(","), case_json(&timing, false));
    std::fs::write(&out, json).expect("書き出せない");
}
