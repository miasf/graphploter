//! 値の塗りを画素ごとに（文書 10 の SL4）の画像の検査（`tools/gpu-sl4/check.mjs`）用: 式ごとに、計算エンジンが返す画素ごとの GLSL・1 次式・
//! 色の範囲と、同じ断面の上の格子の値（Rust で計算した値。2D の値の塗りのメッシュの頂点の値）を JSON にして標準出力に書く。
//!
//! ```text
//! cargo run --release --example value2d_fixture
//! ```
//!
//! 格子は表示範囲 [−3, 3]² を N 等分した (N + 1)² 点（x が速く変わる）。値が定義されない点（3 重積分の領域の外）は null。
//! 検査は、画素の中心がちょうど格子の点に来るように描いて、画素の色と、値を valueColor（JS）に通した色を比べる

use graph_core::{definitions, equation, flat_position, hidden_style, home_box, plot, MeshResult};

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
/// 格子の分け数（細かさ）
const N: u32 = 160;
/// 見せ方 5（陰関数の F の値）
const F_VALUE: [f64; 8] = [5.0, 4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];

struct Case {
    label: &'static str,
    src: &'static str,
    pos: f64,
    hidden: bool,
}

const CASES: &[Case] = &[
    Case { label: "密度（c = 0）", src: "1-(x^2+y^2+z^2)/4", pos: 0.0, hidden: false },
    Case { label: "密度（c = 1）", src: "1-(x^2+y^2+z^2)/4", pos: 1.0, hidden: false },
    Case { label: "sin(x) cos(y) z（c = 0.7）", src: "sin(x) cos(y) z", pos: 0.7, hidden: false },
    Case { label: "ジャイロイドの F の値（c = 0.3）", src: "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0", pos: 0.3, hidden: true },
    Case { label: "3 重積分の図（c = 1）", src: "@cases((1-((x^(2)+y^(2)+z^(2))/(4))), x^(2)+y^(2)+z^(2)<=4) =0", pos: 1.0, hidden: true },
];

fn run(c: &Case) -> MeshResult {
    definitions("");
    if c.hidden {
        hidden_style(F_VALUE.to_vec());
    }
    home_box(&DOM);
    flat_position(c.pos);
    let rd = equation::rot_dims(3);
    plot(
        c.src, &DOM, N, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0,
        false, true, 1, true, 0,
    )
    .unwrap_or_else(|_| panic!("{}: 誤り", c.label))
}

fn num(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

fn main() {
    let n = N as usize;
    let mut out = String::from("[\n");
    for (k, c) in CASES.iter().enumerate() {
        let m = run(c);
        assert!(m.value_paint(), "{}", c.label);
        // 格子の点ごとの値（メッシュの頂点の位置から格子の番号を出す）
        let mut grid = vec![f64::NAN; (n + 1) * (n + 1)];
        let step = (DOM[1] - DOM[0]) / n as f64;
        for (p, v) in m.positions().chunks_exact(3).zip(m.complex_values().chunks_exact(3)) {
            let i = ((p[0] as f64 - DOM[0]) / step).round() as usize;
            let j = ((p[1] as f64 - DOM[2]) / step).round() as usize;
            grid[j * (n + 1) + i] = v[0] as f64;
        }
        let list = |v: &[f64]| v.iter().map(|&x| num(x)).collect::<Vec<_>>().join(",");
        out.push_str(&format!(
            "{{\"label\":{:?},\"glsl\":{:?},\"info\":[{}],\"affine\":[{}],\"values\":[{}],\"range\":[{}],\"pos\":{},\"lo\":{},\"hi\":{},\"n\":{},\"grid\":[{}]}}{}\n",
            c.label,
            m.gpu2d_glsl(),
            m.gpu2d_info().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","),
            list(&m.gpu2d_affine()),
            list(&m.gpu2d_values()),
            list(&m.value_range()),
            c.pos,
            DOM[0],
            DOM[1],
            n,
            list(&grid),
            if k + 1 < CASES.len() { "," } else { "" }
        ));
    }
    out.push_str("]\n");
    print!("{out}");
}
