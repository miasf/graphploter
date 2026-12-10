//! 色の付け方の GPU の材質を比べるテスト（文書 3 の F8。`npm run test:gpu` の `tools/gpu-f8/check.mjs`）用:
//! 図ごとに、計算エンジンが作る GLSL（`fStart`・`fStep`）と uniform の値・根（収束先の点）、
//! 基準の実装（[`graph_core::fractal::escape_colors`]・[`graph_core::fractal::newton_colors`]）の画素ごとの記録 $[\text{領域}, a, b, c]$ を JSON に書き出す。
//! 色（記録 → 配色の表）は画面と同じ `web/src/lib/fractalColor.ts` の `shadeRecord` で検査の側が付ける。
//!
//! ```text
//! cargo run --profile fasttest --example f8_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の記録は `rec[4 (j w + i) .. 4 (j w + i) + 4]`（$j = 0$ が下端）。画素の中心で計算する（GPU の画素の中心と同じ点）
//! - `look` は画面の ⚙ の値（`FractalOptions` の形の JSON）。同じ GLSL・同じ `paint` の図は、検査の側でシェーダーを使い回す（配色・写し方は uniform だけ）
//! - スライダーの値は、GPU と同じく 32 ビットに丸めた値で基準を計算する（F2 の (8)）

use graph_core::eval::Params;
use graph_core::fractal::{
    converge_gpu_of_line, converge_rule_of_line, converge_targets, escape_colors, escape_gpu_of_line, escape_rule_of_line, newton_colors, newton_gpu_of_line,
    newton_roots, newton_rule_of_line, rule_degree, trap_seed, EscapeGpu, EscapeRule, InnerPaint, OuterPaint, Paint, TrapShape, NEWTON_EPS,
};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    defs: &'static str,
    line: &'static str,
    params: &'static [(&'static str, f64, f64)],
    complex: &'static [&'static str],
    rect: [f64; 4],
    w: usize,
    h: usize,
    radius: f64,
    paint: Paint,
    /// 広げた塗り方の材質（#define F_PAINT）で描くか
    extended: bool,
    /// 画面の ⚙ の値（FractalOptions の JSON）
    look: &'static str,
    /// 罠の点を計算エンジンの既定（trap_seed）にするか
    seed: bool,
}

const MANDEL: &str = "z_(n+1) = z_(n)^2 + x + i y";
const MANDEL_RECT: [f64; 4] = [-2.2, 0.8, -1.2, 1.2];
const NOVA: &str = "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) - 0.4\nz_0 = x + i y";

fn p() -> Paint {
    Paint::default()
}

fn cases() -> Vec<Case> {
    let esc = |name, look, paint: Paint, extended| Case {
        name,
        defs: MANDEL,
        line: "@escape(z_0, 256)",
        params: &[("z0", 0.0, 0.0)],
        complex: &[],
        rect: MANDEL_RECT,
        w: 160,
        h: 120,
        radius: 256.0,
        paint,
        extended,
        look,
        seed: false,
    };
    vec![
        esc("回数・色相の環（既定）", "{}", p(), false),
        esc("回数・淡い青・対数・端で止める", "{\"palette\":\"paleblue\",\"log\":true,\"clamp\":true,\"period\":64}", p(), false),
        esc("回数・炎・段 6・逆・輪郭", "{\"palette\":\"fire\",\"steps\":6,\"reverse\":true,\"outline\":0.6,\"shift\":0.3}", p(), false),
        esc("回数・自分の配色（3 色）", "{\"palette\":{\"name\":\"試し\",\"stops\":[[0,\"#102030\"],[0.4,\"#ff8800\"],[1,\"#e0f0ff\"]]}}", p(), false),
        esc("RGB の周期（1, 2, 3・周期 256）", "{\"outer\":\"rgb\",\"period\":256}", p(), false),
        esc("軌道の罠・点 0", "{\"outer\":\"trap\",\"palette\":\"sea\"}", Paint { outer: OuterPaint::Trap, ..p() }, true),
        esc(
            "軌道の罠・十字・帯 3",
            "{\"outer\":\"trap\",\"trap\":\"cross\",\"bands\":3,\"palette\":\"metal\"}",
            Paint { outer: OuterPaint::Trap, trap: TrapShape::Cross, ..p() },
            true,
        ),
        esc("縞の平均 s = 5", "{\"outer\":\"stripe\",\"palette\":\"viridis\"}", Paint { outer: OuterPaint::Stripe, ..p() }, true),
        esc("偏角で 2 色", "{\"outer\":\"binary\",\"palette\":\"gray\"}", Paint { outer: OuterPaint::Binary, ..p() }, true),
        esc("内側 |z_N|", "{\"inner\":\"modulus\",\"insidePalette\":\"magma\"}", Paint { inner: InnerPaint::Modulus, ..p() }, true),
        esc("内側 偏角", "{\"inner\":\"arg\"}", Paint { inner: InnerPaint::Arg, ..p() }, true),
        esc("内側 周期", "{\"inner\":\"period\",\"insidePalette\":\"rainbow\"}", Paint { inner: InnerPaint::Period, ..p() }, true),
        Case {
            name: "ジュリア集合 c = −0.12 + 0.75i・罠の点は既定（z = 0 から回した点）",
            defs: "z_(n+1) = z_(n)^2 + c\nz_0 = x + i y",
            line: "@escape(z_0, 256)",
            params: &[("c", -0.12, 0.75)],
            complex: &["c"],
            rect: [-1.6, 1.6, -1.2, 1.2],
            w: 160,
            h: 120,
            radius: 256.0,
            paint: Paint { outer: OuterPaint::Trap, ..p() },
            extended: true,
            look: "{\"outer\":\"trap\",\"palette\":\"sunset\"}",
            seed: true,
        },
        Case {
            name: "ニュートン法 z³ − 1・根の色（既定）",
            defs: "f(z) = z^3 - 1",
            line: "@newton(f, 50)",
            params: &[],
            complex: &[],
            rect: [-2.0, 2.0, -1.5, 1.5],
            w: 160,
            h: 120,
            radius: 0.0,
            paint: p(),
            extended: false,
            look: "{}",
            seed: false,
        },
        Case {
            name: "ニュートン法 z³ − 1・森・段の輪郭",
            defs: "f(z) = z^3 - 1",
            line: "@newton(f, 50)",
            params: &[],
            complex: &[],
            rect: [-2.0, 2.0, -1.5, 1.5],
            w: 160,
            h: 120,
            radius: 0.0,
            paint: p(),
            extended: true,
            look: "{\"palette\":\"forest\",\"outline\":0.8}",
            seed: false,
        },
        Case {
            name: "ニュートン法 z³ − 2z + 2・領域の種類（周期 2 の軌道）",
            defs: "f(z) = z^3 - 2z + 2",
            line: "@newton(f, 60)",
            params: &[],
            complex: &[],
            rect: [-2.0, 2.0, -1.5, 1.5],
            w: 160,
            h: 120,
            radius: 0.0,
            paint: Paint { regions: true, ..p() },
            extended: true,
            look: "{\"regions\":true}",
            seed: false,
        },
        Case {
            name: "Nova z − (z³ − 1)/(3z²) − 0.4・収束の回数・淡い青",
            defs: NOVA,
            line: "@converge(z_0, 100)",
            params: &[],
            complex: &[],
            rect: [-2.0, 2.0, -1.5, 1.5],
            w: 160,
            h: 120,
            radius: 0.0,
            paint: p(),
            extended: true,
            look: "{\"speed\":true,\"palette\":\"paleblue\",\"period\":24}",
            seed: false,
        },
        Case {
            name: "Nova のマンデルブロ集合の形・領域の種類（点ごとの収束）",
            defs: "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) + x + i y",
            line: "@converge(z_0, 100)",
            params: &[("z0", 1.0, 0.0)],
            complex: &[],
            rect: [-1.5, 1.0, -1.0, 1.0],
            w: 160,
            h: 128,
            radius: 0.0,
            paint: Paint { regions: true, ..p() },
            extended: true,
            look: "{\"regions\":true,\"speed\":true,\"palette\":\"neon\"}",
            seed: false,
        },
    ]
}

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

enum Kind {
    Escape { degree: u32 },
    Newton { roots: Vec<C>, own: bool, groups: Option<Vec<u32>> },
}

fn build(c: &Case, p: &Params, p32: &Params) -> (EscapeGpu, EscapeRule, Kind) {
    let complex: Vec<String> = c.complex.iter().map(|s| s.to_string()).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, p));
    let gpu = if c.line.starts_with("@converge") {
        converge_gpu_of_line(c.line, p, &complex)
    } else if c.line.starts_with("@newton") {
        newton_gpu_of_line(c.line, p, &complex)
    } else {
        escape_gpu_of_line(c.line, p, &complex)
    };
    let gpu = gpu.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, p32));
    if c.line.starts_with("@converge") {
        let cr = converge_rule_of_line(c.line, p32).unwrap();
        let (pts, groups) = if cr.own {
            (Vec::new(), None)
        } else {
            let at = converge_targets(&cr.rule, c.rect);
            (at.points, Some(at.group))
        };
        (gpu, cr.rule, Kind::Newton { roots: pts, own: cr.own, groups })
    } else if c.line.starts_with("@newton") {
        let nr = newton_rule_of_line(c.line, p32).unwrap();
        let roots = newton_roots(&nr, c.rect);
        (gpu, nr.rule, Kind::Newton { roots, own: false, groups: None })
    } else {
        let rule = escape_rule_of_line(c.line, p32).unwrap();
        let degree = rule_degree(&rule);
        (gpu, rule, Kind::Escape { degree })
    }
}

fn case_json(c: &Case) -> String {
    let p: Params = c.params.iter().map(|(k, re, im)| (k.to_string(), C::new(*re, *im))).collect();
    let p32: Params = p.iter().map(|(k, v)| (k.clone(), C::new(f64::from(v.re as f32), f64::from(v.im as f32)))).collect();
    let (gpu, rule, kind) = build(c, &p, &p32);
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
    let mut paint = c.paint;
    let seed = if c.seed { trap_seed(&rule) } else { None };
    if let Some(s) = seed {
        // GPU には 32 ビットで渡るので、基準も同じ値の罠の点で数える
        paint.trap_point = C::new(f64::from(s.re as f32), f64::from(s.im as f32));
    }
    let mut s = String::new();
    let (rec, extra) = match &kind {
        Kind::Escape { degree } => {
            let rec = escape_colors(&rule, &xs, &ys, rule.max_iter, c.radius, *degree, &paint);
            (rec, format!("\"kind\":\"escape\",\"radius\":{},\"degree\":{}", c.radius, degree))
        }
        Kind::Newton { roots, own, groups } => {
            let rec = newton_colors(&rule, roots, *own, &xs, &ys, rule.max_iter, &paint);
            let count = groups.as_ref().map_or(roots.len(), |g| g.iter().max().map_or(0, |m| *m as usize + 1));
            let hues: Vec<f64> = match groups {
                Some(g) => g.iter().map(|&k| f64::from(k) / count.max(1) as f64).collect(),
                None => (0..roots.len()).map(|k| k as f64 / roots.len().max(1) as f64).collect(),
            };
            (
                rec,
                format!(
                    "\"kind\":\"newton\",\"eps\":{},\"own\":{},\"roots\":[{}],\"hues\":[{}]",
                    NEWTON_EPS,
                    own,
                    nums(roots.iter().flat_map(|z| [z.re, z.im])),
                    nums(hues.iter())
                ),
            )
        }
    };
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"glsl\":\"{}\",\"maxIter\":{},\"values\":[{}],\"rect\":[{}],\"w\":{},\"h\":{},\"paint\":{},\"look\":{},\"trap0\":{},{},\"rec\":[{}]}}",
        esc(c.name),
        esc(&gpu.glsl),
        rule.max_iter,
        nums(gpu.values.iter()),
        nums(c.rect.iter()),
        c.w,
        c.h,
        c.extended,
        c.look,
        seed.map_or("null".to_string(), |z| format!("[{},{}]", z.re, z.im)),
        extra,
        nums(rec.iter().flat_map(|r| r.iter().copied()))
    );
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = cases().iter().map(case_json).collect();
    std::fs::write(&out, format!("{{\"cases\":[{}]}}", cases.join(","))).expect("書き出せない");
}
