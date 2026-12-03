//! 計算エンジンの時間を測る（`docs/plan-performance.md` の O0）。ネイティブでも `wasm32-wasip1` でも同じコードで動く。
//!
//! 出力は 1 行 1 項目のタブ区切り（`run.mjs` が読んで表にする）:
//! - `point\t式\t点の種類\tns\t指紋`（命令列の 1 点の時間。乱数の点と格子の点）
//! - `plot\t式\t細かさ\t全体 ms\t式の計算 ms\tメッシュ ms\t粗い版 ms\t陰関数の部分ごと ×4\t指紋`
//!
//! 指紋は出力のビットの FNV-1a（速くした前後で、結果が 1 ビットも変わっていないかを見る）。
//! 引数 `--only 文字列` で、式にその文字列を含む行だけを測る。
//! 引数 `--proxy 0` で、特殊関数の代理（`docs/plan-performance.md` の Q1）を切る（画面の `?proxy=0` と同じ。既定は入）。
//! 代理が入のときは、1 点の表に「（代理）」の行（1 変数の特殊関数を代理にした命令列）も出す。
//! 引数 `--jit 1` で、JIT の試作（`docs/plan-performance.md` の Q5。機能 `jit` の wasm32 のビルドだけ）を使う。
//! そのときは、JIT と解釈の指紋を同じ実行の中で比べる行（`jitcheck`）と、描画ごとの JIT のモジュールの数・作る時間（`jitplot`）も出す

use graph_core::eval::Program;
use graph_core::interval::Interval;
use graph_core::parser::parse;
use graph_core::{definitions, equation, perf_options, plot, MeshResult};
use num_complex::Complex64 as C;
use std::time::Instant;

/// 命令列の 1 点の時間を測る式（変数・範囲）。計画の 1.2 の表 1・表 2
struct Row {
    src: &'static str,
    vars: &'static [&'static str],
    lo: f64,
    hi: f64,
}

const XYZ: &[&str] = &["x", "y", "z"];
const X: &[&str] = &["x"];
const XY: &[&str] = &["x", "y"];

const POINT_ROWS: &[Row] = &[
    Row { src: "x^2+y^2+z^2-4", vars: XYZ, lo: -5.0, hi: 5.0 },
    Row { src: "(sqrt(x^2+y^2)-3)^2+z^2-0.04", vars: XYZ, lo: -5.0, hi: 5.0 },
    Row { src: "4(x^2 y^2 + y^2 z^2 + z^2 x^2) - 4 x y z", vars: XYZ, lo: -5.0, hi: 5.0 },
    Row { src: "x^4 - 5x^2 + y^4 - 5y^2 + z^4 - 5z^2 + 11.8", vars: XYZ, lo: -5.0, hi: 5.0 },
    Row { src: "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x)", vars: XYZ, lo: -5.0, hi: 5.0 },
    Row { src: "gamma(x)", vars: X, lo: 0.1, hi: 10.0 },
    Row { src: "erf(x)", vars: X, lo: -5.0, hi: 5.0 },
    Row { src: "besselJ(0, x)", vars: X, lo: 0.1, hi: 30.0 },
    Row { src: "besselY(1, x)", vars: X, lo: 0.1, hi: 30.0 },
    Row { src: "besselK(1, x)", vars: X, lo: 0.1, hi: 30.0 },
    Row { src: "airyAi(x)", vars: X, lo: -10.0, hi: 10.0 },
    Row { src: "hypU(1, 2.5, x)", vars: X, lo: 0.1, hi: 20.0 },
    Row { src: "ellipticK(x)", vars: X, lo: -5.0, hi: 0.9 },
    Row { src: "zeta(x)", vars: X, lo: -10.0, hi: 10.0 },
    Row { src: "abs(zeta(x + i y))", vars: XY, lo: -5.0, hi: 5.0 },
    Row { src: "abs(gamma(x + i y))", vars: XY, lo: -5.0, hi: 5.0 },
];

/// 描画全体を測る式（`core/tests/bench.rs` の `bench_report` の行）。(式, 範囲 ±r, 陽関数の細かさ, 陰関数の細かさ)
const PLOT_ROWS: &[(&str, f64, u32, u32)] = &[
    ("z = sin(x) cos(y)", 5.0, 150, 80),
    ("z = x^2 - y^2", 5.0, 150, 80),
    ("z = abs(zeta(x + i y))", 5.0, 150, 80),
    ("z = erf(x) erf(y)", 5.0, 150, 80),
    ("x^2+y^2+z^2-4 = 0", 5.0, 150, 80),
    ("x^2+y^2+z^2-4.01 = 0", 5.0, 150, 200),
    ("sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0", 5.0, 150, 80),
    ("sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0", 5.0, 150, 200),
    ("(sqrt(x^2+y^2)-3)^2+z^2-0.04 = 0", 5.0, 150, 200),
    ("abs(gamma(x + i y)) - z = 0", 5.0, 150, 80),
    // 特殊関数の代理（Q1）の時間の基準の式（計画 1.2 の表 3）
    ("z = hypU(1, 2.5, x^2+y^2+0.1)", 5.0, 150, 80),
    ("y = besselY(1, x)", 5.0, 150, 80),
];

/// 代理（Q1）の 1 点の時間を測る式（1 変数の特殊関数。POINT_ROWS と同じ範囲で代理を作る）
const PROXY_ROWS: &[&str] = &["gamma(x)", "erf(x)", "besselJ(0, x)", "besselY(1, x)", "besselK(1, x)", "airyAi(x)", "hypU(1, 2.5, x)"];

/// JIT（Q5）の確かめの式: 範囲の外（√ の中が負・逆三角関数）・0 での割り算・有限でない値を有限に変える関数（tanh・exp・min・max）・
/// 2〜4 乗以外の整数乗・実数乗・mod・round などで、解釈と同じ点で計算し直し、同じ値になるか
const JIT_CHECK_ROWS: &[&str] = &[
    "sqrt(x) + y",
    "tanh(1/x) + exp(-1/y^2) - atan(1/z)",
    "min(x, y) - max(y, z) + abs(z) + sign(x - 1) + floor(y) + ceil(z) + round(x)",
    "x^7 - y^-2 + z^0.5 + x^0 + (x y)^5",
    "mod(x y, z) + mod(x, 0) + y",
    "asin(x/5) + acos(y/6) + atanh(z/5.5) + acosh(abs(x) + 1) + ln(abs(y)) + log10(z^2)",
    "sec(x) + csc(y) + cot(z) + sinc(x y) + sinh(y) + cosh(z/2) + asinh(x) + tan(y)",
    "x / (y - y) + z",
    "exp(x^2 y^2 z^2) - 1/exp(x y z)",
];

/// 点の数（乱数）と、格子の 1 辺の点の数（格子は 3 変数なら 59³ ≈ 20 万点）
const N_POINTS: usize = 200_000;
const REPEAT: usize = 3;

/// FNV-1a（64 ビット）。値を 8 バイトずつ
fn fnv1a(bits: impl Iterator<Item = u64>) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bits {
        for k in 0..8 {
            h ^= (b >> (8 * k)) & 0xff;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// 決まった種の乱数（xorshift64*）
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn inputs(r: &Row, grid: bool) -> Vec<Vec<f64>> {
    let d = r.vars.len();
    if grid {
        let side = (N_POINTS as f64).powf(1.0 / d as f64).round() as usize;
        let total = side.pow(d as u32);
        let at = |k: usize| r.lo + (r.hi - r.lo) * k as f64 / (side - 1) as f64;
        (0..d)
            .map(|a| (0..total).map(|i| at((i / side.pow(a as u32)) % side)).collect())
            .collect()
    } else {
        let mut rng = Rng(0x9E3779B97F4A7C15);
        let mut cols = vec![Vec::with_capacity(N_POINTS); d];
        for _ in 0..N_POINTS {
            for c in cols.iter_mut() {
                c.push(r.lo + (r.hi - r.lo) * rng.next());
            }
        }
        cols
    }
}

/// 1 点の時間（ns。REPEAT 回の最小）と、出力の指紋。`proxy` なら特殊関数を代理にした命令列（範囲は行の範囲、点の数は測る点の数）
fn per_point(r: &Row, grid: bool, proxy: bool) -> (f64, u64) {
    let mut prog = Program::compile(&parse(r.src).expect("式が読めない"), r.vars).expect("式が計算できない");
    if proxy {
        let boxes = vec![Interval::new(r.lo, r.hi); r.vars.len()];
        prog = prog.with_proxies(&boxes, N_POINTS);
        assert!(prog.proxy_count() > 0, "{} の代理が作れない", r.src);
    }
    let cols = inputs(r, grid);
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let n = cols[0].len();
    let mut out = vec![C::new(0.0, 0.0); n];
    // 速い式ほど 1 回が短くぶれやすいので、合計 1 秒になるまで（REPEAT 回以上・9 回まで）回して最小を取る
    let mut best = f64::INFINITY;
    let start = Instant::now();
    for k in 0..9 {
        if k >= REPEAT && start.elapsed().as_secs_f64() > 1.0 {
            break;
        }
        let t = Instant::now();
        prog.eval_batch(&refs, &mut out);
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / n as f64);
    }
    (best, fnv1a(out.iter().flat_map(|c| [c.re.to_bits(), c.im.to_bits()])))
}

fn draw(src: &str, r: f64, res: u32, ires: u32) -> MeshResult {
    definitions("");
    let rd = equation::rot_dims(3);
    plot(
        src, &[-r, r, -r, r, -r, r], res, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 描画全体（REPEAT 回のうち全体が最も短い回の内訳）と、頂点・三角形の指紋
fn plot_time(src: &str, r: f64, res: u32, ires: u32) -> (Vec<f64>, u64) {
    let mut best: Option<(f64, Vec<f64>, u64)> = None;
    for _ in 0..REPEAT {
        let t = Instant::now();
        let m = draw(src, r, res, ires);
        let total = t.elapsed().as_secs_f64() * 1e3;
        let st = m.stats();
        let fp = fnv1a(m.positions().iter().map(|v| v.to_bits() as u64).chain(m.indices().iter().map(|&i| i as u64)));
        let mut row = vec![total, st[0], st[1], st[2]];
        row.extend_from_slice(&st[4..8]);
        if best.as_ref().is_none_or(|b| total < b.0) {
            best = Some((total, row, fp));
        }
    }
    let (_, row, fp) = best.unwrap();
    (row, fp)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let only = args.iter().position(|a| a == "--only").and_then(|k| args.get(k + 1)).cloned();
    let keep = |s: &str| only.as_deref().is_none_or(|o| s.contains(o));
    // 特殊関数の代理（Q1）。`--proxy 0` で切る
    let proxy = args.iter().position(|a| a == "--proxy").and_then(|k| args.get(k + 1)).is_none_or(|v| v != "0");
    perf_options(proxy, false);
    // JIT の試作（Q5）。`--jit 1` で使う
    let jit = args.iter().position(|a| a == "--jit").and_then(|k| args.get(k + 1)).is_some_and(|v| v == "1");
    #[cfg(all(feature = "jit", target_arch = "wasm32"))]
    graph_core::eval::jit::set_enabled(jit);
    #[cfg(not(all(feature = "jit", target_arch = "wasm32")))]
    assert!(!jit, "--jit 1 は機能 jit の wasm32 のビルドだけ");
    // 1 点の表の行（式, 代理にするか）。代理の行は、代理が入のときだけ
    let point_rows: Vec<(&Row, bool)> = POINT_ROWS
        .iter()
        .filter(|r| keep(r.src))
        .map(|r| (r, false))
        .chain(POINT_ROWS.iter().filter(|r| proxy && PROXY_ROWS.contains(&r.src) && keep(r.src)).map(|r| (r, true)))
        .collect();
    // 温め: 表を取る前に全部の式を 1 回ずつ回す（V8 は最初の数回を軽い翻訳で動かすので、温めないと順番でぶれる）
    for &(r, px) in &point_rows {
        per_point(r, false, px);
    }
    for &(src, r, res, ires) in PLOT_ROWS.iter().filter(|p| keep(p.0)) {
        draw(src, r, res, ires);
    }
    for &(r, px) in &point_rows {
        for grid in [false, true] {
            let (ns, fp) = per_point(r, grid, px);
            let label = if px { format!("{}（代理）", r.src) } else { r.src.to_string() };
            println!("point\t{label}\t{}\t{ns:.2}\t{fp:016x}", if grid { "格子" } else { "乱数" });
        }
    }
    for &(src, r, res, ires) in PLOT_ROWS.iter().filter(|p| keep(p.0)) {
        #[cfg(all(feature = "jit", target_arch = "wasm32"))]
        let before = graph_core::eval::jit::stats();
        let (row, fp) = plot_time(src, r, res, ires);
        // 陰関数（`… = 0`）は陰関数の細かさ、陽関数（`z = …`・`y = …`）は陽関数の細かさ
        let n = if src.ends_with("= 0") { ires } else { res };
        let cells: Vec<String> = row.iter().map(|v| format!("{v:.2}")).collect();
        println!("plot\t{src}\t{n}\t{}\t{fp:016x}", cells.join("\t"));
        // JIT のモジュールの数・作れなかった式の数・作る時間 ms・バイト列の大きさ（REPEAT 回の描画の 1 回あたり）
        #[cfg(all(feature = "jit", target_arch = "wasm32"))]
        if jit {
            let after = graph_core::eval::jit::stats();
            let per = |a: usize, b: usize| (a - b) as f64 / REPEAT as f64;
            println!(
                "jitplot\t{src}\t{n}\t{:.1}\t{:.1}\t{:.2}\t{:.0}",
                per(after.0, before.0),
                per(after.1, before.1),
                (after.2 - before.2) / REPEAT as f64,
                per(after.3, before.3)
            );
        }
    }
    // JIT と解釈を同じ実行の中で比べる（確かめの式と、1 点の表の初等関数の 5 式）
    #[cfg(all(feature = "jit", target_arch = "wasm32"))]
    if jit {
        let rows: Vec<Row> = JIT_CHECK_ROWS
            .iter()
            .map(|&src| Row { src, vars: XYZ, lo: -5.0, hi: 5.0 })
            .chain(POINT_ROWS.iter().take(5).map(|r| Row { src: r.src, vars: r.vars, lo: r.lo, hi: r.hi }))
            .collect();
        for r in rows.iter().filter(|r| keep(r.src)) {
            for grid in [false, true] {
                graph_core::eval::jit::set_enabled(false);
                let (_, interp) = per_point(r, grid, false);
                graph_core::eval::jit::set_enabled(true);
                let before = graph_core::eval::jit::stats();
                let (_, fp) = per_point(r, grid, false);
                let made = graph_core::eval::jit::stats().0 > before.0;
                println!(
                    "jitcheck\t{}\t{}\t{}\t{}",
                    r.src,
                    if grid { "格子" } else { "乱数" },
                    if fp == interp { "同じ" } else { "**違う**" },
                    if made { "JIT" } else { "JIT にならない" }
                );
            }
        }
    }
}
