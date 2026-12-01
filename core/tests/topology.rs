//! 曲面の位相（文書 1 `docs/plan-riemann-topology.md` の U0）: χ・縁の輪・向き付け・種数
use graph_core::{definitions, plot, topology::{Component, Topology}};
use std::f64::consts::{PI, TAU};

const FLAG_TOPOLOGY: u32 = 8192;

struct View {
    half: f64,
    resolution: u32,
    implicit_resolution: u32,
    dims: u32,
    ranges: &'static [(&'static str, f64, f64)],
}

const VIEW: View = View { half: 3.0, resolution: 40, implicit_resolution: 40, dims: 3, ranges: &[] };

fn run(src: &str, view: &View, flags: u32) -> Option<graph_core::MeshResult> {
    definitions("");
    let n = view.dims as usize;
    let h = view.half;
    let names: Vec<&str> = view.ranges.iter().map(|r| r.0).collect();
    let ranges: Vec<f64> = view.ranges.iter().flat_map(|r| [r.1, r.2]).collect();
    std::panic::catch_unwind(|| {
        plot(
            src,
            &[-h, h, -h, h, -h, h],
            view.resolution,
            view.implicit_resolution,
            &names.join(","),
            &ranges,
            "",
            &[],
            "",
            view.dims,
            &[0, 1, 2],
            &vec![0.0; n],
            &vec![f64::NAN; 2 * n],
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
            flags,
        )
        .ok()
    })
    .ok()
    .flatten()
}

/// 成分ごとの数（[V, E, F, χ, 縁, 向き付け, 非多様体の辺, 箱で切れた]）
fn components(src: &str, view: &View) -> Vec<Component> {
    let m = run(src, view, FLAG_TOPOLOGY).unwrap_or_else(|| panic!("{src} が描けない"));
    assert!(m.topology_available(), "{src}: 位相を測れない図形になった");
    m.topology()
        .chunks_exact(8)
        .map(|c| Component {
            v: c[0] as usize,
            e: c[1] as usize,
            f: c[2] as usize,
            chi: c[3] as i64,
            boundaries: c[4] as usize,
            orientable: c[5] == 1.0,
            nonmanifold_edges: c[6] as usize,
            cut_by_box: c[7] == 1.0,
        })
        .collect()
}

/// 1 つの成分の (χ, 縁, 向き付け可能, 種数かクロスキャップの数)
fn one(src: &str, view: &View) -> (i64, usize, bool, Option<i64>, bool) {
    let cs = components(src, view);
    assert_eq!(cs.len(), 1, "{src}: 成分が {} 個 {cs:?}", cs.len());
    let c = &cs[0];
    assert_eq!(c.nonmanifold_edges, 0, "{src}: {c:?}");
    assert_eq!(c.chi, c.v as i64 - c.e as i64 + c.f as i64);
    (c.chi, c.boundaries, c.orientable, c.genus(), c.cut_by_box)
}

#[test]
fn parametric_sphere_closes_at_the_poles() {
    let view = View { ranges: &[("u", 0.0, TAU), ("v", 0.0, PI)], ..VIEW };
    assert_eq!(one("(2 sin(v) cos(u), 2 sin(v) sin(u), 2 cos(v))", &view), (2, 0, true, Some(0), false));
}

#[test]
fn implicit_sphere() {
    assert_eq!(one("x^2 + y^2 + z^2 = 4", &VIEW), (2, 0, true, Some(0), false));
}

#[test]
fn parametric_torus() {
    let src = "((2 + cos(v)) cos(u), (2 + cos(v)) sin(u), sin(v))";
    assert_eq!(one(src, &VIEW), (0, 0, true, Some(1), false));
}

#[test]
fn implicit_double_torus() {
    // レムニスケート (x² + y²)² = 2(x² − y²) の周りの管（穴 2 つ）
    let view = View { half: 2.0, implicit_resolution: 96, ..VIEW };
    assert_eq!(one("((x^2+y^2)^2 - 2(x^2 - y^2))^2 + 4z^2 = 0.4", &view), (-2, 0, true, Some(2), false));
}

#[test]
fn open_cylinder() {
    let view = View { ranges: &[("u", 0.0, TAU), ("v", -1.0, 1.0)], ..VIEW };
    assert_eq!(one("(2 cos(u), 2 sin(u), v)", &view), (0, 2, true, Some(0), false));
}

#[test]
fn moebius_strip() {
    let view = View { ranges: &[("u", 0.0, TAU), ("v", -1.0, 1.0)], ..VIEW };
    let (chi, b, orientable, _, _) = one("((2 + v cos(u/2)) cos(u), (2 + v cos(u/2)) sin(u), v sin(u/2))", &view);
    assert_eq!((chi, b, orientable), (0, 1, false));
}

#[test]
fn klein_bottle_in_four_dimensions() {
    let view = View { dims: 4, ..VIEW };
    let src = "((2 + cos(v)) cos(u), (2 + cos(v)) sin(u), sin(v) cos(u/2), sin(v) sin(u/2))";
    assert_eq!(one(src, &view), (0, 0, false, Some(2), false));
}

#[test]
fn figure_eight_klein_bottle_in_three_dimensions() {
    // 自分と交わる（v = 0 と v = π の輪が重なる）が、つながり方には関係ない。格子の点数が奇数・偶数のどちらでも
    let src = "((2 + cos(u/2) sin(v) - sin(u/2) sin(2v)) cos(u), (2 + cos(u/2) sin(v) - sin(u/2) sin(2v)) sin(u), sin(u/2) sin(v) + cos(u/2) sin(2v))";
    for resolution in [40, 41] {
        let view = View { resolution, ..VIEW };
        assert_eq!(one(src, &view), (0, 0, false, Some(2), false), "格子 {resolution}");
    }
}

#[test]
fn sphere_cut_by_the_box() {
    // 中心が箱の面の上: 半分が残り、円板（χ = 1）になる。縁は箱で切れた所
    assert_eq!(one("(x - 3)^2 + y^2 + z^2 = 4", &VIEW), (1, 1, true, Some(0), true));
}

#[test]
fn two_spheres_are_two_components() {
    let cs = components("[(x-1.5)^2 + y^2 + z^2, (x+1.5)^2 + y^2 + z^2] = 1", &VIEW);
    assert_eq!(cs.iter().map(|c| c.chi).collect::<Vec<_>>(), vec![2, 2], "{cs:?}");
}

#[test]
fn without_the_flag_nothing_is_measured() {
    let m = run("x^2 + y^2 + z^2 = 4", &VIEW, 0).unwrap();
    assert!(m.topology_available() && m.topology().is_empty());
    // 陽関数・曲線は測らない
    let m = run("z = x^2 + y^2", &VIEW, FLAG_TOPOLOGY).unwrap();
    assert!(!m.topology_available() && m.topology().is_empty());
    let m = run("(cos(t), sin(t), 0)", &VIEW, FLAG_TOPOLOGY).unwrap();
    assert!(!m.topology_available());
}

#[test]
fn measure_from_triangles_directly() {
    // 四面体（球と同じ）: V = 4, E = 6, F = 4
    let pts = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let tris = [0, 2, 1, 0, 1, 3, 1, 2, 3, 0, 3, 2];
    let t: Topology = graph_core::topology::measure(&pts, 3, &tris, &[], 1e-9, &|_| false);
    assert_eq!(t.components.len(), 1);
    let c = &t.components[0];
    assert_eq!((c.v, c.e, c.f, c.chi, c.boundaries, c.orientable), (4, 6, 4, 2, 0, true));
    // 1 枚の三角形を裏返しても、向き付けは「可能」（向きをそろえ直せる）
    let flipped = [0, 2, 1, 0, 1, 3, 1, 3, 2, 0, 3, 2];
    let t = graph_core::topology::measure(&pts, 3, &flipped, &[], 1e-9, &|_| false);
    assert!(t.components[0].orientable);
}

#[test]
fn measuring_is_fast() {
    // 頂点 10 万個ほど（316 × 316）のトーラスで、測る分の時間が 20 ms 以内（リリースのビルド。3 回のうち最小の差）
    let view = View { resolution: 316, ..VIEW };
    let src = "((2 + cos(v)) cos(u), (2 + cos(v)) sin(u), sin(v))";
    let time = |flags: u32| {
        let start = std::time::Instant::now();
        let m = run(src, &view, flags).unwrap();
        let ms = start.elapsed().as_secs_f64() * 1e3;
        (ms, m.topology())
    };
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let (a, _) = time(0);
        let (b, t) = time(FLAG_TOPOLOGY);
        assert_eq!(t[3], 0.0);
        assert!(t[0] > 90_000.0, "頂点 {}", t[0]);
        best = best.min(b - a);
    }
    assert!(best < 20.0, "位相を測るのに {best:.1} ms");
}
