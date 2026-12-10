//! 3D のフラクタルの光線の材質の比べるテスト（文書 3 の I3。`npm run test:gpu` の `tools/gpu-i3/check.mjs`）用:
//! 図ごとに、カメラと、基準の実装（[`graph_core::fractal3d::march`]）で画素ごとに光線を飛ばした当たりの距離 t（外れは −1）と歩数を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example i3_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `t[j * w + i]`（$j = 0$ が下端）。光線は画素の中心を通る（GPU の gl_FragCoord と同じ点）:
//!   $d = \mathrm{normalize}(f + (i + 0.5 - w/2)\,s\,r + (j + 0.5 - h/2)\,s\,u)$、$s$ は距離 1 での 1 画素の大きさ $2\tan(\mathrm{fov}/2)/h$
//! - 光線は箱 $[-h, h]^3$（[`Shape3::half`]）の中だけ。GPU と同じく、1 画素の大きさは $s$
//! - `timing` は 1 コマの時間を測る図（$1920 \times 1080$。基準の値は付けない）

use graph_core::fractal3d::{box_range, march, Shape3, MAX_STEPS};
use std::fmt::Write;

struct Case {
    name: &'static str,
    shape: Shape3,
    eye: [f64; 3],
    w: usize,
    h: usize,
}

const FOV: f64 = 45.0;
const CASES: &[Case] = &[
    Case { name: "メンガーのスポンジ（n = 3）", shape: Shape3::Menger { depth: 3 }, eye: [2.2, -2.6, 1.8], w: 160, h: 120 },
    Case { name: "メンガーのスポンジ（n = 5）", shape: Shape3::Menger { depth: 5 }, eye: [2.2, -2.6, 1.8], w: 160, h: 120 },
    Case { name: "マンデルバルブ（p = 8・N = 10）", shape: Shape3::Mandelbulb { power: 8.0, iters: 10 }, eye: [1.6, -2.0, 1.3], w: 160, h: 120 },
    Case { name: "マンデルバルブ（p = 3・N = 12）", shape: Shape3::Mandelbulb { power: 3.0, iters: 12 }, eye: [1.8, -2.2, 1.5], w: 160, h: 120 },
];

/// カメラの向き（前・右・上。原点を見る。上は +z に近い向き）
fn basis(eye: [f64; 3]) -> [[f64; 3]; 3] {
    let norm = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        v.map(|x| x / l)
    };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let f = norm(eye.map(|v| -v));
    let r = norm(cross(f, [0.0, 0.0, 1.0]));
    let u = cross(r, f);
    [f, r, u]
}

fn nums(out: &mut String, v: &[f64]) {
    out.push('[');
    for (k, x) in v.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        write!(out, "{x}").unwrap();
    }
    out.push(']');
}

fn case_json(out: &mut String, name: &str, shape: &Shape3, eye: [f64; 3], w: usize, h: usize, with_values: bool) {
    let [f, r, u] = basis(eye);
    let s = 2.0 * (FOV.to_radians() / 2.0).tan() / h as f64;
    let info = shape.info();
    write!(out, "{{\"name\":\"{name}\",\"kind\":{},\"a\":{},\"b\":{},\"half\":{},\"w\":{w},\"h\":{h},\"pixel\":{s},\"eye\":", info[0], info[1], info[2], info[3]).unwrap();
    nums(out, &eye);
    out.push_str(",\"f\":");
    nums(out, &f);
    out.push_str(",\"r\":");
    nums(out, &r);
    out.push_str(",\"u\":");
    nums(out, &u);
    if with_values {
        let hh = shape.half();
        let mut ts = Vec::with_capacity(w * h);
        let mut steps = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let x = (i as f64 + 0.5 - w as f64 / 2.0) * s;
                let y = (j as f64 + 0.5 - h as f64 / 2.0) * s;
                let d = [0, 1, 2].map(|k| f[k] + x * r[k] + y * u[k]);
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let d = d.map(|v| v / l);
                let hit = box_range(eye, d, [-hh; 3], [hh; 3]).and_then(|(t0, t1)| march(shape, eye, d, t0, t1, s, MAX_STEPS));
                ts.push(hit.map_or(-1.0, |h| h.t));
                steps.push(hit.map_or(-1.0, |h| f64::from(h.steps)));
            }
        }
        out.push_str(",\"t\":");
        nums(out, &ts);
        out.push_str(",\"steps\":");
        nums(out, &steps);
    }
    out.push('}');
}

fn main() {
    let path = std::env::args().nth(1).expect("出力先の JSON のパス");
    let mut out = String::from("{\"cases\":[");
    for (k, c) in CASES.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        case_json(&mut out, c.name, &c.shape, c.eye, c.w, c.h, true);
    }
    out.push_str("],\"timing\":[");
    case_json(&mut out, "メンガーのスポンジ（n = 5）", &Shape3::Menger { depth: 5 }, [2.2, -2.6, 1.8], 1920, 1080, false);
    out.push(',');
    case_json(&mut out, "マンデルバルブ（p = 8・N = 10）", &Shape3::Mandelbulb { power: 8.0, iters: 10 }, [1.6, -2.0, 1.3], 1920, 1080, false);
    out.push_str("]}");
    std::fs::write(&path, out).expect("書き出せない");
}
