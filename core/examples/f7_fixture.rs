//! 組・2 項の漸化式の GPU の材質の比べるテスト（文書 3 の F7。`npm run test:gpu` の `tools/gpu-f7/check.mjs`）用:
//! 式ごとに、計算エンジンが作る GLSL（1 レーンなら `fStart`・`fStep`、2 レーンなら `iStart`・`iStep` と `F_STATE4`）と uniform の値、
//! 基準の実装（[`graph_core::fractal::escape_raster`]・[`graph_core::fractal::converge_values`]）の画素ごとの値を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example f7_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `n[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - `kind` は `escape`（回数 $n$ と $\nu$）か `converge`（根の番号・回数 $k$・$\nu$）
//! - `same` は、GPU の値が画素ごとに同じであるべき別の図の番号（組と、実部・虚部で書き直した 1 本の式）。無ければ $-1$

use graph_core::eval::Params;
use graph_core::fractal::{
    converge_gpu_of_line, converge_rule_of_line, converge_targets, converge_values, escape_gpu_of_line, escape_raster, escape_rule_of_line,
    rule_degree, NEWTON_EPS,
};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    /// 精度の確かめに使うか（99 % 以上の一致を求める）
    strict: bool,
    defs: &'static str,
    line: &'static str,
    /// スライダー（名前, 実部, 虚部）
    params: &'static [(&'static str, f64, f64)],
    rect: [f64; 4],
    w: usize,
    h: usize,
    /// GPU の値が画素ごとに同じであるべき図の番号（-1 なら無い）
    same: i32,
}

const PAIR: &str = "u_(n+1) = -abs(u_(n)) u_(n) - v_(n)^2 + x\nv_(n+1) = 2 u_(n) v_(n) + y";
const ONE: &str = "z_(n+1) = -abs(Re(z_(n))) Re(z_(n)) - Im(z_(n))^2 + x + i (2 Re(z_(n)) Im(z_(n)) + y)";
const FOUR: &str = "a_(n+1) = a_(n)^2 - b_(n)^2 + x + 0.2 c_(n)\nb_(n+1) = 2 a_(n) b_(n) + y + 0.2 d_(n)\nc_(n+1) = 0.5 a_(n)\nd_(n+1) = 0.5 b_(n)";
const TWO_TERM: &str = "z_(n+1) = z_(n)^2 + 0.3 z_(n-1) + x + i y";
const SECANT: &str = "f(z) = z^3 - 1\nz_(n+1) = z_(n) - f(z_(n)) (z_(n) - z_(n-1)) / (f(z_(n)) - f(z_(n-1)))\nz_0 = x + i y\nz_1 = x + i y + 0.01";

const CASES: &[Case] = &[
    Case {
        name: "組 u_{n+1} = −|u|u − v² + x・v_{n+1} = 2uv + y（N = 100・1 レーン）",
        strict: true,
        defs: PAIR,
        line: "@escape(u_0, v_0, 100)",
        params: &[("u0", 0.0, 0.0), ("v0", 0.0, 0.0)],
        rect: [-2.5, 1.5, -2.0, 1.0],
        w: 160,
        h: 120,
        same: 1,
    },
    Case {
        name: "同じ写像を実部・虚部で書き直した 1 本の式（N = 100）",
        strict: true,
        defs: ONE,
        line: "@escape(z_0, 100)",
        params: &[("z0", 0.0, 0.0)],
        rect: [-2.5, 1.5, -2.0, 1.0],
        w: 160,
        h: 120,
        same: -1,
    },
    Case {
        name: "4 本の組 (a, b, c, d)（N = 100・vec4）",
        strict: true,
        defs: FOUR,
        line: "@escape(a_0, b_0, c_0, d_0, 100)",
        params: &[("a0", 0.0, 0.0), ("b0", 0.0, 0.0), ("c0", 0.0, 0.0), ("d0", 0.0, 0.0)],
        rect: [-2.2, 1.0, -1.2, 1.2],
        w: 160,
        h: 120,
        same: -1,
    },
    Case {
        name: "2 項の漸化式 z_{n+1} = z_n² + 0.3 z_{n−1} + c（N = 100・vec4）",
        strict: true,
        defs: TWO_TERM,
        line: "@escape(z_0, 100)",
        params: &[("z0", 0.0, 0.0), ("z1", 0.0, 0.0)],
        rect: [-2.2, 1.0, -1.2, 1.2],
        w: 160,
        h: 120,
        same: -1,
    },
    Case {
        name: "割線法 z³ − 1 の converge（N = 60・vec4・止まった状態を保つ）",
        strict: true,
        defs: SECANT,
        line: "@converge(z_0, 60)",
        params: &[],
        rect: [-2.0, 2.0, -1.5, 1.5],
        w: 160,
        h: 120,
        same: -1,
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

fn case_json(c: &Case) -> String {
    let p: Params = c.params.iter().map(|(k, re, im)| (k.to_string(), C::new(*re, *im))).collect();
    let converge = c.line.starts_with("@converge");
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p));
    let gpu = if converge { converge_gpu_of_line(c.line, &p, &[]) } else { escape_gpu_of_line(c.line, &p, &[]) };
    let gpu = gpu.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let [x0, x1, y0, y1] = c.rect;
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"kind\":\"{}\",\"strict\":{},\"same\":{},\"glsl\":\"{}\",\"values\":[{}],\"rect\":[{}],\"w\":{},\"h\":{}",
        esc(c.name),
        if converge { "converge" } else { "escape" },
        c.strict,
        c.same,
        esc(&gpu.glsl),
        nums(gpu.values.iter()),
        nums(c.rect.iter()),
        c.w,
        c.h
    );
    if converge {
        let cr = converge_rule_of_line(c.line, &p).unwrap_or_else(|e| panic!("{}: {e}", c.name));
        let pts = if cr.own { Vec::new() } else { converge_targets(&cr.rule, c.rect).points };
        let (dx, dy) = ((x1 - x0) / c.w as f64, (y1 - y0) / c.h as f64);
        let mut xs = Vec::with_capacity(c.w * c.h);
        let mut ys = Vec::with_capacity(c.w * c.h);
        for j in 0..c.h {
            for i in 0..c.w {
                xs.push(x0 + (i as f64 + 0.5) * dx);
                ys.push(y0 + (j as f64 + 0.5) * dy);
            }
        }
        let v = converge_values(&cr.rule, &pts, cr.own, &xs, &ys, cr.rule.max_iter);
        let _ = write!(
            s,
            ",\"maxIter\":{},\"eps\":{},\"own\":{},\"roots\":[{}],\"root\":[{}],\"count\":[{}],\"nu\":[{}]",
            cr.rule.max_iter,
            NEWTON_EPS,
            cr.own,
            nums(pts.iter().flat_map(|z| [z.re, z.im])),
            nums(v.root.iter()),
            nums(v.count.iter()),
            nums(v.nu.iter())
        );
    } else {
        let rule = escape_rule_of_line(c.line, &p).unwrap_or_else(|e| panic!("{}: {e}", c.name));
        let d = rule_degree(&rule);
        let radius = 256.0;
        let n = escape_raster(&rule, c.rect, c.w, c.h, rule.max_iter, radius, 0);
        let nu = escape_raster(&rule, c.rect, c.w, c.h, rule.max_iter, radius, d);
        let _ = write!(
            s,
            ",\"maxIter\":{},\"radius\":{},\"degree\":{},\"n\":[{}],\"nu\":[{}]",
            rule.max_iter,
            radius,
            d,
            nums(n.nu.iter()),
            nums(nu.nu.iter())
        );
    }
    s.push('}');
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = CASES.iter().map(case_json).collect();
    std::fs::write(&out, format!("{{\"cases\":[{}]}}", cases.join(","))).expect("書き出せない");
}
