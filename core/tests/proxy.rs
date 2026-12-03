//! 特殊関数の代理（`docs/plan-performance.md` の Q1）の確かめ。
//!
//! - 誤差: 計画 1.2 の表 4 の 5 つの関数・範囲で、代理と元の関数の差が値の最大の 1e-12 以下（2 万点）
//! - 端の特異点（`besselY(1, x)` の x ∈ [1e-6, 30]）・極（`gamma(x)` の [−5, 5]）の近くは exact（元の関数）
//! - 作る価値の見積もり: 点の数が少ない式では作らない
//! - 形: 代理あり・なしで、頂点の座標の差が表示範囲の 1e-9 以下（f32 に丸めた差を除く）。式の説明に D8 の 1 行
//! - 使わない所（D7）: 数値の手続き（積分など）を通った式・定数の値
//!
//! 表を見るには `cargo test --release --test proxy -- --nocapture`

use graph_core::eval::Program;
use graph_core::interval::Interval;
use graph_core::parser::parse;
use graph_core::{equation, perf_options, plot, MeshResult, PROXY_NOTE};
use num_complex::Complex64 as C;

/// 決まった種の乱数（xorshift64*）で [lo, hi] の点を n 個
fn random_points(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..n)
        .map(|_| {
            s ^= s >> 12;
            s ^= s << 25;
            s ^= s >> 27;
            let u = (s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64;
            lo + (hi - lo) * u
        })
        .collect()
}

fn compile(src: &str) -> Program {
    Program::compile(&parse(src).unwrap(), &["x"]).unwrap()
}

/// 代理あり・なしの値（同じ点）
fn both(p: &Program, xs: &[f64]) -> (Vec<C>, Vec<C>) {
    let mut a = vec![C::new(0.0, 0.0); xs.len()];
    let mut b = a.clone();
    p.eval_batch(&[xs], &mut a);
    p.without_proxies().eval_batch(&[xs], &mut b);
    (a, b)
}

/// 差の最大 / 値の最大（元の関数の、有限な値で）。有限かどうかが違う点の数も返す
fn rel_error(a: &[C], b: &[C]) -> (f64, f64, usize) {
    let finite = |z: &C| z.re.is_finite() && z.im.is_finite();
    let scale = b.iter().filter(|z| finite(z)).fold(0.0f64, |m, z| m.max(z.norm()));
    let mut diff = 0.0f64;
    let mut mismatch = 0;
    for (x, y) in a.iter().zip(b) {
        match (finite(x), finite(y)) {
            (true, true) => diff = diff.max((x - y).norm()),
            (false, false) => {}
            _ => mismatch += 1,
        }
    }
    (diff / scale, scale, mismatch)
}

/// besselY(1, x) の真の値（mpmath。`tools/special-ref/make_q1.py`）。(範囲, x, 値)。範囲 0 は [0.1, 30.1]、1 は [1e-6, 30]
const BESSELY_REF: &[(u32, f64, f64)] = include!("data/proxy_bessely.inc");

/// 表 4 の 5 つの関数・範囲（と、端の特異点の besselY）で、差が値の最大の 1e-12 以下。
///
/// besselY だけは、元の関数そのものに値の最大の 1e-11 ほどの揺れがある（整数の次数の近くでずらす計算。N10 の表）。
/// 代理は揺れをならした多項式になるので、代理と元の関数の差は揺れの大きさになる（1e-12 の基準では測れない）。
/// besselY は真の値に対して「代理の誤差 ≤ 元の関数の誤差 + 値の最大の 1e-12」を確かめ、元の関数との差は 1e-10 以下を確かめる
#[test]
fn proxy_error_table() {
    let cases: [(&str, f64, f64, Option<u32>); 6] = [
        ("hypU(1, 2.5, x)", 0.1, 20.1, None),
        ("besselY(1, x)", 0.1, 30.1, Some(0)),
        ("besselJ(0, x)", 0.1, 30.1, None),
        ("airyAi(x)", -10.0, 10.0, None),
        ("erf(x)", -5.0, 5.0, None),
        ("besselY(1, x)", 1e-6, 30.0, Some(1)),
    ];
    println!("\n| 関数 | 範囲 | 区間 | exact | exact の幅 | 評価の回数 | 見積もり | 元の関数との差（2 万点） | 真の値との差: 代理・元の関数 |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for (src, lo, hi, reference) in cases {
        let p = compile(src).with_proxies(&[Interval::new(lo, hi)], 1 << 30);
        assert_eq!(p.proxy_count(), 1, "{src} の代理ができない");
        let px = &p.proxies()[0];
        let xs = random_points(lo, hi, 20_000);
        let (a, b) = both(&p, &xs);
        let (err, _, mismatch) = rel_error(&a, &b);
        // 真の値との差（besselY だけ）
        let truth = reference.map(|id| {
            let rows: Vec<&(u32, f64, f64)> = BESSELY_REF.iter().filter(|r| r.0 == id).collect();
            let xs: Vec<f64> = rows.iter().map(|r| r.1).collect();
            let want: Vec<C> = rows.iter().map(|r| C::new(r.2, 0.0)).collect();
            let (a, b) = both(&p, &xs);
            (rel_error(&a, &want).0, rel_error(&b, &want).0)
        });
        println!(
            "| `{src}` | [{lo}, {hi}] | {} | {} | {:.2e} | {} | {:.1e} | {err:.2e} | {} |",
            px.pieces.len(),
            px.exact_pieces(),
            px.exact_width(),
            px.evals,
            px.est_err,
            truth.map_or("—".to_string(), |(t, o)| format!("{t:.2e}・{o:.2e}"))
        );
        assert_eq!(mismatch, 0, "{src}: 有限かどうかが違う点がある");
        match truth {
            None => assert!(err <= 1e-12, "{src} の差が {err:e}（値の最大の 1e-12 以下のはず）"),
            Some((t, o)) => {
                assert!(t <= o + 1e-12, "{src}: 真の値との差が、代理 {t:e}・元の関数 {o:e}（代理が 1e-12 より大きく悪い）");
                assert!(err <= 1e-10, "{src} の元の関数との差が {err:e}（元の関数の揺れの大きさ 1e-10 以下のはず）");
            }
        }
        // exact の区間は端だけ（区間の両端の特異点の近く）
        for q in px.pieces.iter().filter(|q| q.exact) {
            assert!(q.lo == lo || q.hi == hi, "{src}: 端でない exact の区間 [{}, {}]", q.lo, q.hi);
        }
        if lo == 1e-6 {
            let left = &px.pieces[0];
            assert!(left.exact && left.hi < 0.05, "{src}: 端の特異点の近くが exact になっていない（[{}, {}]）", left.lo, left.hi);
        } else {
            assert_eq!(px.exact_pieces(), 0, "{src} に exact の区間がある");
        }
    }
}

/// 極を含む範囲（gamma(x) の [−5, 5]）: 極の近くは exact で、極の上の点は元の関数と同じ値（NaN・無限大）
#[test]
fn proxy_poles_of_gamma() {
    let (lo, hi) = (-5.0, 5.0);
    let p = compile("gamma(x)").with_proxies(&[Interval::new(lo, hi)], 1 << 30);
    assert_eq!(p.proxy_count(), 1);
    let px = &p.proxies()[0];
    // 極 0, −1, …, −5 は、どれも exact の区間に入る
    for k in 0..=5 {
        let pole = -(k as f64);
        let piece = px.piece_at(pole).expect("範囲の中");
        assert!(piece.exact, "極 {pole} の区間 [{}, {}] が exact でない", piece.lo, piece.hi);
        assert!(piece.hi - piece.lo < 0.05, "極 {pole} の exact の区間が広すぎる（[{}, {}]）", piece.lo, piece.hi);
    }
    // 極の上の点は、元の関数とビットまで同じ
    let poles: Vec<f64> = (0..=5).map(|k| -(k as f64)).collect();
    let (a, b) = both(&p, &poles);
    for (k, (x, y)) in a.iter().zip(&b).enumerate() {
        let same = |u: f64, v: f64| u.to_bits() == v.to_bits() || (u.is_nan() && v.is_nan());
        assert!(same(x.re, y.re) && same(x.im, y.im), "極 {}: 代理 {x} と元の関数 {y}", poles[k]);
    }
    // 極から離れた所の差は、値の最大の 1e-12 以下（極の近くの exact の区間は元の関数）
    let xs = random_points(lo, hi, 20_000);
    let (a, b) = both(&p, &xs);
    let (err, _, mismatch) = rel_error(&a, &b);
    assert_eq!(mismatch, 0);
    assert!(err <= 1e-12, "gamma(x) の差が {err:e}");
    // 点ごとの相対誤差も小さい（極の近くの大きな値に紛れない）
    let worst = a.iter().zip(&b).filter(|(_, y)| y.norm().is_finite() && y.norm() > 0.0).map(|(x, y)| (x - y).norm() / y.norm()).fold(0.0f64, f64::max);
    assert!(worst <= 1e-11, "gamma(x) の点ごとの相対誤差の最大が {worst:e}");
    println!("gamma(x) [−5, 5]: 区間 {}・exact {}（幅 {:.3e}）・評価 {} 回・差 {err:.2e}・点ごとの相対誤差の最大 {worst:.2e}", px.pieces.len(), px.exact_pieces(), px.exact_width(), px.evals);
}

/// 作る価値の見積もり: 点の数が少ない（2D の数点だけの計算）なら作らない。多ければ作る
#[test]
fn proxy_worth_estimate() {
    let p = compile("hypU(1, 2.5, x)");
    let boxes = [Interval::new(0.1, 20.1)];
    // classify_rect（2D の画素の判定）は 1 回に 5 点。数百点では作らない
    for points in [5, 100, 300] {
        assert_eq!(p.with_proxies(&boxes, points).proxy_count(), 0, "点 {points} で代理を作った");
    }
    let q = p.with_proxies(&boxes, 151 * 151);
    assert_eq!(q.proxy_count(), 1);
    // 作るのに使った評価の回数は、点の数の 1/20 まで
    assert!(q.proxies()[0].evals * 20 <= 151 * 151);
    // 画素の判定（classify_rect）などは compile したままの式で計算する（代理を作るのは plot の中の with_proxies だけ）
    let prog = Program::compile(&parse("besselJ(0, x) - y").unwrap(), &["x", "y"]).unwrap();
    assert_eq!(prog.proxy_count(), 0);
    let rect = graph_core::pixel::classify_rect(&prog, [0.0, 1.0, 0.0, 1.0], 3);
    assert_eq!(rect, graph_core::pixel::classify_rect(&prog.without_proxies(), [0.0, 1.0, 0.0, 1.0], 3));
}

/// 代理にしない式: 初等関数だけ・引数が 2 つ以上変数に依る・引数に特殊関数が入れ子・複素数の引数
#[test]
fn proxy_only_where_allowed() {
    let xy = |src: &str| Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
    let boxes = [Interval::new(-5.0, 5.0), Interval::new(-5.0, 5.0)];
    let big = 1 << 24;
    assert_eq!(xy("sin(x) cos(y)").with_proxies(&boxes, big).proxy_count(), 0);
    assert_eq!(xy("besselJ(x, y)").with_proxies(&boxes, big).proxy_count(), 0);
    assert_eq!(xy("abs(gamma(x + i y))").with_proxies(&boxes, big).proxy_count(), 0);
    // 外側の erf は引数に特殊関数が入れ子なので作らない。内側の besselJ(0, x) は作る
    assert_eq!(xy("erf(besselJ(0, x))").with_proxies(&boxes, big).proxy_count(), 1);
    // erf(x) と erf(y) は別々の代理
    assert_eq!(xy("erf(x) erf(y)").with_proxies(&boxes, big).proxy_count(), 2);
    // 引数が式（x² + y² + 0.1）でも、範囲が区間演算で求まれば作る
    let h = xy("hypU(1, 2.5, x^2+y^2+0.1)").with_proxies(&boxes, big);
    assert_eq!(h.proxy_count(), 1);
    let px = &h.proxies()[0];
    assert!((px.lo - 0.1).abs() < 1e-9 && (px.hi - 50.1).abs() < 1e-9, "[{}, {}]", px.lo, px.hi);
}

/// 画面と同じ入口で描く（範囲 ±5、細かさ 150・陰関数 80。`flat` なら 2D 表示）。`ranges` は媒介変数の範囲（"t" と [lo, hi]）
fn draw(src: &str, flat: bool, ranges: (&str, &[f64])) -> MeshResult {
    let rd = equation::rot_dims(3);
    plot(
        src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 150, 80, ranges.0, ranges.1, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// f32 の座標の差が「丸めの境目をまたいだだけ」か（隣の値）
fn next_f32(a: f32, b: f32) -> bool {
    f32::from_bits(a.to_bits().wrapping_add(1)) == b || f32::from_bits(a.to_bits().wrapping_sub(1)) == b
}

/// `p` の頂点のうち、`q` の頂点に `tol` より近いもの（座標ごとの差の最大で。f32 の隣の値は同じとみなす）が無いものの数
fn unmatched(p: &[f32], q: &[f32], tol: f64) -> usize {
    use std::collections::HashMap;
    let cell = 0.01f64;
    let key = |v: &[f32]| [0, 1, 2].map(|a| (v[a] as f64 / cell).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (i, v) in q.chunks_exact(3).enumerate() {
        if v.iter().all(|c| c.is_finite()) {
            grid.entry(key(v)).or_default().push(i);
        }
    }
    let near = |v: &[f32], w: &[f32]| (0..3).all(|a| v[a] == w[a] || next_f32(v[a], w[a]) || (v[a] as f64 - w[a] as f64).abs() <= tol);
    p.chunks_exact(3)
        .filter(|v| v.iter().all(|c| c.is_finite()))
        .filter(|v| {
            let k = key(v);
            let found = (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    (-1..=1).any(|dz| grid.get(&[k[0] + dx, k[1] + dy, k[2] + dz]).is_some_and(|ids| ids.iter().any(|&j| near(v, &q[3 * j..3 * j + 3]))))
                })
            });
            !found
        })
        .count()
}

/// 形: 代理あり・なしで、同じ三角形・同じ頂点の数になり、頂点の座標の差が表示範囲（10）の 1e-9 以下。
/// 頂点は f32 なので、倍精度の 1e-12 の差でも、丸めの境目をまたぐと f32 の 1 目盛り（4〜8 の値で 4.8e-7）だけ違う。その分は許す
/// （1 目盛りを超える差は無いことを確かめる）。メッシュの細かさは時間で変わるので、時間を測らない（`set_fixed_timing`）。
///
/// 陰関数だけは別: 格子の値を f32 で持って分かれ目（接する所の候補など）を決めるので、値の 1e-13 の差で格子の値が 1 目盛り変わると、
/// その近くだけ三角形の張り方が変わる（`gamma(x) / 5 + y / 5 - z = 0` で 3.9 万頂点のうち 138。面の精度 |F| の最大・平均は同じ）。
/// 陰関数は「相手に同じ頂点が無い頂点」が 1 % 以下を確かめる（形の欠け・余計は shape.rs の shape_report で見る）
#[test]
fn proxy_shapes_match() {
    graph_core::mesh::set_fixed_timing(true);
    let cases: [(&str, bool, (&str, &[f64])); 8] = [
        ("z = hypU(1, 2.5, x^2+y^2+0.1)", false, ("", &[])),
        ("z = erf(x) erf(y)", false, ("", &[])),
        ("y = besselY(1, x)", false, ("", &[])),
        ("z = 2 besselJ(0, 2 sqrt(x^2+y^2))", false, ("", &[])),
        ("z = airyAi(x) y", false, ("", &[])),
        ("(t, airyAi(t), 0)", false, ("t", &[-5.0, 3.0])),
        ("y = besselJ(0, x) + erf(x)", true, ("", &[])),
        ("gamma(x) / 5 + y / 5 - z = 0", false, ("", &[])),
    ];
    let range = 10.0;
    println!("\n| 式 | 頂点（あり・なし） | 差の最大 / 表示範囲 | f32 の 1 目盛りだけ違う座標 | 相手に同じ頂点が無い頂点 |");
    println!("|---|---|---|---|---|");
    for (src, flat, ranges) in cases {
        perf_options(true, false);
        let on = draw(src, flat, ranges);
        perf_options(false, false);
        let off = draw(src, flat, ranges);
        perf_options(true, false);
        assert!(on.kind().contains(PROXY_NOTE), "{src}: 式の説明に代理の 1 行が無い（{}）", on.kind());
        assert!(!off.kind().contains(PROXY_NOTE), "{src}: 代理なしの説明に代理の 1 行がある");
        let (p, q) = (on.positions(), off.positions());
        let implicit = src.ends_with("= 0");
        if implicit {
            let lost = unmatched(&p, &q, 1e-9 * range).max(unmatched(&q, &p, 1e-9 * range));
            println!("| `{src}` | {}・{} | — | — | {lost} |", p.len() / 3, q.len() / 3);
            assert!(lost * 100 <= q.len() / 3, "{src}: 相手に同じ頂点が無い頂点が {lost}（1 % を超える）");
            continue;
        }
        assert_eq!(p.len(), q.len(), "{src}: 頂点の数が違う");
        assert_eq!(on.indices(), off.indices(), "{src}: 三角形が違う");
        let mut worst = 0.0f64;
        let mut ulps = 0;
        for (a, b) in p.iter().zip(&q) {
            if a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) {
                continue;
            }
            if next_f32(*a, *b) {
                ulps += 1;
            } else {
                worst = worst.max((*a as f64 - *b as f64).abs());
            }
        }
        println!("| `{src}` | {}・{} | {:.1e} | {ulps} | 0 |", p.len() / 3, q.len() / 3, worst / range);
        assert!(worst <= 1e-9 * range, "{src}: 頂点の差が {worst:e}（f32 の 1 目盛りを超える）");
    }
    graph_core::mesh::set_fixed_timing(false);
}

/// 使わない所（D7）: 数値の手続き（定積分）を通った式は代理にしない。定数の値（eval_constant）は代理と関係なく同じ
#[test]
fn proxy_not_where_d7_forbids() {
    perf_options(true, false);
    let m = draw("y = @int(t,0,1)(besselJ(0, t x))", false, ("", &[]));
    assert!(!m.kind().contains(PROXY_NOTE), "積分の中で代理を使った（{}）", m.kind());
    let m = draw("y = besselJ(0, x)", false, ("", &[]));
    assert!(m.kind().contains(PROXY_NOTE), "{}", m.kind());
    for src in ["besselY(1, 2.5)", "hypU(1, 2.5, 3.7)", "gamma(-2.5)", "erf(0.3)"] {
        perf_options(true, false);
        let a = equation::eval_constant(src).unwrap();
        perf_options(false, false);
        let b = equation::eval_constant(src).unwrap();
        assert_eq!(a.to_bits(), b.to_bits(), "{src}");
    }
    perf_options(true, false);
}
