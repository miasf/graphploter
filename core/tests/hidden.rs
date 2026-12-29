//! 表示していない座標（w 以降）の見せ方（計画 11 章の H1）。画面と同じ入口（`graph_core::plot`）で確かめる

use graph_core::{equation, hidden_style, plot, MeshResult};

const R: f64 = 3.0;

/// `dims` 次元で x, y, z を表示（断面の値はすべて 0）。`style` を [`hidden_style`] で渡してから描く
fn run(src: &str, dims: u32, style: &[f64]) -> Result<MeshResult, ()> {
    run_stacked(src, dims, style, &vec![f64::NAN; 2 * dims as usize])
}

/// [`run`] で、次元の設定の「範囲で重ねる」（座標ごとの [最小, 最大]。重ねない座標は NaN）を付ける版
fn run_stacked(src: &str, dims: u32, style: &[f64], coord_ranges: &[f64]) -> Result<MeshResult, ()> {
    let n = dims as usize;
    let rd = equation::rot_dims(n);
    hidden_style(style.to_vec());
    plot(
        src, &[-R, R, -R, R, -R, R], 48, 40, "", &[], "", &[], "", dims, &[0, 1, 2], &vec![0.0; n], coord_ranges, "",
        &[], 16, &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .map_err(|_| ())
}

/// 見せ方・枚数・座標ごとの範囲（指定しない座標は NaN）
fn style(mode: f64, count: f64, dims: usize, ranges: &[(usize, f64, f64)]) -> Vec<f64> {
    let mut v = vec![mode, count];
    v.extend(std::iter::repeat_n(f64::NAN, 2 * dims));
    for &(k, a, b) in ranges {
        v[2 + 2 * k] = a;
        v[3 + 2 * k] = b;
    }
    v
}

#[test]
fn layers_of_level_sets() {
    let m = run("w = x^2 + y^2 + z^2", 4, &style(1.0, 5.0, 4, &[(3, 1.0, 5.0)])).unwrap();
    assert_eq!(m.kind(), "陰関数（w で 5 枚）");
    assert_eq!(m.value_range(), vec![1.0, 5.0]);
    let (p, c) = (m.positions(), m.complex_values());
    assert_eq!(c.len(), p.len());
    let mut seen = std::collections::BTreeSet::new();
    for (q, v) in p.chunks_exact(3).zip(c.chunks_exact(3)) {
        let w = v[0] as f64;
        seen.insert((w * 10.0).round() as i64);
        let r2 = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]) as f64;
        assert!((r2 - w).abs() < 0.05 * w.max(1.0), "{q:?} {w}");
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![10, 20, 30, 40, 50]);
    // 2 つの座標を使う式（5 次元）: 全部の組み合わせ
    let m = run("w = x + w_2 z", 5, &style(1.0, 3.0, 5, &[(3, -1.0, 1.0), (4, 0.0, 2.0)])).unwrap();
    assert!(m.kind().ends_with("（w で 9 枚）"), "{}", m.kind());
    // 表示していない座標を使わない式は、今までと同じ
    let a = run("x^2 + y^2 + z^2 = 4", 4, &style(1.0, 5.0, 4, &[(3, 1.0, 5.0)])).unwrap();
    let b = run("x^2 + y^2 + z^2 = 4", 4, &[]).unwrap();
    assert_eq!(a.positions(), b.positions());
    assert!(a.value_range().is_empty());
}

#[test]
fn planes_by_value() {
    let m = run("w = x + 2y - z", 4, &style(2.0, 3.0, 4, &[(3, -5.0, 5.0)])).unwrap();
    assert_eq!(m.kind(), "w の値で断面を塗り分け（9 枚）");
    let (p, c) = (m.positions(), m.complex_values());
    assert!(!m.indices().is_empty());
    for (q, v) in p.chunks_exact(3).zip(c.chunks_exact(3)) {
        assert!((v[0] - (q[0] + 2.0 * q[1] - q[2])).abs() < 1e-4);
    }
    // 形が違う式はエラー（エラーの JsError はネイティブでは作れないので、判定の関数を直接呼ぶ）
    let sp = equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
    let field = |src: &str| equation::hidden_field(src, &Default::default(), &sp).map(|(_, k)| k);
    assert_eq!(field("w = x + 2y - z"), Ok(3));
    assert_eq!(field("x y = w"), Ok(3));
    for src in ["x^2 + w^2 = 1", "w = w x", "z = x + w", "w = [1, 2] x", "w = x, z = 0"] {
        assert!(field(src).is_err(), "{src}");
    }
}

#[test]
fn volume_values() {
    let mut m = run("w = x y z", 4, &style(3.0, 5.0, 4, &[(3, -1.0, 1.0)])).unwrap();
    let n = m.volume_n() as usize;
    assert_eq!(n, 40);
    assert_eq!(m.kind(), "w の値の伝達関数（40³）");
    let v = m.take_volume();
    assert_eq!(v.len(), n * n * n);
    let at = |i: usize| -R + 2.0 * R * i as f64 / (n - 1) as f64;
    for (x, y, z) in [(0, 0, 0), (5, 17, 39), (39, 2, 11)] {
        let want = at(x) * at(y) * at(z);
        assert!((v[(z * n + y) * n + x] as f64 - want).abs() < 1e-4, "{x} {y} {z}");
    }
    // 呼ぶのは 1 回だけ: 次の plot はふつうの断面
    let m = run("w = x y z", 4, &[]).unwrap();
    assert_eq!(m.volume_n(), 0);
}

#[test]
fn the_edge_of_a_partly_defined_field_is_where_it_ends() {
    // 値のある所の境目（球・斜めの平面・根号）: 距離の符号は値の有無、大きさは本当の距離
    type D = fn([f32; 3]) -> f32;
    let cases: [(&str, D); 3] = [
        ("w = sqrt(4 - x^2 - y^2 - z^2)", |p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - 2.0),
        ("w = x sqrt(1 - x - y - z)", |p| (p[0] + p[1] + p[2] - 1.0) / 3f32.sqrt()),
        ("w = y + sqrt(x - 0.37)", |p| 0.37 - p[0]),
    ];
    for (src, want) in cases {
        let mut m = run(src, 4, &style(3.0, 5.0, 4, &[(3, -3.0, 3.0)])).unwrap();
        let n = m.volume_n() as usize;
        // 値のある所を囲む箱で取り直した格子（斜めの平面は箱のほとんどを占めるので、表示範囲のまま）
        let mut b = m.volume_box();
        assert_eq!(b.is_empty(), src.contains("1 - x"), "{src} {b:?}");
        if b.is_empty() {
            b = vec![-R, R, -R, R, -R, R];
        } else if src.contains("x - 0.37") {
            assert!(b[0] < 0.37 && b[0] > 0.2 && b[1..] == [R, -R, R, -R, R], "{b:?}");
        } else {
            assert!(b.chunks(2).all(|r| r[0] <= -2.0 && r[0] > -2.2 && r[1] >= 2.0 && r[1] < 2.2), "{b:?}");
        }
        let (v, e) = (m.take_volume(), m.take_volume_edge());
        assert_eq!(e.len(), v.len(), "{src}");
        let h = ((b[1] - b[0]) / (n - 1) as f64) as f32;
        let at = |i: usize, n: usize| -> [f32; 3] {
            let q = [i % n, i / n % n, i / n / n];
            std::array::from_fn(|a| (b[2 * a] + (b[2 * a + 1] - b[2 * a]) * q[a] as f64 / (n - 1) as f64) as f32)
        };
        let mut close = 0;
        for i in 0..v.len() {
            assert_eq!(v[i].is_finite(), e[i] < 0.0, "{src} {i}");
            let d = want(at(i, n));
            // 境目に接する点（曲がった縁は 1 マスの 1 割まで）
            if d.abs() < 0.5 * h {
                close += 1;
                assert!((e[i] - d).abs() < 0.12 * h, "{src} {:?} {} {d}", at(i, n), e[i]);
            }
        }
        assert!(close > 100, "{src} {close}");
    }
    // どこでも値があるなら空
    assert!(run("w = x y z", 4, &style(3.0, 5.0, 4, &[(3, -1.0, 1.0)])).unwrap().take_volume_edge().is_empty());
}

#[test]
fn own_style_wins_over_global_stack() {
    // 次元の設定で w を「範囲で重ねる」（0 〜 2）にしていても、式の見せ方が断面以外なら、式の設定を使う
    let stack = [f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, 0.0, 2.0];
    let m = run_stacked("w = x^2 + y^2 + z^2", 4, &[], &stack).unwrap();
    assert_eq!(m.kind(), "範囲で重ねた立体");
    let m = run_stacked("w = x^2 + y^2 + z^2", 4, &style(1.0, 5.0, 4, &[(3, 1.0, 5.0)]), &stack).unwrap();
    assert_eq!(m.kind(), "陰関数（w で 5 枚）");
}

#[test]
fn stacked_by_own_range() {
    // 式ごとの「範囲で重ねる」: 1 ≤ w ≤ 4 なら、1 ≤ x² + y² + z² ≤ 4 の殻（境界は半径 1 と 2 の球）
    let m = run("w = x^2 + y^2 + z^2", 4, &style(4.0, 5.0, 4, &[(3, 1.0, 4.0)])).unwrap();
    assert_eq!(m.kind(), "範囲で重ねた立体");
    let p = m.positions();
    assert!(!p.is_empty());
    for q in p.chunks_exact(3) {
        let r = ((q[0] * q[0] + q[1] * q[1] + q[2] * q[2]) as f64).sqrt();
        assert!((r - 1.0).abs() < 0.1 || (r - 2.0).abs() < 0.1, "{r}");
    }
    // 範囲が 1 点なら断面
    let m = run("w = x^2 + y^2 + z^2", 4, &style(4.0, 5.0, 4, &[(3, 1.0, 1.0)])).unwrap();
    assert_eq!(m.kind(), "陰関数");
}

#[test]
fn fixed_coordinates_do_not_reduce_layers() {
    // 6 次元: z だけ動かし、w₂・w₃ は範囲が 1 点（固定）。枚数は z の 7 枚のまま
    let mut st = style(1.0, 7.0, 6, &[(2, -1.5, 1.5), (4, 0.0, 0.0), (5, 0.0, 0.0)]);
    st.truncate(2 + 12);
    let m = {
        let rd = equation::rot_dims(6);
        hidden_style(st);
        plot(
            "(x + i w)^2 + (y + i w_2)^2 + (z + i w_3)^2 = 1", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 48, 40, "", &[], "", &[], "", 6,
            &[0, 3, 1], &[0.0; 6], &[f64::NAN; 12], "", &[], 16, &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1,
            false, 0,
        )
        .ok()
        .unwrap()
    };
    assert!(m.kind().ends_with("（z で 7 枚）"), "{}", m.kind());
    assert!(m.curve());
    // 曲線をまとめても、頂点ごとの値の数は頂点の数と同じ（区切りの点の分も入る）
    assert_eq!(m.complex_values().len(), m.positions().len());
}

#[test]
fn coarse_version_keeps_values() {
    // サンプル「w = sin x + sin y + sin z の等値面」: 動かしている間に描く粗い版（自分の頂点を持つ）にも、同じ値が付く
    // （付かないと、描画側が位置を値の代わりに使い、動かすと x の向きに色が変わっていた）
    let rd = equation::rot_dims(4);
    hidden_style(style(1.0, 5.0, 4, &[(3, -2.0, 2.0)]));
    let mut m = plot(
        "w = sin x + sin y + sin z", &[-10.0, 10.0, -10.0, 10.0, -6.0, 6.0], 64, 80, "", &[], "", &[], "", 4, &[0, 1, 2], &[0.0; 4],
        &[f64::NAN; 8], "", &[], 16, &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .ok()
    .unwrap();
    assert!(m.has_lod_mesh(), "粗い版がある");
    let (lc, lp) = (m.take_lod_complex_values(), m.take_lod_positions());
    assert_eq!(lc.len(), lp.len());
    assert!(lc.chunks_exact(3).all(|v| [-2.0, -1.0, 0.0, 1.0, 2.0].contains(&v[0])), "粗い版の値は w の値のどれか");
}

/// 陰関数の F の値の伝達関数（見せ方 5）: F の値の格子と、|F| の分布から決めた色の範囲 [−q, q]
#[test]
fn implicit_field_values() {
    let mut m = run("x^2 + y^2 + z^2 = 4", 3, &style(5.0, 4.0, 3, &[])).unwrap();
    let n = m.volume_n() as usize;
    assert_eq!(n, 40);
    assert_eq!(m.kind(), "陰関数の F の値の伝達関数（40³）");
    let vr = m.value_range();
    assert!(vr[0] < 0.0 && (vr[0] + vr[1]).abs() < 1e-9, "{vr:?}");
    let v = m.take_volume();
    let at = |i: usize| -R + 2.0 * R * i as f64 / (n - 1) as f64;
    for (x, y, z) in [(0, 0, 0), (5, 17, 39), (20, 20, 20)] {
        let f = at(x).powi(2) + at(y).powi(2) + at(z).powi(2) - 4.0;
        assert!(((v[(z * n + y) * n + x] as f64).abs() - f.abs()).abs() < 1e-3, "{x} {y} {z}");
    }
    // 表示していない座標は断面の値（次元の設定の「範囲で重ねる」より優先）
    let mut ranges = vec![f64::NAN; 8];
    ranges[6] = -1.0;
    ranges[7] = 1.0;
    let mut m = run_stacked("x^2 + y^2 + z^2 + w = 4", 4, &style(5.0, 4.0, 4, &[]), &ranges).unwrap();
    assert!(m.kind().starts_with("陰関数の F"), "{}", m.kind());
    let n = m.volume_n() as usize;
    let v = m.take_volume();
    let i = n / 2;
    let c = -R + 2.0 * R * i as f64 / (n - 1) as f64;
    assert!(((v[(i * n + i) * n + i] as f64).abs() - (3.0 * c * c - 4.0).abs()).abs() < 1e-3);
}

/// 値が複素数の伝達関数: 実部・虚部の組（長さ 2n³）と、|f| の範囲 [0, q]
#[test]
fn complex_volume_values() {
    // 複素数の陰関数の F の値
    let mut m = run("(x + i y)^2 - z = 0", 3, &style(5.0, 4.0, 3, &[])).unwrap();
    let n = m.volume_n() as usize;
    assert!(m.kind().starts_with("複素数の陰関数の F の値の伝達関数（色は偏角"), "{}", m.kind());
    let vr = m.value_range();
    assert!(vr[0] == 0.0 && vr[1] > 0.0, "{vr:?}");
    let v = m.take_volume();
    assert_eq!(v.len(), 2 * n * n * n);
    let at = |i: usize| -R + 2.0 * R * i as f64 / (n - 1) as f64;
    for (x, y, z) in [(0, 0, 0), (5, 17, 39), (30, 8, 20)] {
        let (a, b, c) = (at(x), at(y), at(z));
        // (a + i b)² − c の実部・虚部（符号は左辺 − 右辺か逆かによらず、大きさを比べる）
        let (re, im) = (a * a - b * b - c, 2.0 * a * b);
        let k = 2 * ((z * n + y) * n + x);
        let got = ((v[k] as f64).powi(2) + (v[k + 1] as f64).powi(2)).sqrt();
        assert!((got - (re * re + im * im).sqrt()).abs() < 1e-3, "{x} {y} {z}");
    }
    // w = f(x, y, z) で f が複素数
    let mut m = run("w = (x + i y)^2 + z", 4, &style(3.0, 5.0, 4, &[(3, -1.0, 1.0)])).unwrap();
    assert!(m.kind().contains("複素数。色は偏角"), "{}", m.kind());
    let n = m.volume_n() as usize;
    assert_eq!(m.take_volume().len(), 2 * n * n * n);
    assert_eq!(m.value_range()[0], 0.0);
}

/// 不等式の領域の霧（見せ方 6）: 境目までの距離の見積もり（負なら中身）。標準（見せ方なし）は今までどおり境目の面
#[test]
fn region_fog_distance() {
    let m = run("x^2 + y^2 + z^2 ≤ 4", 3, &[]).unwrap();
    assert_eq!(m.volume_n(), 0);
    assert!(!m.positions().is_empty());
    let mut m = run("x^2 + y^2 + z^2 ≤ 4", 3, &style(6.0, 5.0, 3, &[])).unwrap();
    assert!(m.kind().contains("霧"), "{}", m.kind());
    assert!(m.value_range().is_empty());
    let n = m.volume_n() as usize;
    let v = m.take_volume();
    let at = |i: usize| -R + 2.0 * R * i as f64 / (n - 1) as f64;
    // 球の境目の近くでは、距離の見積もりが r − 2 に近い（G / |∇G| = (r² − 4) / 2r）
    for (x, y, z) in [(20, 20, 30), (30, 20, 20), (5, 20, 20), (20, 20, 20)] {
        let r = (at(x).powi(2) + at(y).powi(2) + at(z).powi(2)).sqrt();
        let want = (r * r - 4.0) / (2.0 * r).max(1e-9);
        let got = v[(z * n + y) * n + x] as f64;
        if r > 1e-6 {
            assert!((got - want).abs() < 0.05 * want.abs().max(0.2), "{x} {y} {z}: {got} {want}");
        } else {
            assert!(got < 0.0);
        }
    }
    // 2 本: 中身は両方を満たす所だけ
    let mut m = run("z ≥ 0, x^2 + y^2 + z^2 ≤ 4", 3, &style(6.0, 5.0, 3, &[])).unwrap();
    let n = m.volume_n() as usize;
    let v = m.take_volume();
    let c = n / 2;
    assert!(v[((c - 5) * n + c) * n + c] > 0.0);
    assert!(v[((c + 5) * n + c) * n + c] < 0.0);
}

/// w = f(x, y, z) の値の色の範囲: 範囲を書いていない・無限（制限なし）なら、箱の全体の値から決める。色の帯に ∞ を出さない
#[test]
fn unbounded_ranges_take_the_values_of_the_box() {
    for mode in [2.0, 3.0] {
        let of = |ranges: &[(usize, f64, f64)]| run("w = x y z", 4, &style(mode, 3.0, 4, ranges)).unwrap().value_range();
        let free = of(&[]);
        assert!(free[0] < -3.0 && free[0] >= -27.0 && free[1] > 3.0 && free[1] <= 27.0, "{mode}: {free:?}");
        assert_eq!(of(&[(3, f64::NEG_INFINITY, f64::INFINITY)]), free, "{mode}");
        assert_eq!(of(&[(3, 0.0, f64::INFINITY)]), free, "{mode}");
        assert_eq!(of(&[(3, -5.0, 5.0)]), vec![-5.0, 5.0], "{mode}");
    }
    // 5 次元の w₂ = f は、w₂ の名前で
    let m = run("w_2 = x + w", 5, &style(3.0, 3.0, 5, &[])).unwrap();
    assert!(m.kind().starts_with("w₂ の値の伝達関数"), "{}", m.kind());
}
