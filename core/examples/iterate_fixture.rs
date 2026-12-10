//! 点の群を動かす材質の比べるテスト（文書 3 の F5。`npm run test:gpu` の `tools/gpu-f5/check.mjs`）用:
//! 式ごとに、計算エンジンが作る GLSL（`fStart`・`fStep`）と uniform の値、始めの点の範囲と数、
//! 基準の実装（[`graph_core::fractal::iterate_positions`]）の回数 $t = 0, 1, 2, 5, 10$ の点の位置を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example iterate_fixture -- <出力先.json>
//! ```
//!
//! - 点 $i = j\,n_x + c$ の位置は `pos[t の番号][2 i]`・`[2 i + 1]`（有限でない点は null）。並びは画面の材質と同じ（`iterate_grid`）
//! - `view` は表示範囲（差の物差しと、4 倍の外の点を描かない判定に使う）
//! - `timing` は 1 コマの時間を測る図（6.5 万点・$N = 40$ の $z^3 - 1$ のニュートン法。基準の値は付けない）

use graph_core::eval::Params;
use graph_core::fractal::{iterate_gpu_of_line, iterate_grid, iterate_positions, iterate_rule_of_line, newton_gpu_of_line, newton_rule_of_line, IterMap, IterShape};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    /// 位置の 99 % 以上の一致を求めるか（false は参考。軌道がカオス的で 32 ビットの丸めの差が広がる式）
    strict: bool,
    defs: &'static str,
    line: &'static str,
    params: &'static [(&'static str, f64)],
    /// 始めの点の範囲・横と縦の数・表示範囲
    rect: [f64; 4],
    nx: usize,
    ny: usize,
    view: [f64; 4],
}

const TS: [u32; 5] = [0, 1, 2, 5, 10];

const CASES: &[Case] = &[
    Case {
        name: "z³ − 1 のニュートン法（[−1, 1]²）",
        strict: true,
        defs: "f(z) = z^3 - 1",
        line: "@newton(f, 40)",
        params: &[],
        rect: [-1.0, 1.0, -1.0, 1.0],
        nx: 128,
        ny: 128,
        view: [-2.0, 2.0, -2.0, 2.0],
    },
    Case {
        name: "g(z) = z² − 1（iterate）",
        strict: true,
        defs: "g(z) = z^2 - 1",
        line: "@iterate(g, 40)",
        params: &[],
        rect: [-1.5, 1.5, -1.0, 1.0],
        nx: 150,
        ny: 100,
        view: [-2.0, 2.0, -1.5, 1.5],
    },
    Case {
        name: "g(z) = z² + a（a = −1。スライダー）",
        strict: true,
        defs: "g(z) = z^2 + a",
        line: "@iterate(g, 40)",
        params: &[("a", -1.0)],
        rect: [-1.5, 1.5, -1.0, 1.0],
        nx: 150,
        ny: 100,
        view: [-2.0, 2.0, -1.5, 1.5],
    },
    Case {
        name: "エノン写像 (1 − 1.4x² + y, 0.3x)（平面の写像）",
        strict: true,
        defs: "h(x, y) = (1 - 1.4 x^2 + y, 0.3 x)",
        line: "@iterate(h, 40)",
        params: &[],
        rect: [-1.0, 1.0, -0.3, 0.3],
        nx: 128,
        ny: 64,
        view: [-2.0, 2.0, -1.0, 1.0],
    },
    // 文書 3 の F7: 初項で書いた漸化式（前の 2 項を使う割線法は状態が vec4・止まった点はそのまま）と、組 (u_n, v_n) の状態
    Case {
        name: "割線法 z³ − 1（z_0 = q・z_1 = q + 0.01。2 項の漸化式・vec4。収束しない周期の軌道の近くで 32 ビットの丸めの差が広がる）",
        strict: false,
        defs: "f(z) = z^3 - 1\nz_(n+1) = z_(n) - f(z_(n)) (z_(n) - z_(n-1)) / (f(z_(n)) - f(z_(n-1)))\nz_0 = x + i y\nz_1 = x + i y + 0.01",
        line: "@iterate(z_0, 40)",
        params: &[],
        rect: [-1.5, 1.5, -1.5, 1.5],
        nx: 128,
        ny: 128,
        view: [-2.0, 2.0, -2.0, 2.0],
    },
    Case {
        name: "2 項の漸化式 z_{n+1} = 0.6 z_n − 0.3 z_{n−1} + 0.2 z_n²（z_0 = q・z_1 = q/2。vec4）",
        strict: true,
        defs: "z_(n+1) = 0.6 z_(n) - 0.3 z_(n-1) + 0.2 z_(n)^2\nz_0 = x + i y\nz_1 = (x + i y) / 2",
        line: "@iterate(z_0, 40)",
        params: &[],
        rect: [-1.5, 1.5, -1.5, 1.5],
        nx: 128,
        ny: 128,
        view: [-2.0, 2.0, -2.0, 2.0],
    },
    Case {
        name: "組 u_{n+1} = −|u|u − v² + 0.4・v_{n+1} = 2uv − 0.6（u_0 = x・v_0 = y）",
        strict: true,
        defs: "u_(n+1) = -abs(u_(n)) u_(n) - v_(n)^2 + 0.4\nv_(n+1) = 2 u_(n) v_(n) - 0.6\nu_0 = x\nv_0 = y",
        line: "@iterate(u_0, v_0, 40)",
        params: &[],
        rect: [-1.5, 1.5, -1.0, 1.0],
        nx: 150,
        ny: 100,
        view: [-2.0, 2.0, -1.5, 1.5],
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

/// 1 つの図の GLSL・uniform の値（と、`with_values` なら基準の位置）
fn case_json(c: &Case, with_values: bool) -> String {
    let p: Params = c.params.iter().map(|(k, v)| (k.to_string(), C::new(*v, 0.0))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p));
    let newton = c.line.starts_with("@newton");
    let gpu = if newton { newton_gpu_of_line(c.line, &p, &[]) } else { iterate_gpu_of_line(c.line, &p, &[]) }.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    // 基準の実装は、GPU と同じく f32 に丸めたスライダーの値で計算する
    let p32: Params = p.iter().map(|(k, v)| (k.clone(), C::new(f64::from(v.re as f32), f64::from(v.im as f32)))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(c.defs, &p32));
    let map: IterMap = if newton {
        IterMap::from_rule(&newton_rule_of_line(c.line, &p32).unwrap().rule, IterShape::Complex)
    } else {
        iterate_rule_of_line(c.line, &p32).unwrap()
    };
    let mut s = String::new();
    let _ = write!(
        s,
        "{{\"name\":\"{}\",\"strict\":{},\"glsl\":\"{}\",\"steps\":{},\"values\":[{}],\"rect\":[{}],\"nx\":{},\"ny\":{},\"view\":[{}],\"ts\":[{}]",
        esc(c.name),
        c.strict,
        esc(&gpu.glsl),
        map.max_iter,
        nums(gpu.values.iter()),
        nums(c.rect.iter()),
        c.nx,
        c.ny,
        nums(c.view.iter()),
        nums(TS.iter())
    );
    if with_values {
        let (xs, ys) = iterate_grid(c.rect, c.nx, c.ny);
        // GPU の始めの点は 32 ビットで作るので、基準も 32 ビットに丸めた点から始める
        let xs: Vec<f64> = xs.iter().map(|&v| f64::from(v as f32)).collect();
        let ys: Vec<f64> = ys.iter().map(|&v| f64::from(v as f32)).collect();
        let n = xs.len();
        let all = iterate_positions(&map, &xs, &ys, *TS.iter().max().unwrap()).unwrap();
        let pos: Vec<String> = TS
            .iter()
            .map(|&t| {
                let k = t as usize;
                let v = &all[2 * k * n..2 * (k + 1) * n];
                format!("[{}]", v.iter().map(|x| if x.is_finite() { x.to_string() } else { "null".into() }).collect::<Vec<_>>().join(","))
            })
            .collect();
        let _ = write!(s, ",\"pos\":[{}]", pos.join(","));
    }
    s.push('}');
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("出力先の JSON のパスを渡してください");
    let cases: Vec<String> = CASES.iter().map(|c| case_json(c, true)).collect();
    // 1 コマの時間（6.5 万点・N = 40。t = 40 が最も重い）
    let timing = Case {
        name: "z³ − 1 のニュートン法 256 × 256 点・N = 40・t = 40",
        strict: true,
        defs: "f(z) = z^3 - 1",
        line: "@newton(f, 40)",
        params: &[],
        rect: [-1.0, 1.0, -1.0, 1.0],
        nx: 256,
        ny: 256,
        view: [-2.0, 2.0, -2.0, 2.0],
    };
    let json = format!("{{\"cases\":[{}],\"timing\":{}}}", cases.join(","), case_json(&timing, false));
    std::fs::write(&out, json).expect("書き出せない");
}
