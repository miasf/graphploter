//! 不等式で切った陰関数の面（半球・切ったトーラス）を、回す前の形で作って回したものと、その向きで作り直したものの比べ。
//! 動かしている間は形を作り直さず、描く側が 1 次式を掛けるだけになる（`lib.rs` の FLAG_LOCAL）

use graph_core::{plot, MeshResult};

const BOX: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const LOCAL: u32 = 8;

fn draw(src: &str, angles: [f64; 10], flags: u32) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    plot(
        src, &BOX, 80, 60, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &angles, &[0.0; 5], 0.0, 0,
        false, false, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// xy・xz 平面の角だけを入れた回転（座標の組の順）
fn turned(xy: f64, xz: f64) -> [f64; 10] {
    let mut a = [0.0; 10];
    (a[0], a[1]) = (xy, xz);
    a
}

type P = [f64; 3];

fn points(m: &MeshResult) -> Vec<P> {
    m.positions().chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}

fn area(m: &MeshResult, at: impl Fn(P) -> P) -> f64 {
    let p: Vec<P> = points(m).into_iter().map(at).collect();
    m.indices()
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| p[t[k] as usize]);
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * n.iter().map(|x| x * x).sum::<f64>().sqrt()
        })
        .sum()
}

/// 回す前の形を 1 次式で動かしたものが、その向きで作り直したものと同じ集合・同じ広さか
#[test]
fn turned_shape_matches_a_fresh_one() {
    let angles = turned(0.4, 0.7);
    for src in ["x^2+y^2+z^2=4, x>0", "(sqrt(x^2+y^2)-1.5)^2+z^2=0.25, x+y<=1, z>=-0.2", "x^2+y^2+z^2=4, (x-0.3)^2+y^2>0.01"] {
        let fresh = draw(src, angles, 0);
        assert!(fresh.local_available(), "{src}: 使い回せない");
        let mut made = draw(src, angles, LOCAL);
        let shape = made.take_shape().unwrap_or_else(|| panic!("{src}: 回す前の形が無い"));
        assert!(shape.rigid());
        let local = shape.local_mesh().expect("メッシュ");
        // 別の向きで覚えた形も、向きによらない
        let r = shape.transform(&BOX, 3, &[0, 1, 2], &angles, &[0.0; 5]).ok().expect("1 次式");
        let t = r.transform();
        let turn = |p: P| [0, 1, 2].map(|k| t[4 * k] * p[0] + t[4 * k + 1] * p[1] + t[4 * k + 2] * p[2] + t[4 * k + 3]);
        let (a, b) = (area(&local, turn), area(&fresh, |p| p));
        assert!((a - b).abs() < 0.01 * b, "{src}: 広さ {a} と {b}");
        // 1 点ずつ、相手の点の近くにあるか（格子の幅より近い）
        let (near, there): (Vec<P>, Vec<P>) = (points(&fresh), points(&local).into_iter().map(turn).collect());
        for (from, to) in [(&near, &there), (&there, &near)] {
            for p in from.iter().step_by(37) {
                let d = to.iter().map(|q| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>()).fold(f64::INFINITY, f64::min).sqrt();
                assert!(d < 0.15, "{src}: {p:?} の近くに無い（{d}）");
            }
        }
    }
}

/// 面にならない組・条件が隠れた座標を使う組は、今までどおり向きごとに作る
#[test]
fn others_are_still_made_for_each_direction() {
    for src in ["x^2+y^2+z^2=4, x+y+z=1", "x^2+y^2+z^2=4, z>=2"] {
        assert!(!draw(src, turned(0.4, 0.0), 0).local_available(), "{src}");
    }
}
