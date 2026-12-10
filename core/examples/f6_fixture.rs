//! 一般化ニュートン法と収束の図の GPU の材質の比べるテスト（文書 3 の F6。`npm run test:gpu` の `tools/gpu-f6/check.mjs`）用:
//! 式ごとに、計算エンジンが作る GLSL（`fStart`・`fStep`）と uniform の値・根（収束先の点）、
//! 基準の実装（[`graph_core::fractal::newton_values`]・[`graph_core::fractal::converge_values`]）の画素ごとの番号・回数 $k$ を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example f6_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `root[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - 根は表示範囲から探す（[`graph_core::fractal::newton_roots`]・[`graph_core::fractal::converge_targets`]。画面と同じ）
//! - `own` は点ごとの収束（規則が座標を使う `converge`。材質の `uSelf`）
//! - `timing` は 1 コマの時間を測る図（$1920 \times 1080$ の Nova。基準の値は付けない）

use graph_core::eval::Params;
use graph_core::fractal::{
    converge_gpu_of_line, converge_rule_of_line, converge_targets, converge_values, newton_gpu_of_line, newton_roots, newton_rule_of_line, EscapeGpu,
    EscapeRule, NEWTON_EPS,
};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    /// 精度の確かめに使うか（番号の 99 % 以上の一致を求める）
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

const CUBIC: &str = "f(z) = z^3 - 1";
const NOVA: &str = "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) - 0.4\nz_0 = x + i y";

const CASES: &[Case] = &[
    Case {
        name: "z³ − 1・a = 1.7（複素数のスライダー。|1 − a| = 0.7）",
        strict: true,
        defs: CUBIC,
        line: "@newton(f, 100, a)",
        params: &[("a", 1.7, 0.0)],
        complex: &["a"],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "z³ − 1・a = 0.7 + 0.9i（同じ GLSL で uniform だけ変える。|1 − a| ≈ 0.949）",
        strict: true,
        defs: CUBIC,
        line: "@newton(f, 400, a)",
        params: &[("a", 0.7, 0.9)],
        complex: &["a"],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "(z − 1)²(z + 1)・a = 2（重根の修正ニュートン法）",
        strict: true,
        defs: "f(z) = (z - 1)^2 (z + 1)",
        line: "@newton(f, 100, 2)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "2 変数 (x³ − 3xy² − 1, 3x²y − y³)",
        strict: true,
        defs: "X(x, y) = x^3 - 3x y^2 - 1\nY(x, y) = 3x^2 y - y^3",
        line: "@newton((X, Y), 50)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    // 参考: 正則でない 2 変数の写像は、ヤコビ行列式が 0 になる所が曲線（4xy + 1 = 0）で、その近くの点は遠くへ飛んでから戻る。
    // 32 ビットでは飛んだ先で値があふれる・丸めの差が広がるので、着く・着かないが 1 割ほど違う（N を増やすと違いが増える）
    Case {
        name: "2 変数 (x² + y − 1, y² − x)",
        strict: false,
        defs: "X(x, y) = x^2 + y - 1\nY(x, y) = y^2 - x",
        line: "@newton((X, Y), 50)",
        params: &[],
        complex: &[],
        rect: [-2.0, 3.0, -2.0, 2.0],
        w: 160,
        h: 128,
    },
    Case {
        name: "Nova z − (z³ − 1)/(3z²) − 0.4 の converge（点 2 個・周期 2 の軌道 1 個）",
        strict: true,
        defs: NOVA,
        line: "@converge(z_0, 100)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
    },
    Case {
        name: "Nova のマンデルブロ集合の形（z₀ = 1・c = x + iy。点ごとの収束）",
        strict: true,
        defs: "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) + x + i y",
        line: "@converge(z_0, 100)",
        params: &[("z0", 1.0, 0.0)],
        complex: &[],
        rect: [-1.5, 1.0, -1.0, 1.0],
        w: 160,
        h: 128,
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

/// 行の GLSL と、基準の実装の規則・根・点ごとの収束か
fn build(c: &Case, p: &Params, p32: &Params) -> (EscapeGpu, EscapeRule, Vec<C>, bool) {
    let complex: Vec<String> = c.complex.iter().map(|s| s.to_string()).collect();
    let converge = c.line.starts_with("@converge");
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, p));
    let gpu = if converge { converge_gpu_of_line(c.line, p, &complex) } else { newton_gpu_of_line(c.line, p, &complex) };
    let gpu = gpu.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    // 基準の実装は、GPU と同じく f32 に丸めたスライダーの値で計算する
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, p32));
    if converge {
        let cr = converge_rule_of_line(c.line, p32).unwrap_or_else(|e| panic!("{}: {e}", c.name));
        let pts = if cr.own { Vec::new() } else { converge_targets(&cr.rule, c.rect).points };
        (gpu, cr.rule, pts, cr.own)
    } else {
        let nr = newton_rule_of_line(c.line, p32).unwrap_or_else(|e| panic!("{}: {e}", c.name));
        let roots = newton_roots(&nr, c.rect);
        (gpu, nr.rule, roots, false)
    }
}

/// 1 つの図の GLSL・uniform の値・根（と、`with_values` なら基準の画素の値）
fn case_json(c: &Case, with_values: bool) -> String {
    let p: Params = c.params.iter().map(|(k, re, im)| (k.to_string(), C::new(*re, *im))).collect();
    let p32: Params = p.iter().map(|(k, v)| (k.clone(), C::new(f64::from(v.re as f32), f64::from(v.im as f32)))).collect();
    let (gpu, rule, roots, own) = build(c, &p, &p32);
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"strict\":{},\"glsl\":\"{}\",\"maxIter\":{},\"eps\":{},\"own\":{},\"roots\":[{}],\"values\":[{}],\"rect\":[{}],\"w\":{},\"h\":{}",
        esc(c.name),
        c.strict,
        esc(&gpu.glsl),
        rule.max_iter,
        NEWTON_EPS,
        own,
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
        let v = converge_values(&rule, &roots, own, &xs, &ys, rule.max_iter);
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
        name: "Nova の converge 1920 × 1080・N = 100",
        strict: false,
        defs: NOVA,
        line: "@converge(z_0, 100)",
        params: &[],
        complex: &[],
        rect: [-2.0, 2.0, -1.125, 1.125],
        w: 1920,
        h: 1080,
    };
    let json = format!("{{\"cases\":[{}],\"timing\":{}}}", cases.join(","), case_json(&timing, false));
    std::fs::write(&out, json).expect("書き出せない");
}
