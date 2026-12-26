//! 回転が表示中の座標どうしだけの陰関数を、回す前の形で作って回す道（`mesh::LocalMesh`）のテスト。
//! （plot の flags のビット 3）。回転だけ変えたとき、F を計算し直さずに（`Shape::project`）、その回転で式から作ったものと同じ面・切り口になるか

use graph_core::{equation, eval, plot, MeshResult};
use num_complex::Complex64 as C;

const DOMAIN: [f64; 6] = [-10.0, 10.0, -10.0, 10.0, -6.0, 6.0];

fn angles(xy: f64, xz: f64) -> Vec<f64> {
    let mut a = vec![0.0; 10];
    a[0] = xy;
    a[1] = xz;
    a
}

/// `local` なら、回す前の形で作る（flags のビット 3）。そうでなければ今までの道（回した式で表示範囲に作る）
fn mesh(src: &str, rot: &[f64], ires: u32, local: bool) -> MeshResult {
    plot(
        src, &DOMAIN, 150, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, rot, &[0.0; 5],
        0.0, 0, false, false, 1, false, if local { 8 } else { 0 },
    )
    .unwrap_or_else(|_| panic!("{src} が計算できない"))
}

/// その回転で、表示中の座標の F（回した式）
fn rotated_prog(src: &str, rot: &[f64]) -> eval::Program {
    let mut sp = equation::Space::basic(3, [0, 1, 2], vec![0.0; 3]);
    sp.rotation = rot.to_vec();
    match equation::compile_with(src, &eval::Params::new(), &sp).unwrap() {
        equation::Plot::Implicit { prog, .. } => prog,
        _ => panic!("{src} が陰関数にならない"),
    }
}

fn values(prog: &eval::Program, pos: &[f32]) -> Vec<f64> {
    let cols: Vec<Vec<f64>> = (0..3).map(|a| pos.chunks_exact(3).map(|p| p[a] as f64).collect()).collect();
    let mut out = vec![C::new(0.0, 0.0); cols[0].len()];
    prog.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out.iter().map(|v| v.re).collect()
}

fn inside(p: &[f32]) -> bool {
    (0..3).all(|a| p[a] as f64 >= DOMAIN[2 * a] && p[a] as f64 <= DOMAIN[2 * a + 1])
}

#[test]
fn reprojected_surface_matches_the_rotation() {
    // 中心からずれた球（回すと動く）。表示範囲の外にはみ出す大きさにする
    let src = "(x - 6)^2 + y^2 + (z - 2)^2 = 25";
    let mut r = mesh(src, &angles(0.4, 0.2), 60, true);
    assert!(r.kind().starts_with("陰関数"), "{}", r.kind());
    let shape = r.take_shape().expect("回す前の形を持っていない");
    assert!(shape.view_dependent());
    for (xy, xz) in [(0.4, 0.2), (1.3, -0.5), (2.9, 0.8), (0.0, 0.0)] {
        let rot = angles(xy, xz);
        let mut m = shape
            .project(&DOMAIN, 3, &[0, 1, 2], &rot, &[0.0; 5], 0.0)
            .unwrap_or_else(|_| panic!("{xy}, {xz} で射影できない"));
        let pos = m.positions();
        let prog = rotated_prog(src, &rot);
        let f = values(&prog, &pos);
        let mut shown = 0;
        for (p, v) in pos.chunks_exact(3).zip(&f) {
            if inside(p) {
                shown += 1;
                // F = |p − c|² − 25 で、格子の 1 マス（約 0.5）ずれると |F| は 5 くらい
                assert!(v.abs() < 3.0, "{xy}, {xz}: 頂点 {p:?} が面から離れている（F = {v}）");
            }
        }
        assert!(shown > 500, "{xy}, {xz}: 表示範囲の中の頂点が少ない（{shown}）");
        // 表示範囲を覆っている: 回した式から作ったものと、表示範囲の中の三角形の数がだいたい同じ
        let direct = {
            let d = mesh(src, &rot, 60, false);
            let (p, ix) = (d.positions(), d.indices());
            ix.chunks_exact(3).filter(|t| t.iter().all(|&k| inside(&p[k as usize * 3..k as usize * 3 + 3]))).count()
        };
        let ix = m.indices();
        let ours = ix.chunks_exact(3).filter(|t| t.iter().all(|&k| inside(&pos[k as usize * 3..k as usize * 3 + 3]))).count();
        if xy != 0.0 {
            // 回す前の形は、マスの数を表示範囲と同じにして、表示範囲より広い立方体に作る（マスが 1.5〜2.5 倍大きい）ので、三角形は少ない。
            // 式から作る面は、表示範囲に見えている部分が小さいと、その周りだけの格子で作り直す（lib.rs の fit_to_shape）ので、さらに多い
            let ratio = ours as f64 / direct as f64;
            assert!((0.05..1.5).contains(&ratio), "{xy}, {xz}: 三角形の数が {ours}（式から作ると {direct}）");
        }
        // 切り口のふたも、その回転のもの（ふたの点は球の中）
        let caps = m.take_field().expect("ふたの元が無い");
        let cap = caps.cap(2, 1.0, true, 80).unwrap();
        let cp = cap.positions();
        assert!(!cp.is_empty(), "{xy}, {xz}: ふたが無い");
        let cf = values(&prog, &cp);
        assert!(cf.iter().all(|&v| v < 1.0), "{xy}, {xz}: ふたが球の外にある");
    }
}

#[test]
fn plain_requests_keep_the_old_path() {
    // 印（flags のビット 3）の無い依頼は、回す前の形を作らない（今までどおり、回した式で作る）
    let mut plain = mesh("x^2 + y^2 + z^2 = 25", &angles(0.4, 0.2), 30, false);
    assert!(plain.take_shape().is_none());
    // 表示する面だけを作り、回す前の形を作れることを知らせる（Worker は面を先に返してから、印を付けてもう一度呼ぶ）
    assert!(plain.local_available());
    assert!(!plain.indices().is_empty());
    // 印の付いた依頼は、回す前の形だけを作る（表示する面は作らない）
    let mut only = mesh("x^2 + y^2 + z^2 = 25", &angles(0.4, 0.2), 30, true);
    assert!(only.indices().is_empty());
    assert!(only.take_shape().is_some_and(|s| s.rigid()));
    // 陽関数（回すと形の点を使い回す、別の道）は、回す前の陰関数の形を作らない
    assert!(!mesh("z = x y / 10", &angles(0.4, 0.2), 30, false).local_available());
    // 回転が無くても、回す前の形を作れる（式を入れて初めて回すときから、回すだけで描く）
    assert!(mesh("x^2 + y^2 + z^2 = 25", &angles(0.0, 0.0), 30, false).local_available());
    assert!(mesh("x^2 + y^2 + z^2 = 25", &angles(0.0, 0.0), 30, true).take_shape().is_some_and(|s| s.rigid()));
}

#[test]
fn rotation_with_hidden_coords_recomputes() {
    // 4 次元で、式が使う w が絡む回転（xw）は、回す前の形を回しても描けない（作り直しの合図を返す）
    let src = "x^2 + y^2 + z^2 + w^2 = 9";
    let mut rot = vec![0.0; 10];
    rot[0] = 0.5;
    let mut r = plot(
        src, &DOMAIN, 150, 40, "", &[], "", &[], "", 4, &[0, 1, 2], &[0.0; 4], &[f64::NAN; 8], "", &[], 16, &rot, &[0.0; 5],
        0.0, 0, false, false, 1, false, 8,
    )
    .unwrap_or_else(|_| panic!("計算できない"));
    let shape = r.take_shape().expect("回す前の形を持っていない");
    // 表示中の座標どうし（xy）だけなら回せる
    rot[0] = 1.1;
    assert!(shape.project(&DOMAIN, 4, &[0, 1, 2], &rot, &[0.0; 5], 0.0).is_ok());
    // エラー（JsError）は wasm でしか作れないので、ここでは作ろうとして止まることで確かめる
    rot[2] = 0.3; // xw
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        shape.project(&DOMAIN, 4, &[0, 1, 2], &rot, &[0.0; 5], 0.0).is_ok()
    }));
    assert!(!matches!(res, Ok(true)), "w が絡む回転なのに、回す前の形を回して描いた");
}

/// 時間の比べ（`cargo test --release --test rotated_implicit -- --ignored --nocapture`）:
/// 今までの道（回転のたびに、回した式で作り直す）と、回す前の形を 1 回作って回す道。
/// 再生中と同じ軽い計算（flags = 1）の細かさ 40・24 と、止まったときの 80
#[test]
#[ignore]
fn timing_report() {
    use std::time::Instant;
    let cases = [
        "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0",
        "x^2 + y^2 + z^2 = 25",
        "(sqrt(x^2 + y^2) - 5)^2 + z^2 = 4",
        "mod(x, 2) + mod(y, 2) + mod(z, 2) = 2",
        "tan(x) = z y",
    ];
    println!("| 式 | 細かさ | 回す前の形を作る ms | 回すだけ ms/コマ | 今まで（作り直し）ms/コマ |");
    println!("|---|---|---|---|---|");
    for src in cases {
        for (ires, flags) in [(80u32, 0u32), (40, 1), (24, 1)] {
            let call = |rot: &[f64], flags: u32| {
                plot(
                    src, &DOMAIN, 150, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, rot,
                    &[0.0; 5], 0.0, 0, false, false, 1, false, flags | 8,
                )
                .unwrap_or_else(|_| panic!("{src}"))
            };
            let t = Instant::now();
            let mut r = call(&angles(0.25, 0.17), flags);
            let build = t.elapsed().as_secs_f64() * 1e3;
            let Some(shape) = r.take_shape() else {
                println!("| `{src}` | {ires} | （段差のある式なので今までの道）| | {build:.0} |");
                continue;
            };
            let frames = 12;
            let t = Instant::now();
            for k in 0..frames {
                let mut m = shape.project(&DOMAIN, 3, &[0, 1, 2], &angles(0.25 + 0.05 * k as f64, 0.17), &[0.0; 5], 0.0).unwrap();
                std::hint::black_box(m.take_positions());
            }
            let reuse = t.elapsed().as_secs_f64() * 1e3 / frames as f64;
            // 今までの道: 回した式を作り、表示範囲の格子で作り直す（xy の回転を毎コマ変える）
            let t = Instant::now();
            for k in 0..3 {
                let rot = angles(0.25 + 0.05 * k as f64, 0.17);
                let mut sp = equation::Space::basic(3, [0, 1, 2], vec![0.0; 3]);
                sp.rotation = rot.clone();
                let prog = rotated_prog(src, &rot);
                let dom = graph_core::mesh::Domain { lo: [-10.0, -10.0, -6.0], hi: [10.0, 10.0, 6.0] };
                let refine = if flags == 1 { graph_core::mesh::Refine::Light } else { graph_core::mesh::Refine::Normal };
                let m = graph_core::mesh::implicit_solid_opt(&prog, dom, ires as usize, &[], 0, refine);
                std::hint::black_box(m.indices.len());
            }
            let old = t.elapsed().as_secs_f64() * 1e3 / 3.0;
            println!("| `{src}` | {ires}{} | {build:.0} | {reuse:.1} | {old:.0} |", if flags == 1 { "（再生中）" } else { "" });
        }
    }
}

/// 法線のずれ（`cargo test --release --test rotated_implicit normal_report -- --ignored --nocapture`）:
/// 頂点の法線と、本当の面の向き（式の勾配を細かい刻みで求めたもの）の角度（度）。止まったとき（80）と再生中（24）
#[test]
#[ignore]
fn normal_report() {
    let cases = [
        "x^2 + y^2 + z^2 = 25",
        "(sqrt(x^2 + y^2) - 6)^2 + z^2 = 4",
        "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0",
        "cos(x) + cos(y) + cos(z) = 0",
        "((x/4)^2 + 9/4 (y/4)^2 + (z/4)^2 - 1)^3 - (x/4)^2 (z/4)^3 - 9/80 (y/4)^2 (z/4)^3 = 0",
        "(x/4)^2 (y/4)^2 + (y/4)^2 (z/4)^2 + (z/4)^2 (x/4)^2 - (x/4) (y/4) (z/4) = 0",
        "x^2 + y^2 = z^2",
        "abs(x) + abs(y) + abs(z) = 6",
        "x^8 + y^8 + z^8 = 5^8",
    ];
    println!("| 式 | 細かさ | 平均 ° | 95% ° | 最大 ° |");
    println!("|---|---|---|---|---|");
    for src in cases {
        let prog = rotated_prog_none(src);
        for (ires, flags) in [(80u32, 0u32), (24, 1)] {
            let r = plot(
                src, &DOMAIN, 150, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
                &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, flags,
            )
            .unwrap_or_else(|_| panic!("{src}"));
            let (pos, nrm) = (r.positions(), r.normals());
            let mut errs: Vec<f64> = Vec::new();
            let h = 1e-5;
            for (p, n) in pos.chunks_exact(3).zip(nrm.chunks_exact(3)) {
                if !inside(p) {
                    continue;
                }
                let at = |d: [f64; 3]| {
                    let mut o = [C::new(0.0, 0.0)];
                    prog.eval_batch(&[&[p[0] as f64 + d[0]], &[p[1] as f64 + d[1]], &[p[2] as f64 + d[2]]], &mut o);
                    o[0].re
                };
                let g = [0, 1, 2].map(|a| {
                    let mut e = [0.0; 3];
                    e[a] = h;
                    (at(e) - at(e.map(|v| -v))) / (2.0 * h)
                });
                let len = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
                if !(len.is_finite() && len > 1e-9) {
                    continue;
                }
                let d = ((g[0] * n[0] as f64 + g[1] * n[1] as f64 + g[2] * n[2] as f64) / len).abs().min(1.0);
                errs.push(d.acos().to_degrees());
            }
            errs.sort_by(|a, b| a.total_cmp(b));
            let mean = errs.iter().sum::<f64>() / errs.len().max(1) as f64;
            let p95 = errs.get(errs.len() * 95 / 100).copied().unwrap_or(0.0);
            let max = errs.last().copied().unwrap_or(0.0);
            println!("| `{src}` | {ires} | {mean:.2} | {p95:.2} | {max:.1} |");
        }
    }
}

/// 回さない、表示中の座標の F
fn rotated_prog_none(src: &str) -> eval::Program {
    rotated_prog(src, &[0.0; 10])
}

#[test]
fn transform_matches_projection() {
    // 回す前のメッシュに 1 次式を掛けたもの（描画側で 3D オブジェクトを回す）が、射影し直したメッシュと同じ
    let src = "(x - 6)^2 + y^2 + (z - 2)^2 = 25";
    let mut r = mesh(src, &angles(0.4, 0.2), 40, true);
    let shape = r.take_shape().unwrap();
    assert!(shape.rigid());
    let local = shape.local_mesh().unwrap().positions();
    for (xy, xz) in [(0.4, 0.2), (1.7, -0.6)] {
        let rot = angles(xy, xz);
        let t = shape.transform(&DOMAIN, 3, &[0, 1, 2], &rot, &[0.0; 5]).unwrap().transform();
        assert_eq!(t.len(), 12);
        let projected = shape.project(&DOMAIN, 3, &[0, 1, 2], &rot, &[0.0; 5], 0.0).unwrap().positions();
        assert_eq!(local.len(), projected.len());
        for (p, q) in local.chunks_exact(3).zip(projected.chunks_exact(3)) {
            for a in 0..3 {
                let v = t[4 * a] * p[0] as f64 + t[4 * a + 1] * p[1] as f64 + t[4 * a + 2] * p[2] as f64 + t[4 * a + 3];
                assert!((v - q[a] as f64).abs() < 1e-3, "{xy}, {xz}: {v} と {}", q[a]);
            }
        }
    }
}

#[test]
fn stepped_surfaces_keep_their_branches_when_rotated() {
    // 段差のある式も回す前の形で作る。枝は、回す範囲（立方体）の角まで調べると部品の数の上限を超えて、表示範囲の中の枝まで
    // 落ちていた（この式で 2 割）。内接する球の中だけで調べるので、表示範囲の中は全部描く
    let src = "mod(x, 2) + mod(y, 2) + mod(z, 2) = 2";
    let rot = angles(0.25, 0.17);
    let mut r = mesh(src, &rot, 80, true);
    let shape = r.take_shape().expect("回す前の形を持っていない");
    let m = shape.project(&DOMAIN, 3, &[0, 1, 2], &rot, &[0.0; 5], 0.0).unwrap_or_else(|_| panic!("射影できない"));
    // 表示範囲を覆っている: 回した式から表示範囲に作った面の頂点の近く（0.6 以内の箱とその隣）に、回す前の形の頂点がある
    let key = |p: &[f32]| [0, 1, 2].map(|a| (p[a] as f64 / 0.6).floor() as i64);
    let ours: std::collections::HashSet<[i64; 3]> = m.positions().chunks_exact(3).map(key).collect();
    let d = mesh(src, &rot, 80, false);
    let dp = d.positions();
    let pts: Vec<&[f32]> = dp.chunks_exact(3).filter(|p| inside(p)).collect();
    let near = |k: [i64; 3]| (0..27).any(|d| ours.contains(&[k[0] + d % 3 - 1, k[1] + d / 3 % 3 - 1, k[2] + d / 9 - 1]));
    let missing = pts.iter().filter(|p| !near(key(p))).count();
    assert!(pts.len() > 1000, "式から作った面が小さい（{}）", pts.len());
    assert!((missing as f64) < 0.01 * pts.len() as f64, "回す前の形で欠けている頂点が {missing} / {}", pts.len());
}

#[test]
fn rotation_of_two_hidden_coords_recomputes() {
    // 5 次元で、式が使う表示していない座標どうし（w と w2）の回転は、断面の値が回って形が変わるので、回す前の形を回しても描けない
    let src = "x^2 + y^2 + z^2 + w^2 + w2^2 = 9";
    let mut rot = vec![0.0; 10];
    rot[0] = 0.5;
    let mut r = plot(
        src, &DOMAIN, 150, 40, "", &[], "", &[], "", 5, &[0, 1, 2], &[0.0, 0.0, 0.0, 2.0, 0.0], &[f64::NAN; 10], "", &[], 16, &rot,
        &[0.0; 5], 0.0, 0, false, false, 1, false, 8,
    )
    .unwrap_or_else(|_| panic!("計算できない"));
    let shape = r.take_shape().expect("回す前の形を持っていない");
    rot[0] = 1.2; // 表示中の座標どうし（xy）だけなら回せる
    assert!(shape.transform(&DOMAIN, 5, &[0, 1, 2], &rot, &[0.0; 5]).is_ok());
    rot[9] = 0.7; // w と w2
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        shape.transform(&DOMAIN, 5, &[0, 1, 2], &rot, &[0.0; 5]).is_ok()
    }));
    assert!(!matches!(res, Ok(true)), "式が使う w・w2 の回転なのに、回す前の形を回して描いた");
}

#[test]
fn shape_made_without_rotation_can_be_rotated() {
    // 回転が 0 のときに作った回す前の形を、後から回しても、その回転で作った形と同じ（1 次式を掛けたものと射影し直したもの）
    let src = "(x - 6)^2 + y^2 + (z - 2)^2 = 25";
    let mut r = mesh(src, &angles(0.0, 0.0), 40, true);
    let shape = r.take_shape().expect("回す前の形を持っていない");
    let local = shape.local_mesh().unwrap().positions();
    let mut turned = mesh(src, &angles(0.7, -0.3), 40, true);
    let other = turned.take_shape().unwrap().local_mesh().unwrap().positions();
    // 回す前の形は回転によらない
    assert_eq!(local.len(), other.len());
    let rot = angles(0.7, -0.3);
    let t = shape.transform(&DOMAIN, 3, &[0, 1, 2], &rot, &[0.0; 5]).unwrap().transform();
    let p = rotated_prog(src, &rot);
    let moved: Vec<f32> = local
        .chunks_exact(3)
        .flat_map(|q| (0..3).map(|a| (t[4 * a] * q[0] as f64 + t[4 * a + 1] * q[1] as f64 + t[4 * a + 2] * q[2] as f64 + t[4 * a + 3]) as f32))
        .collect();
    let v = values(&p, &moved);
    assert!(v.iter().all(|x| x.abs() < 0.5), "回した後の頂点が、回した式の面の上にない");
}

/// 面とふたで囲まれた体積（発散定理。向きは法線）
fn enclosed(parts: &[&MeshResult]) -> f64 {
    let mut out = 0.0;
    for m in parts {
        let (p, n, ix) = (m.positions(), m.normals(), m.indices());
        let at = |a: &[f32], k: u32| [0, 1, 2].map(|c| a[3 * k as usize + c] as f64);
        for t in ix.chunks_exact(3) {
            let [a, b, c] = [at(&p, t[0]), at(&p, t[1]), at(&p, t[2])];
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let area = x.iter().map(|w| w * w).sum::<f64>().sqrt() / 2.0;
            let nn = at(&n, t[0]);
            out += area * (0..3).map(|k| (a[k] + b[k] + c[k]) / 3.0 * nn[k]).sum::<f64>() / 3.0;
        }
    }
    out
}

/// 段差の式の、体積のある解は、表示範囲の端で斜めに切れても閉じている（端にふたがある）。面だけでは閉じない
#[test]
fn solid_solutions_are_closed_at_the_box() {
    let src = "floor(x) + floor(y) + floor(z) = 1";
    let r = 1.7;
    for deg in [0.0f64, 30.0, 45.0, 90.0] {
        let rot = angles(deg.to_radians(), 0.0);
        let mut m = plot(
            src, &[-r, r, -r, r, -r, r], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &rot, &[0.0; 5],
            0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("計算できない"));
        assert!(m.kind().contains("体積のある解"), "{}", m.kind());
        // 答え: 式の成り立つ点の割合（細かい格子の中心で数える）
        let n = 170;
        let mid = |i: usize| -r + 2.0 * r * (i as f64 + 0.5) / n as f64;
        let (s, c) = deg.to_radians().sin_cos();
        let mut count = 0usize;
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (mid(i), mid(j));
                let k = 1.0 - (c * x + s * y).floor() - (-s * x + c * y).floor();
                count += (0..n).filter(|&l| mid(l).floor() == k).count();
            }
        }
        let want = count as f64 * (2.0 * r / n as f64).powi(3);
        let caps = m.take_field().expect("ふたの元が無い").caps(-1, 0.0, false, 0, 20).unwrap_or_else(|_| panic!("ふたが作れない"));
        let got = enclosed(&[&m, &caps]);
        assert!((got - want).abs() < 0.02 * want, "{deg}°: 囲む体積 {got}、答え {want}");
        // 表示範囲の外へ出ない
        assert!(caps.positions().iter().all(|v| (*v as f64).abs() <= r + 1e-6));
    }
}

/// 全部の成分を決めた高次元の点は、等式が 4 本以上でも、回した先の断面に描く（前は「等式が多すぎます」で消えた）。
/// 断面から外れれば、外れたと言う
#[test]
fn points_of_higher_dimensions_turn() {
    // 座標の組の番号: (0,1), (0,2), (0,3), (0,4), (1,2), (1,3), (1,4), (2,3), (2,4), (3,4)
    let turn = |pairs: &[(usize, f64)]| {
        let mut a = vec![0.0; 10];
        pairs.iter().for_each(|&(k, deg)| a[k] = deg.to_radians());
        a
    };
    let space = |axes: [usize; 3], rot: &[f64]| {
        let mut sp = equation::Space::basic(5, axes, vec![0.0; 5]);
        sp.rotation = rot.to_vec();
        sp
    };
    let point = |src: &str, axes: [usize; 3], rot: &[f64]| -> Vec<Vec<f64>> {
        let m = plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 40, "", &[], "", &[], "", 5, &axes.map(|a| a as u32), &[0.0; 5], &[f64::NAN; 10], "", &[], 16, rot, &[0.0; 5],
            0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が計算できない"));
        m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| p.iter().map(|&v| v as f64).collect()).collect()
    };
    let near = |found: &[Vec<f64>], want: [f64; 3]| !found.is_empty() && found.iter().all(|p| (0..3).all(|c| (p[c] - want[c]).abs() < 1e-5));
    let src = "(x, y, z, w, w_2) = (2, 1, 0, 0, 0)";
    let (xy, xw, ww) = (0, 2, 9);
    for (axes, rot, want) in [
        ([0, 1, 2], turn(&[(ww, 40.0)]), [2.0, 1.0, 0.0]),
        ([0, 1, 2], turn(&[(xy, 90.0)]), [-1.0, 2.0, 0.0]),
        // xw を 90°: x の 2 が w へ移る。縦に w を出せば見え、続けて w–w₂ を 90° 回せば w₂ へ移る
        ([0, 1, 3], turn(&[(xw, 90.0)]), [0.0, 1.0, 2.0]),
        ([0, 1, 4], turn(&[(xw, 90.0), (ww, 90.0)]), [0.0, 1.0, 2.0]),
    ] {
        let found = point(src, axes, &rot);
        assert!(near(&found, want), "{axes:?} {rot:?}: {found:?}、答え {want:?}");
    }
    // x, y, z の断面 w = 0 からは外れる。どこにも無いとは言わない
    let e = equation::compile_with(src, &eval::Params::new(), &space([0, 1, 2], &turn(&[(xw, 90.0)]))).err().expect("外れた点を描いた");
    assert!(e.contains("この断面には"), "{e}");
    let e = equation::compile_with("x = 1, x = 2, y = z", &eval::Params::new(), &space([0, 1, 2], &turn(&[(xw, 90.0)]))).err().expect("矛盾を描いた");
    assert!(e.contains("矛盾"), "{e}");
    // 一緒に書いた不等式も、回す前の座標の条件のまま
    let both = |c: &str| point(&format!("x = 2, y = 1, z = 0, w = 0, w_2 = 0, {c}"), [0, 1, 2], &turn(&[(xy, 90.0)]));
    assert!(near(&both("x > y"), [-1.0, 2.0, 0.0]), "{:?}", both("x > y"));
    assert!(both("x < y").is_empty(), "{:?}", both("x < y"));
}

/// 4 次元以上で、全部の座標を書いた曲線の行は、組だけの行と同じ曲線（前は「変数 't' はここでは使えません」）
#[test]
fn curves_of_all_coordinates_are_the_tuple() {
    let draw = |src: &str, dims: u32, rot: &[f64]| {
        let d = dims as usize;
        let m = plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 40, "t", &[0.0, 2.0], "", &[], "", dims, &[0, 1, 2], &vec![0.0; d], &vec![f64::NAN; 2 * d], "", &[], 16, rot,
            &[0.0; 5], 4.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が計算できない"));
        (m.kind(), m.positions())
    };
    let mut rot = vec![0.0; 10];
    rot[2] = 0.7;
    for (row, tuple, dims) in [
        ("(x, y, z, w) = (cos(t), 2 t, 1, sin(t))", "(cos(t), 2 t, 1, sin(t))", 4),
        ("(x, y, z, w, w_2) = (t, 1, t^2, 0, t)", "(t, 1, t^2, 0, t)", 5),
    ] {
        for r in [&vec![0.0; 10], &rot] {
            let (a, b) = (draw(row, dims, r), draw(tuple, dims, r));
            assert!(a.0.contains("媒介変数表示の曲線"), "{row}: {}", a.0);
            assert!(a.1.len() > 300 && a.1 == b.1, "{row}: 組だけの行と違う（{} と {}）", a.1.len(), b.1.len());
        }
    }
    // 座標が足りない行・座標が右辺にもある行は、曲線にしない
    let space = equation::Space::basic(5, [0, 1, 2], vec![0.0; 5]);
    for src in ["(x, y, z, w) = (1, t, 0, t)", "(x, y, z, w, w_2) = (1, t, 0, t, x)"] {
        assert!(equation::compile_with(src, &eval::Params::new(), &space).is_err(), "{src}");
    }
}
