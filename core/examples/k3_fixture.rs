//! 文書 3 の K3（摂動法を GPU に）の検査の材料（tools/gpu-k3/check.mjs が読む）。
//!
//!   cargo run --profile fasttest --example k3_fixture -- <出力の JSON>
//!
//! K2 の物差しの場所（ミシュレヴィッチ点 c = i・集合の左端 c = −2・ミニブロの脇・c = i のジュリア集合）と幅ごとに、
//! GPU に渡す材料（差の式の GLSL・係数・基準の軌道のテクスチャ・10^k）と、K2 の基準の実装（CPU の摂動法 `Deep::pixel`）の
//! 160 × 120 画素の回数 n を書く。画素の格子は半画素ずらす（幅 = 横の長さ = 10^k、縦は 3/4）。
//! 時間の場合（幅 10^{-100}・N = 20,000・1920 × 1080）は材料だけ（基準なし）。
use graph_core::bigfloat::BigFloat;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::fractal::escape_rule_of_line;
use graph_core::perturb::{poly_rule, CExp, Deep, DeepGpu, PolyRule};
use num_complex::Complex64 as C;
use std::fmt::Write as _;

const W: usize = 160;
const H: usize = 120;

fn poly_of(defs: &str, list: &[(&str, C)], n: u32) -> PolyRule {
    let mut p: Params = list.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    // 定数の初項はスライダー z0（tests/deep_zoom.rs の poly_of と同じ）
    if !defs.contains("z_0=") {
        p.entry("z0".into()).or_insert(C::new(0.0, 0.0));
    }
    let _d = install(Defs::parse(defs, &p));
    let rule = escape_rule_of_line(&format!("@escape(z_0, {n})"), &p).expect("規則");
    poly_rule(&rule).expect("多項式")
}

/// −2 からの距離がおよそ 10^{le} の所で、周期 p の実軸の上のミニブロの中心（tests/deep_zoom.rs の nucleus_near と同じ）
fn nucleus_near(p: u32, le: f64, bits: usize) -> BigFloat {
    let two = BigFloat::from_f64(-2.0, bits);
    let g = |d: &BigFloat| -> bool {
        let c = two.add(d);
        let mut z = BigFloat::zero(bits);
        for _ in 0..p {
            z = z.sqr().add(&c);
        }
        z.is_negative()
    };
    let at = |t: f64| BigFloat::parse(&format!("{}e{}", 10f64.powf(t - t.floor()), t.floor()), bits).unwrap();
    let steps = 400;
    let (lo, hi) = (le - 3.0, le + 3.0);
    let mut prev = at(lo);
    let mut gp = g(&prev);
    for k in 1..=steps {
        let d = at(lo + (hi - lo) * k as f64 / steps as f64);
        let gd = g(&d);
        if gd != gp {
            let (mut a, mut b) = (prev, d);
            let half = BigFloat::from_f64(0.5, bits);
            for _ in 0..bits {
                let m = a.add(&b).mul(&half);
                if g(&m) == gp {
                    a = m
                } else {
                    b = m
                }
            }
            return two.add(&a);
        }
        (prev, gp) = (d, gd);
    }
    panic!("周期 {p} のミニブロが見つからない");
}

/// ミニブロの脇（tests/deep_zoom.rs の minibrot_side と同じ）
fn minibrot_side(p: u32, k: i32) -> (String, String) {
    let bits = (-(f64::from(k)) * 4.0) as usize + 128;
    let le = (1.41e-5f64).log10() - f64::from(p - 10) * 4f64.log10();
    let c = nucleus_near(p, le, bits);
    let digits = (-k) as usize + 20;
    let im = BigFloat::parse(&format!("0.4e{k}"), bits).unwrap();
    (c.to_decimal(digits), im.to_decimal(digits))
}

fn b64(data: &[f32]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = data.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut s = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for ch in bytes.chunks(3) {
        let n = (u32::from(ch[0]) << 16) | (u32::from(*ch.get(1).unwrap_or(&0)) << 8) | u32::from(*ch.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= ch.len() {
                s.push(T[((n >> (18 - 6 * k)) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

struct Case {
    name: String,
    poly: PolyRule,
    re: String,
    im: String,
    k: i32,
    max_iter: u32,
    /// 比べる（false なら時間だけ）
    compare: bool,
    /// 合格の条件に入れる（false は参考）
    strict: bool,
    /// 指数を分けた数の道を浅い所でも通す
    force_ext: bool,
    w: usize,
    h: usize,
}

fn main() {
    let out = std::env::args().nth(1).expect("出力の JSON のファイル名");
    let mandel = poly_of("z_(n+1)=z_(n)^2+x+i y", &[], 10_000);
    let julia = poly_of("z_(n+1)=z_(n)^2+c\nz_0=x+i y", &[("c", C::new(0.0, 1.0))], 10_000);
    let mut cases = Vec::new();
    let case = |name: &str, poly: &PolyRule, re: &str, im: &str, k: i32, strict: bool, force_ext: bool| Case {
        name: name.into(),
        poly: poly.clone(),
        re: re.into(),
        im: im.into(),
        k,
        max_iter: 10_000,
        compare: true,
        strict,
        force_ext,
        w: W,
        h: H,
    };
    for k in [-10, -30, -100] {
        cases.push(case("c = i", &mandel, "0", "1", k, true, false));
    }
    for k in [-10, -30, -100] {
        cases.push(case("c = −2", &mandel, "-2", "0", k, true, false));
    }
    for (p, k) in [(10, -10), (27, -30), (85, -100)] {
        let (re, im) = minibrot_side(p, k);
        cases.push(case(&format!("ミニブロの脇（p = {p}）"), &mandel, &re, &im, k, true, false));
    }
    cases.push(case("ジュリア c = i・z = 0", &julia, "0", "0", -30, true, false));
    // 幅 10^{-30} ちょうどはふつうの数の道（境目）。指数を分けた数の道でも同じ答えになるか（参考）
    cases.push(case("c = i（指数を分けた数）", &mandel, "0", "1", -30, false, true));
    {
        let (re, im) = minibrot_side(27, -30);
        cases.push(case("ミニブロの脇（p = 27・指数を分けた数）", &mandel, &re, &im, -30, false, true));
    }
    // 10^{-300} とそれより深い所（参考。K4 で上限を外す材料）
    cases.push(case("c = i", &mandel, "0", "1", -300, false, false));
    cases.push(case("c = −2", &mandel, "-2", "0", -300, false, false));
    {
        let (re, im) = minibrot_side(251, -300);
        cases.push(case("ミニブロの脇（p = 251）", &mandel, &re, &im, -300, false, false));
    }
    cases.push(case("c = i", &mandel, "0", "1", -600, false, false));
    cases.push(case("c = i", &mandel, "0", "1", -1000, false, false));
    // 時間（実機の完了の条件: 幅 10^{-100}・N = 20,000・1920 × 1080）
    let timing = |name: &str, re: &str, im: &str| Case {
        name: name.into(),
        poly: poly_of("z_(n+1)=z_(n)^2+x+i y", &[], 20_000),
        re: re.into(),
        im: im.into(),
        k: -100,
        max_iter: 20_000,
        compare: false,
        strict: true,
        force_ext: false,
        w: 1920,
        h: 1080,
    };
    cases.push(timing("時間: c = i", "0", "1"));
    {
        let (re, im) = minibrot_side(85, -100);
        cases.push(timing("時間: ミニブロの脇（p = 85）", &re, &im));
    }

    let mut json = String::from("{\"cases\":[\n");
    for (ci, c) in cases.iter().enumerate() {
        let t0 = std::time::Instant::now();
        let mut deep = Deep::new(&c.poly, &c.re, &c.im, 1.0, c.k, c.max_iter, 256.0).expect("準備");
        let gpu = DeepGpu::new(&c.poly, &deep, c.k);
        deep.ext |= c.force_ext;
        let (sm, se) = gpu.scale;
        // 基準: K2 の CPU の摂動法（幅 10^{-290} より細かければ指数を分けた数）
        let n: Vec<i64> = if c.compare {
            let f = |i: usize, n: usize| (i as f64 + 0.5) / W as f64 - 0.5 * n as f64 / W as f64;
            let idx: Vec<usize> = (0..c.w * c.h).collect();
            let deep = &deep;
            std::thread::scope(|s| {
                let hs: Vec<_> = idx
                    .chunks(c.w * c.h / 16)
                    .map(|ch| {
                        s.spawn(move || {
                            ch.iter()
                                .map(|&p| {
                                    let (i, j) = (p % c.w, p / c.w);
                                    let e = CExp::new(C::new(f(i, c.w) * sm, f(j, c.h) * sm), se);
                                    deep.pixel(e).n.map_or(-1, i64::from)
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
            })
        } else {
            Vec::new()
        };
        let mut distinct = n.clone();
        distinct.sort();
        distinct.dedup();
        eprintln!("{}・幅 1e{}: {:.0} ms（違う n {} 通り、軌道 {} 点）", c.name, c.k, t0.elapsed().as_secs_f64() * 1e3, distinct.len(), gpu.len);
        let coefs: Vec<String> = gpu.coefs_f32().iter().map(|v| format!("{v:e}")).collect();
        let mut line = String::new();
        write!(
            line,
            "{{\"name\":{:?},\"re\":{:?},\"im\":{:?},\"k\":{},\"glsl\":{:?},\"orbit\":\"{}\",\"len\":{},\"coefs\":[{}],\"nBeta\":{},\"nSigma\":{},\"scale\":[{:e},{}],\"maxIter\":{},\"radius\":256,\"degree\":2,\"w\":{},\"h\":{},\"compare\":{},\"strict\":{},\"forceExt\":{},\"distinct\":{},\"n\":[{}]}}",
            c.name,
            c.re,
            c.im,
            c.k,
            gpu.glsl,
            b64(&gpu.orbit),
            gpu.len,
            coefs.join(","),
            gpu.beta.len(),
            gpu.sigma.len(),
            sm,
            se,
            c.max_iter,
            c.w,
            c.h,
            c.compare,
            c.strict,
            c.force_ext,
            distinct.len(),
            n.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
        )
        .unwrap();
        json.push_str(&line);
        json.push_str(if ci + 1 < cases.len() { ",\n" } else { "\n" });
    }
    json.push_str("]}\n");
    std::fs::write(&out, json).expect("書けない");
}
