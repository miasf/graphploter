//! 止まらない守りの器（`docs/plan-bugfix.md` の 2.3。BF16）。
//!
//! 利用者の設定に上限を付けない所（項の多い Σ・Π、素数の篩の N、リストの要素ごとの図形）は、1 回の頼みの持ち時間（作業の切れ目）で区切る。
//! 1 回目は途中の値と知らせ（`MeshResult::unfinished`）を返し、同じ頼みを続けると知らせが消えて、1 回で計算したものとビットまで同じになる。
//! `mesh::set_fixed_timing(true)` の間は区切らない。

use graph_core::{definitions, mesh, plot, primes, timing, MeshResult};

/// 3 次元・既定に近い範囲で描く（`ellipsis.rs` の `run` と同じ入口。時間で区切るかは呼ぶ側が決める）
fn run(src: &str) -> MeshResult {
    definitions("");
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        24,
        "t",
        &[0.0, 5.0],
        "",
        &[],
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 定数の式の値（`values()` の並びの 6 番目）
fn scalar(r: &MeshResult) -> f64 {
    r.values()[5]
}

/// 作業の切れ目 `slice_ms` で区切って、知らせが消えるまで同じ頼みを出す。(1 回目, 最後, 頼んだ回数)
fn until_done(src: &str, slice_ms: f64) -> (MeshResult, MeshResult, usize) {
    mesh::set_fixed_timing(false);
    timing::forget_all();
    timing::set_work_slice(slice_ms);
    let first = run(src);
    let mut last = run(src);
    let mut calls = 2;
    while !last.unfinished().is_empty() {
        last = run(src);
        calls += 1;
        assert!(calls < 100_000, "{src}: 終わらない");
    }
    (first, last, calls)
}

/// 区切らずに 1 回で計算する
fn at_once(src: &str) -> MeshResult {
    timing::forget_all();
    mesh::set_fixed_timing(true);
    let r = run(src);
    mesh::set_fixed_timing(false);
    r
}

#[test]
fn many_terms_are_sliced_and_resumed() {
    mesh::set_fixed_timing(false);
    timing::forget_all();
    timing::set_work_slice(50.0);
    // 滑らかな項の和・閉じた形のある積は、区切らずにすぐ答える
    for (src, want) in [("@sum(k,1,10^(12)) ((1)/(k^(2)))", std::f64::consts::PI.powi(2) / 6.0 - 1e-12), ("@prod(k,2,3*10^(7)) (1-((1)/(k^(2))))", 0.5 + 0.5 / 3e7)] {
        let r = run(src);
        assert!(r.unfinished().is_empty() && (scalar(&r) - want).abs() < 1e-14, "{src}: {}", scalar(&r));
    }
    // 速く振動する項 10¹² 個（1 回では終わらない）: 途中の値と知らせ
    let src = "@sum(k,1,10^(12)) (((sin(k))^(2))/(k^(2)))";
    let r = run(src);
    assert!(r.unfinished().starts_with("k ≤ "), "{}", r.unfinished());
    assert!(r.kind().contains("（途中の値（k ≤ "), "{}", r.kind());
    let v = scalar(&r);
    assert!(v > 1.07 && v < (std::f64::consts::PI - 1.0) / 2.0, "{v}");
    // 続けると先へ進む（途中の値が増える）
    let r2 = run(src);
    assert!(scalar(&r2) > v, "{} ≤ {v}", scalar(&r2));
    // 同じ Σ を 1 つの行で 2 回使っても、同じ頼みの中では進めない（2 つの途中の値がそろう）
    let twice = run("@sum(k,1,10^(12)) (((sin(k))^(2))/(k^(2)))-@sum(k,1,10^(12)) (((sin(k))^(2))/(k^(2)))");
    assert_eq!(scalar(&twice), 0.0);

    // 10⁸ 項: 続けると知らせが消え、1 回で計算した値とビットまで同じ（Π も）
    for src in ["@sum(k,1,10^(8)) (((sin(k))^(2))/(k^(2)))", "@prod(k,2,3*10^(7)) (1-(((sin(k))^(2))/(k^(2))))"] {
        let (first, last, calls) = until_done(src, 20.0);
        assert!(calls > 2, "{src}: {calls} 回");
        assert!(!first.unfinished().is_empty() && first.kind().contains("途中の値"), "{src}: {}", first.kind());
        assert!(last.unfinished().is_empty() && !last.kind().contains("途中"), "{src}: {}", last.kind());
        assert_eq!(scalar(&last).to_bits(), scalar(&at_once(src)).to_bits(), "{src}");
    }
}

#[test]
fn prime_sieve_is_sliced_and_resumed() {
    // N = 2³⁰: 1 回目は途中の値（素数 ≤ m まで篩った部分和に残りの見積もり）と知らせ
    primes::set_limit(1 << 30);
    mesh::set_fixed_timing(false);
    timing::forget_all();
    timing::set_work_slice(50.0);
    let src = "@sumset(p; ⊤) ((1)/(p^(2)))";
    let r = run(src);
    assert!(r.unfinished().starts_with("素数 ≤ "), "{}", r.unfinished());
    assert!(r.kind().contains("（途中の値（素数 ≤ "), "{}", r.kind());
    // Σ_p 1/p² = 0.4522474200410655（途中でも残りの見積もりを足すので近い）
    assert!((scalar(&r) - 0.452_247_420_041_065_5).abs() < 1e-8, "{}", scalar(&r));

    // N = 2²⁶ を続けて最後まで: 1 回で篩ったものとビットまで同じ（積も）
    primes::set_limit(1 << 26);
    for src in [src, "@prodset(p; ⊤) ((1)/(1-p^(-2)))"] {
        let (first, last, calls) = until_done(src, 10.0);
        assert!(calls > 2, "{src}: {calls} 回");
        assert!(first.kind().contains("途中の値（素数 ≤ "), "{src}: {}", first.kind());
        assert!(last.unfinished().is_empty() && last.kind().contains("素数 67,108,864 まで。残りは見積もり"), "{src}: {}", last.kind());
        assert_eq!(scalar(&last).to_bits(), scalar(&at_once(src)).to_bits(), "{src}");
    }
    primes::set_limit(primes::DEFAULT_LIMIT);
}

#[test]
fn list_parts_are_sliced_and_resumed() {
    // 要素ごとの図形 1,024 個: 1 回目は作った分だけと知らせ、続けると 1 回で作った図とビットまで同じ
    let src = "z=[1,…,32] x+[1,…,32]";
    // 先に 1 回作って、式の準備を済ませておく: 1 回目の頼みは、準備にかかった時間と同じだけ仕事を進める（timing::job）ので、
    // 混んだ機械で準備に時間がかかると、1 回目で全部作り終わる（2026-12-25 の CI）
    let once = at_once(src);
    let (first, last, calls) = until_done(src, 40.0);
    assert!(calls > 2, "{calls} 回");
    assert!(first.unfinished().starts_with("図形 1,024 個のうち "), "{}", first.unfinished());
    assert!(first.kind().contains("個まで描きました"), "{}", first.kind());
    assert!(first.positions().len() < last.positions().len());
    assert!(last.unfinished().is_empty() && last.kind().starts_with("z = f(x, y) × 1024"), "{}", last.kind());
    assert_eq!(last.kind(), once.kind());
    let bits = |m: &MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&last), bits(&once));
    assert_eq!(last.indices(), once.indices());
}

/// BF17: 座標を含む、項の多い有限の Σ（点ごとに足す命令）も区切る。1 回目は途中の曲面（k ≤ K まで）と知らせ、
/// 続けると知らせが消え、1 回で足した曲面とビットまで同じ（点ごとの途中の和を覚えて続きから足す）
#[test]
fn pointwise_series_is_sliced_and_resumed() {
    graph_core::pointwise::series::forget_all();
    let src = "z=@sum(k,1,4*10^(5)) ((sin (k x))/(k))";
    let (first, last, calls) = until_done(src, 20.0);
    assert!(calls > 2, "{calls} 回");
    assert!(first.unfinished().starts_with("k ≤ "), "{}", first.unfinished());
    assert!(first.kind().contains("途中の値（k ≤ "), "{}", first.kind());
    assert!(last.unfinished().is_empty() && !last.kind().contains("途中"), "{}", last.kind());
    graph_core::pointwise::series::forget_all();
    let once = at_once(src);
    let bits = |m: &MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&last), bits(&once));
}

/// BF17: 集合の上の Σ の添字の候補（上限なし）を調べるのも区切る。1 回目は「添字の候補 N 個のうち k 個まで調べました」と途中の値、
/// 続けると知らせが消え、1 回で調べた値とビットまで同じ
#[test]
fn index_candidates_are_sliced_and_resumed() {
    let src = "@sumset(i; 1<=i<=300000, mod(i,3)=1) ((1)/(i^(2)))";
    let (first, last, calls) = until_done(src, 20.0);
    assert!(calls > 2, "{calls} 回");
    assert!(first.unfinished().starts_with("添字の候補 300,000 個のうち "), "{}", first.unfinished());
    assert!(first.kind().contains("個まで調べました"), "{}", first.kind());
    assert!(last.unfinished().is_empty() && !last.kind().contains("調べました"), "{}", last.kind());
    assert_eq!(scalar(&last).to_bits(), scalar(&at_once(src)).to_bits());
    let want: f64 = (0..100_000).map(|j| 1.0 / (3.0 * f64::from(j) + 1.0).powi(2)).sum();
    assert!((scalar(&last) - want).abs() < 1e-14, "{}", scalar(&last));
}

/// #359: リストの図形をまとめた形が記憶の上限を超えたら、そこで止めて「記憶が足りないので … 個まで描きました」（止まらない。続きは頼まない）
#[test]
fn list_parts_stop_at_the_memory_limit() {
    mesh::set_fixed_timing(true);
    timing::forget_all();
    let once = run("z=[1,…,8] x+[1,…,8]");
    let one = run("z=1 x+1");
    let per = 4 * (one.positions().len() + one.normals().len() + one.indices().len());
    graph_core::set_list_memory_limit(Some(per * 10));
    let r = run("z=[1,…,8] x+[1,…,8]");
    graph_core::set_list_memory_limit(None);
    mesh::set_fixed_timing(false);
    assert!(r.unfinished().is_empty(), "{}", r.unfinished());
    assert!(r.kind().contains("記憶が足りないので図形 64 個のうち "), "{}", r.kind());
    assert!(r.positions().len() < once.positions().len() && !r.positions().is_empty());
}

#[test]
fn fixed_timing_does_not_slice() {
    // set_fixed_timing(true) の間は、切れ目がどれだけ短くても 1 回で最後まで
    mesh::set_fixed_timing(true);
    timing::forget_all();
    timing::set_work_slice(0.001);
    let r = run("@sum(k,1,3*10^(7)) ((1)/(k^(2)))");
    assert!(r.unfinished().is_empty());
    assert!(!r.kind().contains("途中"), "{}", r.kind());
    let r = run("z=[1,…,16] x+[1,…,16]");
    assert!(r.unfinished().is_empty() && r.kind().starts_with("z = f(x, y) × 256"), "{}", r.kind());
    mesh::set_fixed_timing(false);
    timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
}

#[test]
fn count_texts() {
    assert_eq!(timing::count_text(999_999.0), "999,999");
    assert_eq!(timing::count_text(3_200_000_000.0), "3.2×10⁹");
    assert_eq!(timing::count_text(9_960_000.0), "1.0×10⁷");
    assert_eq!(timing::count_text(1e12), "1.0×10¹²");
}
