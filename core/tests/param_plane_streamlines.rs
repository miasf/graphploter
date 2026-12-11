//! 文書 18（`docs/plan-param-plane.md`）の PP5: 流線の打ち切り。
//!
//! 線形の系 $\mathbf x' = A\mathbf x$、$A = \begin{pmatrix} a & b \\ c & d \end{pmatrix}$ のベクトル場の流線（3 本 = 始点の格子は各軸 3 本の目安）を、
//! 画面と同じ入口（`plot`、2D 表示・次元 3、範囲 $[-4, 4] \times [-3, 3]$）で描き、打ち切りを切った線（直す前と同じ）と比べる。
//!
//! - 吸い込み・湧き出し（平衡点に吸い込まれる線がある）: 打ち切った線は、直す前の線の連続した一部（ビットまで同じ）で、
//!   捨てた点は全部、残した端の点から対角線の $10^{-3}$ 倍以内
//! - 中心・鞍点（吸い込まれる線が無い）: 直す前とビットまで同じ
//! - 時間（`timing` の印）: 吸い込み・湧き出しの 3 つで 20 ms 以内

use graph_core::{definitions, equation, field::set_stream_stall_off, field_style, mesh::set_fixed_timing, plot};
use std::f64::consts::TAU;

/// 表示範囲 [x の最小, 最大, y …, z …]（1.2 の測りと同じ）
const DOM: [f64; 6] = [-4.0, 4.0, -3.0, 3.0, -3.0, 3.0];
/// 流線の始点の各軸の数（⚙ の「流線 3 本」）
const STREAM: u32 = 3;

/// 渦の吸い込み・結節の吸い込み・渦の湧き出し（計画の完了の条件の 3 つ）
const SINKS: [(&str, [f64; 4]); 3] =
    [("渦の吸い込み", [-0.5, -2.0, 2.0, -0.5]), ("結節の吸い込み", [-1.0, 0.0, 0.0, -2.0]), ("渦の湧き出し", [0.5, -2.0, 2.0, 0.5])];
/// 中心・鞍点
const OTHERS: [(&str, [f64; 4]); 2] = [("中心", [0.0, -1.0, 1.0, 0.0]), ("鞍点", [1.0, 0.0, 0.0, -1.0])];

fn diag() -> f64 {
    ((DOM[1] - DOM[0]).powi(2) + (DOM[3] - DOM[2]).powi(2) + (DOM[5] - DOM[4]).powi(2)).sqrt()
}

/// 流線の点（NaN で区切った線ごと）と、点ごとの色の値（線ごと）
struct Lines {
    pts: Vec<Vec<[f32; 3]>>,
    vals: Vec<Vec<f32>>,
}

/// 場 `(a x + b y, c x + d y)` の流線を描く。`stall_off` なら打ち切りを切る（直す前と同じ）
fn stream(abcd: [f64; 4], stall_off: bool) -> Lines {
    set_fixed_timing(true);
    definitions("");
    field_style(0, false, STREAM, 0.0, true);
    set_stream_stall_off(stall_off);
    let rd = equation::rot_dims(3);
    // パラメータの値は (実部, 虚部) の組
    let values: Vec<f64> = abcd.iter().flat_map(|&v| [v, 0.0]).collect();
    let m = plot(
        "(a*x+b*y,c*x+d*y)", &DOM, 150, 80, "u,v", &[0.0, TAU, 0.0, TAU], "a,b,c,d", &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, true, 1, true, 0,
    );
    set_stream_stall_off(false);
    let mut m = m.unwrap_or_else(|_| panic!("{abcd:?}: 誤り"));
    assert!(m.kind().contains("流線"), "{abcd:?}: {}", m.kind());
    let (flat, vals) = (m.take_outline(), m.take_outline_values());
    assert_eq!(flat.len(), vals.len() * 3);
    let (mut pts, mut vs) = (vec![vec![]], vec![vec![]]);
    for (p, v) in flat.chunks_exact(3).zip(&vals) {
        if p[0].is_nan() {
            pts.push(vec![]);
            vs.push(vec![]);
        } else {
            pts.last_mut().unwrap().push([p[0], p[1], p[2]]);
            vs.last_mut().unwrap().push(*v);
        }
    }
    Lines { pts, vals: vs }
}

fn same_bits(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f64 {
    a.iter().zip(&b).map(|(x, y)| (*x as f64 - *y as f64).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn sinks_keep_a_bit_identical_part_and_drop_only_points_near_the_end() {
    let d = diag();
    for (name, abcd) in SINKS {
        let old = stream(abcd, true);
        let new = stream(abcd, false);
        assert_eq!(old.pts.len(), new.pts.len(), "{name}: 線の数");
        let (mut dropped, mut far) = (0usize, 0.0f64);
        for (k, (o, n)) in old.pts.iter().zip(&new.pts).enumerate() {
            assert!(!n.is_empty() && n.len() <= o.len(), "{name} 線 {k}: {} → {}", o.len(), n.len());
            // 打ち切った線は、前の線の連続した一部（前は後ろ向きの端、後ろは前向きの端を切る）
            let off = o.iter().position(|p| same_bits(*p, n[0])).unwrap_or_else(|| panic!("{name} 線 {k}: 始まりの点が前の線に無い"));
            assert!(off + n.len() <= o.len(), "{name} 線 {k}");
            for (j, p) in n.iter().enumerate() {
                assert!(same_bits(*p, o[off + j]), "{name} 線 {k} 点 {j}: {p:?} ≠ {:?}", o[off + j]);
                assert_eq!(new.vals[k][j].to_bits(), old.vals[k][off + j].to_bits(), "{name} 線 {k} 点 {j} の値");
            }
            // 捨てた点は、残した端の点から対角線の 10⁻³ 倍以内
            for p in &o[..off] {
                far = far.max(dist(*p, n[0]) / d);
            }
            for p in &o[off + n.len()..] {
                far = far.max(dist(*p, *n.last().unwrap()) / d);
            }
            dropped += o.len() - n.len();
        }
        let (before, after) = (old.pts.iter().map(Vec::len).sum::<usize>(), new.pts.iter().map(Vec::len).sum::<usize>());
        eprintln!("{name}: 点 {before} → {after}（捨てた点 {dropped}）。捨てた点の、残した端からの最大の距離 = 対角線の {far:.2e} 倍");
        assert!(far <= 1e-3, "{name}: 捨てた点が端から対角線の {far:.2e} 倍");
        // 吸い込まれる線を実際に切っている
        assert!(dropped > before / 2, "{name}: 捨てた点 {dropped} / {before}");
    }
}

#[test]
fn centers_and_saddles_are_bit_identical() {
    for (name, abcd) in OTHERS {
        let old = stream(abcd, true);
        let new = stream(abcd, false);
        assert_eq!(old.pts.len(), new.pts.len(), "{name}: 線の数");
        for (k, (o, n)) in old.pts.iter().zip(&new.pts).enumerate() {
            assert_eq!(o.len(), n.len(), "{name} 線 {k}: 点の数");
            assert!(o.iter().zip(n).all(|(a, b)| same_bits(*a, *b)), "{name} 線 {k}");
            assert!(old.vals[k].iter().zip(&new.vals[k]).all(|(a, b)| a.to_bits() == b.to_bits()), "{name} 線 {k} の値");
        }
    }
}

/// 中央値（ms）
fn time_ms(abcd: [f64; 4], stall_off: bool) -> f64 {
    let mut ts: Vec<f64> = (0..5)
        .map(|_| {
            let t = std::time::Instant::now();
            let l = stream(abcd, stall_off);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            assert!(!l.pts.is_empty());
            ms
        })
        .collect();
    ts.sort_by(f64::total_cmp);
    ts[ts.len() / 2]
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測る（--features timing）")]
fn sinks_take_under_20_ms() {
    for (name, abcd) in SINKS.iter().chain(&OTHERS) {
        let (before, after) = (time_ms(*abcd, true), time_ms(*abcd, false));
        eprintln!("{name} {abcd:?}: 打ち切り無し {before:.1} ms → 打ち切り {after:.1} ms");
        if SINKS.iter().any(|(n, _)| n == name) {
            assert!(after < 20.0, "{name}: {after:.1} ms");
        }
    }
}
