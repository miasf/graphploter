//! 敷き詰めの GPU の材質の比べるテスト（文書 3 の Y1。`npm run test:gpu` の `tools/gpu-y1/check.mjs`）用:
//! 図ごとに、材質の uniform の値（[`graph_core::hyperbolic::TilingScene::info`]）と、基準の実装（[`graph_core::hyperbolic::TilingScene::pixel`]）の
//! 画素ごとの状態・三角形の偶奇・多角形の中心の距離を JSON に書き出す。
//!
//! ```text
//! cargo run --profile fasttest --example tiling_fixture -- <出力先.json>
//! ```
//!
//! - 画素 $(i, j)$ の値は `[j * w + i]`（$j = 0$ が下端）。画素の中心 $x_0 + (i + 0.5)\,\Delta x$ で計算する（GPU の画素の中心と同じ点）
//! - `state`: 0 偶・1 奇・−1 上限の回数で止まった・−2 双曲平面の外。`count` は比べる画素か（双曲は円板の点が $\lvert z\rvert < 0.95$）
//! - 平面の広い範囲は、画素の中心が三角形の辺（鏡）の上にちょうど乗らないように、きりの悪い範囲にする（乗ると偶奇が丸めで決まる）
//! - `timing` は 1 コマの時間を測る図（$1920 \times 1080$ の $\{7, 3\}$。基準の値は付けない）

use graph_core::hyperbolic::{from_upper_half, Model, Tiling, TilingScene, FOLD_LIMIT};
use num_complex::Complex64 as C;
use std::fmt::Write;

struct Case {
    name: &'static str,
    /// 完了の条件に使うか（99 % 以上の一致を求める）
    strict: bool,
    p: u64,
    q: u64,
    a: C,
    model: Model,
    rect: [f64; 4],
    w: usize,
    h: usize,
}

fn cases() -> Vec<Case> {
    let disc = [-1.0, 1.0, -1.0, 1.0];
    vec![
        Case { name: "{7, 3}（円板）", strict: true, p: 7, q: 3, a: C::new(0.0, 0.0), model: Model::Disc, rect: disc, w: 400, h: 400 },
        Case { name: "{4, 5}（a = 0.3 − 0.2i）", strict: true, p: 4, q: 5, a: C::new(0.3, -0.2), model: Model::Disc, rect: disc, w: 300, h: 300 },
        Case { name: "{5, 4}（円板）", strict: true, p: 5, q: 4, a: C::new(0.0, 0.0), model: Model::Disc, rect: disc, w: 300, h: 300 },
        Case { name: "{8, 8}（円板）", strict: true, p: 8, q: 8, a: C::new(0.0, 0.0), model: Model::Disc, rect: disc, w: 300, h: 300 },
        Case { name: "{3, 1000}（円板・q が大きい）", strict: false, p: 3, q: 1000, a: C::new(0.0, 0.0), model: Model::Disc, rect: disc, w: 300, h: 300 },
        Case { name: "{7, 3}（上半平面・a = 2i）", strict: true, p: 7, q: 3, a: from_upper_half(C::new(0.0, 2.0)), model: Model::Upper, rect: [-3.0, 3.0, 0.0, 4.0], w: 300, h: 200 },
        Case { name: "{3, 5}（球・正二十面体）", strict: true, p: 3, q: 5, a: C::new(0.0, 0.0), model: Model::Disc, rect: [-3.0, 3.0, -3.0, 3.0], w: 300, h: 300 },
        Case { name: "{4, 3}（球・立方体・a = 0.5）", strict: true, p: 4, q: 3, a: C::new(0.5, 0.0), model: Model::Disc, rect: [-3.0, 3.0, -3.0, 3.0], w: 300, h: 300 },
        Case { name: "{6, 3}（平面）", strict: true, p: 6, q: 3, a: C::new(0.1, 0.2), model: Model::Disc, rect: [-4.0, 4.0, -3.0, 3.0], w: 400, h: 300 },
        Case { name: "{4, 4}（平面・広い範囲）", strict: true, p: 4, q: 4, a: C::new(0.0, 0.0), model: Model::Disc, rect: [-497.31, 502.93, -501.77, 498.11], w: 300, h: 300 },
    ]
}

fn nums(out: &mut String, v: impl IntoIterator<Item = f64>) {
    out.push('[');
    for (k, x) in v.into_iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        if x.is_finite() {
            let _ = write!(out, "{x}");
        } else {
            out.push_str("null");
        }
    }
    out.push(']');
}

fn main() {
    let path = std::env::args().nth(1).expect("出力先の JSON");
    let mut out = String::from("{\"cases\":[");
    for (k, c) in cases().iter().enumerate() {
        let scene = TilingScene { tiling: Tiling::new(c.p, c.q).expect("敷き詰め"), a: c.a, model: c.model };
        let [x0, x1, y0, y1] = c.rect;
        let (dx, dy) = ((x1 - x0) / c.w as f64, (y1 - y0) / c.h as f64);
        let mut state = Vec::with_capacity(c.w * c.h);
        let mut center = Vec::with_capacity(c.w * c.h);
        let mut count = Vec::with_capacity(c.w * c.h);
        for j in 0..c.h {
            for i in 0..c.w {
                let q = C::new(x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy);
                // 双曲は円板の点で |z| < 0.95 の画素を比べる（完了の条件）
                let disc = if c.model == Model::Upper && q.im > 0.0 { from_upper_half(q) } else { q };
                let hyperbolic = scene.tiling.curvature == graph_core::hyperbolic::Curvature::Hyperbolic;
                match scene.pixel(q, FOLD_LIMIT) {
                    None => {
                        state.push(-2.0);
                        center.push(f64::NAN);
                        count.push(0.0);
                    }
                    Some(f) => {
                        state.push(if f.done { f64::from(f.parity) } else { -1.0 });
                        center.push(scene.tiling.dist0(f.center));
                        count.push(if !hyperbolic || disc.norm() < 0.95 { 1.0 } else { 0.0 });
                    }
                }
            }
        }
        if k > 0 {
            out.push(',');
        }
        let _ = write!(out, "{{\"name\":\"{}\",\"strict\":{},\"w\":{},\"h\":{},\"rect\":", c.name, c.strict, c.w, c.h);
        nums(&mut out, c.rect);
        out.push_str(",\"info\":");
        nums(&mut out, scene.info());
        out.push_str(",\"state\":");
        nums(&mut out, state);
        out.push_str(",\"center\":");
        nums(&mut out, center);
        out.push_str(",\"count\":");
        nums(&mut out, count);
        out.push('}');
    }
    let timing = TilingScene { tiling: Tiling::new(7, 3).expect("敷き詰め"), a: C::new(0.0, 0.0), model: Model::Disc };
    out.push_str("],\"timing\":{\"name\":\"{7, 3}\",\"w\":1920,\"h\":1080,\"rect\":[-1.7777777777777777,1.7777777777777777,-1.0,1.0],\"info\":");
    nums(&mut out, timing.info());
    out.push_str("}}");
    std::fs::write(&path, out).expect("書き出し");
}
