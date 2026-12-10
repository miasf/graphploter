//! リーマン面のメッシュ（文書 1 `docs/plan-riemann-topology.md` の R2 の完了の条件）。
//!
//! 式から値の集合を作り（R1 の [`enumerate`]）、[`riemann_mesh`] で分岐点を探して入れ、三角形をつなぐ。
//! 測るもの: $\chi$ と縁（U0 の `topology::measure`。頂点は 4 次元 $(\operatorname{Re} z, \operatorname{Im} z, \operatorname{Re} w, \operatorname{Im} w)$）、
//! 見つけた分岐点の位置、分岐点の周りが 1 つの輪か（分岐指数）、つまんだ頂点が無いか、分岐点に接しない三角形の飛び（R0 と同じ基準）。
//!
//! 表を出すには: `cargo test --profile fasttest --test riemann -- --nocapture --test-threads=1`
//! （時間の上限も見るなら `cargo test --release --features timing --test riemann`）

use graph_core::branch::monodromy::{analyze, Analysis, Place, Why};
use graph_core::branch::{enumerate, riemann_mesh, NodeKind, RiemannMesh, DEFAULT_LOG_SHEETS};
use graph_core::eval::Params;
use graph_core::parser::{parse, Expr};
use graph_core::topology::{measure, Component};
use num_complex::Complex64 as C;
use std::f64::consts::PI;
use std::time::Instant;

/// 表示範囲 $[-3, 3]^2$（計画 R2 の完了の条件）
const DOM: [(f64, f64); 2] = [(-3.0, 3.0), (-3.0, 3.0)];
/// 「遠く」の三角形: どの頂点も分岐点から RHO 以上離れている（R0 と同じ）
const RHO: f64 = 0.25;
/// 遠くの飛びの比を見る格子（2 倍ずつ）。R0 の範囲 [−2, 2]² の 64・128・256 と同じくらいの間隔にする
/// （[−3, 3]² の 64 では、「遠く」の縁（分岐点から RHO）の近くで格子が粗く、比が 1.87 ほどになる）
const SIDES: [usize; 3] = [128, 256, 512];
/// そのほかの格子: 64 は 1 がマスの内側、75 は原点が対角線の真ん中（辺を分ける）、96 は 1 が格子の頂点で ω が縦の線の上、150 はふだんの細かさ
const OTHER_SIDES: [usize; 4] = [64, 75, 96, 150];

struct Case {
    name: &'static str,
    src: &'static str,
    sheets: usize,
    chi: i64,
    boundaries: usize,
    /// 範囲の中の分岐点
    points: Vec<C>,
    /// 分岐点の頂点（節点, 値）ごとの分岐指数（小さい順。分岐点で重ならない値は 1）
    ram: Vec<usize>,
    /// 枝の導関数（z と、その枝の値 w から。どの枝も同じ式）
    deriv: fn(C, C) -> C,
}

fn omega() -> C {
    C::new(-0.5, 3f64.sqrt() / 2.0)
}

fn cases() -> Vec<Case> {
    let om = omega();
    vec![
        Case {
            name: "√z",
            src: "sqrt(z)",
            sheets: 2,
            chi: 1,
            boundaries: 1,
            points: vec![C::new(0.0, 0.0)],
            ram: vec![2],
            deriv: |_, w| 0.5 / w,
        },
        Case {
            name: "√(z(z−1))",
            src: "sqrt(z*(z - 1))",
            sheets: 2,
            chi: 0,
            boundaries: 2,
            points: vec![C::new(0.0, 0.0), C::new(1.0, 0.0)],
            ram: vec![2, 2],
            deriv: |z, w| (2.0 * z - 1.0) / (2.0 * w),
        },
        Case {
            name: "√(z³−1)",
            src: "sqrt(z^3 - 1)",
            sheets: 2,
            chi: -1,
            boundaries: 1,
            points: vec![C::new(1.0, 0.0), om, om * om],
            ram: vec![2, 2, 2],
            deriv: |z, w| 3.0 * z * z / (2.0 * w),
        },
        Case {
            name: "√((z²−1)(z²−4))",
            src: "sqrt((z^2 - 1)*(z^2 - 4))",
            sheets: 2,
            chi: -2,
            boundaries: 2,
            points: [-2.0, -1.0, 1.0, 2.0].map(|x| C::new(x, 0.0)).to_vec(),
            ram: vec![2, 2, 2, 2],
            deriv: |z, w| (4.0 * z * z * z - 10.0 * z) / (2.0 * w),
        },
        Case {
            name: "∛(z³−1)",
            src: "cbrt(z^3 - 1)",
            sheets: 3,
            chi: -3,
            boundaries: 3,
            points: vec![C::new(1.0, 0.0), om, om * om],
            ram: vec![3, 3, 3],
            // w³ = z³ − 1 から 3w²w′ = 3z²
            deriv: |z, w| z * z / (w * w),
        },
        Case {
            name: "√(1+√z)",
            src: "sqrt(1 + sqrt(z))",
            sheets: 4,
            chi: 1,
            boundaries: 1,
            points: vec![C::new(0.0, 0.0), C::new(1.0, 0.0)],
            // 0: 値 ±1 がそれぞれ 2 枚の分岐（e = 2 が 2 つ）。1: √z = −1 の 2 枚が 0 で分岐（e = 2）、残り ±√2 は分岐しない（e = 1 が 2 つ）
            ram: vec![1, 1, 2, 2, 2],
            // w² = 1 + s, s² = z から s′ = 1/(2s), w′ = s′/(2w) = 1/(4 s w), s = w² − 1
            deriv: |_, w| 1.0 / (4.0 * (w * w - 1.0) * w),
        },
    ]
}

fn in_z(src: &str) -> Expr {
    let z = parse("(x + i*y)").unwrap();
    parse(src).unwrap().substitute(&|n| (n == "z").then(|| z.clone()))
}

fn build_sheets(src: &str, n: usize, log_sheets: usize) -> RiemannMesh {
    let br = enumerate(&in_z(src), &["x", "y"], &Params::new(), log_sheets, &DOM).unwrap_or_else(|e| panic!("{src}: {e}"));
    riemann_mesh(&br, DOM, n, true).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn build(src: &str, n: usize) -> RiemannMesh {
    build_sheets(src, n, DEFAULT_LOG_SHEETS)
}

fn topology(m: &RiemannMesh) -> Vec<Component> {
    let mut pts = Vec::with_capacity(m.w.len() * 4);
    for (v, w) in m.w.iter().enumerate() {
        let z = m.node_z[m.vnode[v] as usize];
        pts.extend([z.re, z.im, w.re, w.im]);
    }
    measure(&pts, 4, &m.tris, &[], 0.0, &|_| false).components
}

fn pair_max(x: [C; 3]) -> f64 {
    (x[0] - x[1]).norm().max((x[1] - x[2]).norm()).max((x[2] - x[0]).norm())
}

#[derive(Default, Debug)]
struct Jumps {
    /// 分岐点に接しないが、どこかの頂点が分岐点から RHO 未満
    near: f64,
    /// どの頂点も分岐点から RHO 以上
    far: f64,
    /// 接しない三角形の「飛び ÷ (三角形の z の差の最大 × 3 頂点の |w′| の最大)」の最大
    scaled: f64,
}

fn jumps(c: &Case, m: &RiemannMesh) -> Jumps {
    let dist = |z: C| c.points.iter().map(|b| (z - b).norm()).fold(f64::INFINITY, f64::min);
    let mut j = Jumps::default();
    for t in m.tris.chunks_exact(3) {
        let nodes = [t[0], t[1], t[2]].map(|v| m.vnode[v as usize] as usize);
        if nodes.iter().any(|&p| m.kind[p] == NodeKind::Branch) {
            continue;
        }
        let z = nodes.map(|p| m.node_z[p]);
        let w = [t[0], t[1], t[2]].map(|v| m.w[v as usize]);
        let jump = pair_max(w);
        if z.iter().map(|&z| dist(z)).fold(f64::INFINITY, f64::min) < RHO {
            j.near = j.near.max(jump);
        } else {
            j.far = j.far.max(jump);
        }
        let slope = (0..3).map(|k| (c.deriv)(z[k], w[k]).norm()).fold(0.0, f64::max);
        j.scaled = j.scaled.max(jump / (pair_max(z) * slope));
    }
    j
}

/// 頂点の周り（リンク）の形。(連結成分の数, 次数の最大, 1 つの輪か)。R0 と同じ
fn link_shape(edges: &[(u32, u32)]) -> (usize, usize, bool) {
    let mut ids: Vec<u32> = Vec::with_capacity(edges.len() + 1);
    let pos = |a: u32, ids: &mut Vec<u32>| match ids.iter().position(|&x| x == a) {
        Some(i) => i,
        None => {
            ids.push(a);
            ids.len() - 1
        }
    };
    let pairs: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| (pos(a, &mut ids), pos(b, &mut ids))).collect();
    let mut deg = vec![0usize; ids.len()];
    let mut parent: Vec<usize> = (0..ids.len()).collect();
    fn find(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            a = p[a];
        }
        a
    }
    for &(a, b) in &pairs {
        deg[a] += 1;
        deg[b] += 1;
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        parent[ra] = rb;
    }
    let comps = (0..ids.len()).filter(|&i| find(&mut parent, i) == i).count();
    let max_deg = deg.iter().copied().max().unwrap_or(0);
    (comps, max_deg, comps == 1 && deg.iter().all(|&d| d == 2))
}

/// (つまんだ頂点の数, 分岐点の頂点ごとの (分岐指数, 周りが 1 つの輪))。範囲の縁の上の頂点は周りが道なので、輪かどうかは見ない
fn links(m: &RiemannMesh) -> (usize, Vec<(usize, bool)>) {
    let nv = m.w.len();
    let mut start = vec![0usize; nv + 1];
    for &v in &m.tris {
        start[v as usize + 1] += 1;
    }
    for k in 0..nv {
        start[k + 1] += start[k];
    }
    let mut fill = start.clone();
    let mut opp = vec![(0u32, 0u32); m.tris.len()];
    for t in m.tris.chunks_exact(3) {
        for k in 0..3 {
            let v = t[k] as usize;
            opp[fill[v]] = (t[(k + 1) % 3], t[(k + 2) % 3]);
            fill[v] += 1;
        }
    }
    let mut pinched = 0;
    let mut ram = Vec::new();
    for v in 0..nv {
        let list = &opp[start[v]..start[v + 1]];
        if list.is_empty() {
            continue;
        }
        let (comps, max_deg, cycle) = link_shape(list);
        if comps > 1 || max_deg > 2 {
            pinched += 1;
        }
        let p = m.vnode[v];
        if m.kind[p as usize] == NodeKind::Branch {
            let fan = m.base.iter().filter(|t| t.contains(&p)).count();
            ram.push((list.len() / fan, cycle && list.len() % fan == 0));
        }
    }
    ram.sort();
    (pinched, ram)
}

struct Row {
    n: usize,
    h: f64,
    chi: i64,
    boundaries: usize,
    comps: Vec<Component>,
    pinched: usize,
    ram: Vec<(usize, bool)>,
    j: Jumps,
    ms: f64,
    m: RiemannMesh,
}

fn row(c: &Case, n: usize) -> Row {
    let t = Instant::now();
    let m = build(c.src, n);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let comps = topology(&m);
    let (pinched, ram) = links(&m);
    let j = jumps(c, &m);
    Row {
        n,
        h: m.h,
        chi: comps.iter().map(|c| c.chi).sum(),
        boundaries: comps.iter().map(|c| c.boundaries).sum(),
        comps,
        pinched,
        ram,
        j,
        ms,
        m,
    }
}

fn header() {
    eprintln!("| 関数 | 1 辺 | χ | 縁 | 分岐点 | 分岐指数 | 描かない | 二分 | 飛び（接しない） | 遠く ÷h | ÷(Δz·\\|w′\\|) | 頂点 | 三角形 | ms |");
    eprintln!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
}

fn print(c: &Case, r: &Row) {
    let s = &r.m.stats;
    eprintln!(
        "| {} | {} | {} | {} | {} | {:?} | {} | {} | {:.4} | {:.2} | {:.2} | {} | {} | {:.1} |",
        c.name,
        r.n,
        r.chi,
        r.boundaries,
        r.m.branch_points.len(),
        r.ram.iter().map(|x| x.0).collect::<Vec<_>>(),
        s.failed(),
        s.refined,
        r.j.near.max(r.j.far),
        r.j.far / r.h,
        r.j.scaled,
        r.m.w.len(),
        r.m.tris.len() / 3,
        r.ms
    );
}

/// 1 つの格子で、完了の条件の表と R0 の基準を確かめる
fn check_row(c: &Case, r: &Row) {
    let s = &r.m.stats;
    let what = format!("{} {}", c.name, r.n);
    assert_eq!(s.sheets, c.sheets, "{what}: 枚数");
    assert!(!s.truncated, "{what}");
    assert_eq!((s.failed(), s.holes, s.singular, s.edges), (0, 0, 0, 0), "{what}: {s:?}");
    // 分岐点: 期待する位置に 1 つずつ（ニュートン法の誤差は重根で 10⁻⁸ ほど）
    assert_eq!(r.m.branch_points.len(), c.points.len(), "{what}: {:?}", r.m.branch_points);
    for b in &c.points {
        assert!(r.m.branch_points.iter().any(|p| (p - b).norm() < 1e-6), "{what}: {b} が無い {:?}", r.m.branch_points);
    }
    assert_eq!(r.comps.len(), 1, "{what}: 成分 {:?}", r.comps);
    let k = &r.comps[0];
    assert_eq!((k.chi, k.boundaries, k.orientable, k.nonmanifold_edges), (c.chi, c.boundaries, true, 0), "{what}");
    assert_eq!(r.pinched, 0, "{what}: つまんだ頂点");
    // 分岐点の周りが 1 つの輪で、分岐指数が期待どおり（リーマン・フルヴィッツ: χ = n − Σ(e − 1)）
    assert!(r.ram.iter().all(|&(_, ok)| ok), "{what}: {:?}", r.ram);
    assert_eq!(r.ram.iter().map(|x| x.0).collect::<Vec<_>>(), c.ram, "{what}");
    let hurwitz = c.sheets as i64 - c.ram.iter().map(|&e| e as i64 - 1).sum::<i64>();
    assert_eq!(hurwitz, c.chi);
    // 飛びを、その場所の傾き × 三角形の大きさで割った値は、格子によらず 1 の程度（取り違えなら値の間隔の大きさで跳ねる。R0）
    assert!(r.j.scaled < 1.5, "{what}: 飛び ÷ (Δz·|w′|) = {}", r.j.scaled);
}

fn check(c: &Case) {
    header();
    let rows: Vec<Row> = SIDES.iter().chain(&OTHER_SIDES).map(|&n| row(c, n)).collect();
    for r in &rows {
        print(c, r);
    }
    for r in &rows {
        check_row(c, r);
    }
    // 遠くの三角形の飛びは C h（格子を半分にすると飛びも半分。R0）
    for w in rows[..SIDES.len()].windows(2) {
        let ratio = w[0].j.far / w[1].j.far;
        assert!((1.9..2.1).contains(&ratio), "{}: 遠くの飛びの比 {ratio}（{} → {}）", c.name, w[0].n, w[1].n);
    }
}

fn case(name: &str) -> Case {
    cases().into_iter().find(|c| c.name == name).expect("関数")
}

#[test]
fn sqrt_z() {
    check(&case("√z"));
}

#[test]
fn sqrt_two_points() {
    check(&case("√(z(z−1))"));
}

#[test]
fn sqrt_cubic() {
    check(&case("√(z³−1)"));
}

#[test]
fn sqrt_quartic() {
    check(&case("√((z²−1)(z²−4))"));
}

#[test]
fn cube_root_cubic() {
    check(&case("∛(z³−1)"));
}

#[test]
fn nested_sqrt() {
    check(&case("√(1+√z)"));
}

/// 同じマスに分岐点が 2 つある（$\sqrt{(z-1)(z-c)}$、$c$ が 1 のすぐ隣）。分岐点を結ぶ辺を分けて、扇形に 1 つずつにする
#[test]
fn close_branch_points() {
    for d in [C::new(0.01, 0.0), C::new(0.003, 0.004), C::new(0.0, 0.02)] {
        let c1 = C::new(1.0, 0.0) + d;
        let src = format!("sqrt((z - 1)*(z - ({} + {}*i)))", c1.re, c1.im);
        let src: &'static str = Box::leak(src.into_boxed_str());
        let c = Case {
            name: "√((z−1)(z−c))",
            src,
            sheets: 2,
            chi: 0,
            boundaries: 2,
            points: vec![C::new(1.0, 0.0), c1],
            ram: vec![2, 2],
            deriv: |_, _| C::new(f64::NAN, 0.0),
        };
        for n in [64, 150] {
            let r = row(&c, n);
            eprintln!("c = {c1}: 1 辺 {n}: χ {}・縁 {}・分岐点 {:?}・{:?}", r.chi, r.boundaries, r.m.branch_points, r.m.stats);
            let s = &r.m.stats;
            assert_eq!(s.failed(), 0, "{c1} {n}: {s:?}");
            assert_eq!(r.m.branch_points.len(), 2, "{c1} {n}");
            assert_eq!(r.comps.len(), 1, "{c1} {n}");
            assert_eq!((r.chi, r.boundaries, r.pinched), (0, 2, 0), "{c1} {n}");
            assert_eq!(r.ram.iter().map(|x| x.0).collect::<Vec<_>>(), vec![2, 2]);
        }
    }
}

/// 分岐点がマスの内側（格子の線から離れた所）。R0 の √(z−c)
#[test]
fn branch_point_inside_a_cell() {
    let c = Case {
        name: "√(z−c)",
        src: "sqrt(z - (0.123 + 0.456*i))",
        sheets: 2,
        chi: 1,
        boundaries: 1,
        points: vec![C::new(0.123, 0.456)],
        ram: vec![2],
        deriv: |_, w| 0.5 / w,
    };
    check(&c);
}

/// 枚数を打ち切った $\log z$（3 枚）: 原点は値が発散するので穴。負の実軸をまたぐ三角形は 3 枚のうち 2 枚を描き（k → k+1）、
/// 上の端は描かない（端。誤りに数えない）。円板 1 枚（R0 と同じ）
#[test]
fn truncated_log_is_one_disk() {
    for n in [64, 75, 150] {
        let m = build("log(z)", n);
        let comps = topology(&m);
        let (pinched, _) = links(&m);
        let s = &m.stats;
        eprintln!("log z: 1 辺 {n}: {comps:?}・{s:?}");
        assert!(s.truncated);
        assert_eq!(s.sheets, 3);
        assert_eq!(s.failed(), 0, "{n}: {s:?}");
        assert!(m.branch_points.is_empty(), "{n}: {:?}", m.branch_points);
        assert!(s.edges > 0);
        assert_eq!(comps.len(), 1, "{n}: {comps:?}");
        assert_eq!((comps[0].chi, comps[0].boundaries, pinched), (1, 1, 0), "{n}");
        // 描いた三角形の Im w は 2π 飛ばない
        for t in m.tris.chunks_exact(3) {
            let w = [t[0], t[1], t[2]].map(|v| m.w[v as usize]);
            let im = [w[0].im, w[1].im, w[2].im];
            let spread = im.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - im.iter().cloned().fold(f64::INFINITY, f64::min);
            assert!(spread < PI / 2.0, "{n}: {spread}");
        }
    }
}

/// 枚数の欄（D2）: 打ち切りの枚数を変えると枚数が変わり、つながり方（円板 1 枚）は同じ。
/// 1 枚は値の集合が 1 つなので切れ目で隣の枚が無いことが分からない（`lib.rs` は 1 枚の式を今の描き方で描く）
#[test]
fn log_sheet_count() {
    for k in [2, 5, 9] {
        let m = build_sheets("log(z)", 64, k);
        let comps = topology(&m);
        assert_eq!(m.stats.sheets, k);
        assert_eq!(m.stats.failed(), 0, "{k}: {:?}", m.stats);
        assert_eq!(comps.len(), 1, "{k}: {comps:?}");
        assert_eq!((comps[0].chi, comps[0].boundaries), (1, 1), "{k}");
    }
}

/// 原点がマスの内側にある $\log(z - c)$: 値が発散する所を囲む三角形は、二分しても一周して戻らないので穴に数える（描けなかった数に入れない）
#[test]
fn log_singularity_inside_a_cell() {
    let m = build("log(z - (0.123 + 0.456*i))", 64);
    let comps = topology(&m);
    let s = &m.stats;
    eprintln!("log(z − c): {comps:?}・{s:?}");
    assert_eq!(s.failed(), 0, "{s:?}");
    assert!(s.singular > 0, "{s:?}");
    assert_eq!(comps.len(), 1, "{comps:?}");
    assert_eq!((comps[0].chi, comps[0].boundaries), (1, 1));
}

/// 1 価の関数は 1 枚で、分岐点を探さない（陽関数と同じ格子の三角形）
#[test]
fn single_valued_is_the_plain_grid() {
    let m = build("z^2 + exp(z)", 32);
    assert_eq!(m.stats.sheets, 1);
    assert!(m.branch_points.is_empty());
    assert_eq!(m.tris.len() / 3, 2 * 32 * 32);
    let comps = topology(&m);
    assert_eq!((comps.len(), comps[0].chi, comps[0].boundaries), (1, 1, 1));
}

/// 半分に打ち切った表示範囲（$\sqrt z$ の分岐点が範囲の縁 x = 0 の上）
#[test]
fn branch_point_on_the_boundary() {
    let dom = [(0.0, 2.0), (-1.0, 1.0)];
    let br = enumerate(&in_z("sqrt(z)"), &["x", "y"], &Params::new(), 3, &dom).unwrap();
    for n in [32, 33] {
        let m = riemann_mesh(&br, dom, n, true).unwrap();
        eprintln!("√z（縁の上）{n}: {:?}・{:?}", m.branch_points, m.stats);
        assert_eq!(m.stats.failed(), 0, "{n}: {:?}", m.stats);
        // 右半分の上では √z は 2 つの円板に分かれ、縁の上の原点（分岐点）の 1 点で接する。全部の三角形を 2 枚とも描く
        assert_eq!(m.branch_points.len(), 1, "{n}");
        assert_eq!(m.tris.len() / 3, 2 * m.base.len(), "{n}");
    }
}

// ---- R3: 分岐点・モノドロミー・種数 ----

/// R2 のメッシュと R3 の結果（`dom` の範囲、1 辺 n、打ち切りの枚数 `log_sheets`）
fn analysis_in(src: &str, n: usize, dom: [(f64, f64); 2], log_sheets: usize) -> (RiemannMesh, Analysis) {
    let br = enumerate(&in_z(src), &["x", "y"], &Params::new(), log_sheets, &dom).unwrap_or_else(|e| panic!("{src}: {e}"));
    let m = riemann_mesh(&br, dom, n, true).unwrap_or_else(|e| panic!("{src}: {e}"));
    let a = analyze(&br, &m, dom);
    (m, a)
}

fn analysis(src: &str, n: usize) -> (RiemannMesh, Analysis) {
    analysis_in(src, n, DOM, DEFAULT_LOG_SHEETS)
}

/// 有限の分岐点の (位置, 巡回の長さ) を位置の順に
fn finite_points(a: &Analysis, place: Place) -> Vec<(C, Vec<usize>)> {
    a.points.iter().filter(|p| p.place == place).map(|p| (p.z, p.cycles.clone())).collect()
}

fn show(src: &str, n: usize, a: &Analysis, ms: f64) {
    let pts: Vec<String> = a
        .points
        .iter()
        .map(|p| format!("{:.4}{:+.4}i{}:{:?}{}", p.z.re, p.z.im, ["", "（縁）", "（外）", ""][p.place as usize], p.cycles, if p.log { "log" } else { "" }))
        .collect();
    let inf = a.infinity.as_ref().map(|p| format!("{:?}{}", p.cycles, if p.log { "log" } else { "" }));
    eprintln!(
        "| {src} | {n} | {} | {:?} | {} | {:?} | {:?} | {:?} | χ {} / {:?} | {:.1} |",
        a.sheets,
        a.genus,
        pts.join(" "),
        inf,
        a.sum,
        a.why,
        a.chi_mesh,
        a.chi_formula,
        ms
    );
}

struct GenusCase {
    src: &'static str,
    genus: i64,
    /// 範囲の中の分岐点と巡回の長さ（分岐しない枚の 1 も含む）
    points: Vec<(C, Vec<usize>)>,
    infinity: Vec<usize>,
}

fn genus_cases() -> Vec<GenusCase> {
    let om = omega();
    let roots5: Vec<C> = (0..5).map(|k| C::from_polar(1.0, 2.0 * PI * k as f64 / 5.0)).collect();
    vec![
        GenusCase { src: "sqrt(z)", genus: 0, points: vec![(C::new(0.0, 0.0), vec![2])], infinity: vec![2] },
        GenusCase { src: "sqrt(z*(z - 1))", genus: 0, points: vec![(C::new(0.0, 0.0), vec![2]), (C::new(1.0, 0.0), vec![2])], infinity: vec![1, 1] },
        GenusCase { src: "sqrt(z^3 - 1)", genus: 1, points: vec![(om * om, vec![2]), (om, vec![2]), (C::new(1.0, 0.0), vec![2])], infinity: vec![2] },
        GenusCase {
            src: "sqrt((z^2 - 1)*(z^2 - 4))",
            genus: 1,
            points: [-2.0, -1.0, 1.0, 2.0].map(|x| (C::new(x, 0.0), vec![2])).to_vec(),
            infinity: vec![1, 1],
        },
        GenusCase { src: "cbrt(z^3 - 1)", genus: 1, points: vec![(om * om, vec![3]), (om, vec![3]), (C::new(1.0, 0.0), vec![3])], infinity: vec![1, 1, 1] },
        GenusCase { src: "sqrt(z^5 - 1)", genus: 2, points: roots5.iter().map(|&z| (z, vec![2])).collect(), infinity: vec![2] },
        // 0 では値 ±1 の 2 組が分岐、1 では √z = −1 の 2 枚だけが分岐。無限遠は z^{1/4} の 4 枚が 1 つの巡回
        GenusCase { src: "sqrt(1 + sqrt(z))", genus: 0, points: vec![(C::new(0.0, 0.0), vec![2, 2]), (C::new(1.0, 0.0), vec![2, 1, 1])], infinity: vec![4] },
    ]
}

fn sort_points(mut v: Vec<(C, Vec<usize>)>) -> Vec<(C, Vec<usize>)> {
    v.sort_by(|a, b| a.0.re.total_cmp(&b.0.re).then(a.0.im.total_cmp(&b.0.im)));
    v
}

/// 計画 R3 の完了の条件: 種数が $\sqrt{z(z-1)}$: 0、$\sqrt{z^3-1}$: 1、$\sqrt{(z^2-1)(z^2-4)}$: 1、$\sqrt[3]{z^3-1}$: 1、$\sqrt{z^5-1}$: 2
/// （ほかに $\sqrt z$・$\sqrt{1+\sqrt z}$ は 0）。分岐点ごとの巡回・無限遠の巡回（大きな輪で求める）も、どの格子でも同じ
#[test]
fn genus_of_closed_riemann_surfaces() {
    for c in genus_cases() {
        for n in [64, 75, 96, 128] {
            let t = Instant::now();
            let (m, a) = analysis(c.src, n);
            show(c.src, n, &a, t.elapsed().as_secs_f64() * 1e3);
            let what = format!("{} {n}", c.src);
            assert_eq!(a.genus, Some(c.genus), "{what}: {:?}", a.why);
            assert_eq!(a.why, Why::Shown, "{what}");
            assert_eq!(a.components, Some(1), "{what}");
            assert!(!a.pinched, "{what}");
            let got = finite_points(&a, Place::Inside);
            assert_eq!(got.len(), c.points.len(), "{what}: {got:?}");
            for (wz, wc) in &c.points {
                let g = got.iter().find(|(gz, _)| (gz - wz).norm() < 1e-6).unwrap_or_else(|| panic!("{what}: {wz} が無い {got:?}"));
                assert_eq!(&g.1, wc, "{what}: {wz}");
            }
            assert!(finite_points(&a, Place::Outside).is_empty() && finite_points(&a, Place::Edge).is_empty(), "{what}: {:?}", a.points);
            let inf = a.infinity.as_ref().expect("無限遠");
            assert_eq!((inf.cycles.clone(), inf.log), (c.infinity.clone(), false), "{what}: 無限遠");
            // リーマン・フルヴィッツ: 2g − 2 = −2n + Σ(ℓ − 1)
            assert_eq!(2 * c.genus - 2, -2 * a.sheets as i64 + a.sum.expect("和") as i64, "{what}");
            // 分岐点の印: 範囲の中の分岐点ごとに、長さ 2 以上の巡回の数だけ値がある
            for p in &a.points {
                let k = p.cycles.iter().filter(|&&l| l > 1).count();
                assert_eq!(p.values.len(), k, "{what}: {} の印 {:?}", p.z, p.values);
            }
            drop(m);
        }
    }
}

/// 計画 R3 の完了の条件: メッシュの χ（U0 の `topology::measure`）と、R3 の分岐指数から 2.4 の 1 つ目の式
/// $\chi = n - \sum_{p \in D} (e_p - 1)$ で計算した値が一致（R2 の 6 つの関数と、分岐点がマスの内側・近い 2 つ・枝が交わるだけの所）
#[test]
fn mesh_chi_agrees_with_ramification() {
    let mut srcs: Vec<&str> = cases().iter().map(|c| c.src).collect();
    srcs.extend(["sqrt(z - (0.123 + 0.456*i))", "sqrt((z - 1)*(z - (1.01 + 0*i)))", "z*sqrt(z - 1)", "(z - 1)*sqrt(z*(z + 2))", "sqrt(z^5 - 1)"]);
    for src in srcs {
        for n in [64, 75, 96, 150] {
            let (m, a) = analysis(src, n);
            let chi: i64 = topology(&m).iter().map(|c| c.chi).sum();
            assert_eq!(a.chi_mesh, chi, "{src} {n}");
            assert_eq!(a.chi_formula, Some(chi), "{src} {n}: {:?}", a.points);
        }
    }
}

/// 範囲の外の分岐点（輪のマスを分けて絞る）: $\sqrt{z^2 - 16}$ を $[-3, 3]^2$ で。描いた面は 2 枚の円板に分かれるが、
/// 閉じた面は 1 つの球（種数 0）。同じマスに入る 2 つの分岐点 $\sqrt{(z-4)(z-4.5)}$ も、怪しいマスを分けて見つける
#[test]
fn branch_points_outside_the_range() {
    for (src, want) in [("sqrt(z^2 - 16)", [C::new(-4.0, 0.0), C::new(4.0, 0.0)]), ("sqrt((z - 4)*(z - 4.5))", [C::new(4.0, 0.0), C::new(4.5, 0.0)])] {
        for n in [64, 96] {
            let t = Instant::now();
            let (m, a) = analysis(src, n);
            show(src, n, &a, t.elapsed().as_secs_f64() * 1e3);
            assert_eq!(topology(&m).len(), 2, "{src}: 範囲の中は 2 枚の円板");
            assert_eq!((a.genus, a.components), (Some(0), Some(1)), "{src} {n}: {:?}", a.why);
            let out = finite_points(&a, Place::Outside);
            assert_eq!(out.len(), 2, "{src} {n}: {out:?}");
            for (w, (z, cyc)) in want.iter().zip(sort_points(out)) {
                assert!((z - w).norm() < 0.02, "{src} {n}: {z} と {w}");
                assert_eq!(cyc, vec![2]);
            }
            assert_eq!(a.infinity.as_ref().map(|p| p.cycles.clone()), Some(vec![1, 1]));
        }
    }
}

/// 範囲の縁の上の分岐点（R2 は一周できない）: $\sqrt z$ を $[0, 2] \times [-1, 1]$ で。円で分岐指数 2、種数 0
#[test]
fn branch_point_on_the_edge_by_a_circle() {
    for n in [32, 33] {
        let (_, a) = analysis_in("sqrt(z)", n, [(0.0, 2.0), (-1.0, 1.0)], 3);
        let edge = finite_points(&a, Place::Edge);
        assert_eq!(edge.len(), 1, "{n}: {:?}", a.points);
        assert!(edge[0].0.norm() < 1e-9 && edge[0].1 == vec![2], "{n}: {edge:?}");
        assert_eq!(a.genus, Some(0), "{n}: {:?}", a.why);
    }
}

/// 打ち切った関数: 種数は出さない。$\log z$ は原点（穴）と無限遠が対数の分岐点。$\arcsin z$ は ±1 が分岐指数 2（打ち切った枚の中で 3 組）、
/// 無限遠が対数の分岐点
#[test]
fn truncated_functions_have_log_points() {
    for n in [64, 75] {
        let (_, a) = analysis("log(z)", n);
        assert_eq!((a.genus, a.why), (None, Why::Truncated));
        assert_eq!(a.points.len(), 1, "{n}: {:?}", a.points);
        assert!(a.points[0].z.norm() < 1e-9 && a.points[0].log, "{n}: {:?}", a.points);
        assert!(a.infinity.as_ref().is_some_and(|p| p.log), "{n}: {:?}", a.infinity);
        let (_, a) = analysis("asin(z)", n);
        assert_eq!(a.why, Why::Truncated);
        let pts = sort_points(finite_points(&a, Place::Inside));
        assert_eq!(pts.len(), 2, "{n}: {:?}", a.points);
        assert!((pts[0].0 + 1.0).norm() < 1e-6 && (pts[1].0 - 1.0).norm() < 1e-6, "{pts:?}");
        assert!(pts.iter().all(|(_, c)| c.iter().all(|&l| l == 2)), "{pts:?}");
        assert!(a.points.iter().all(|p| !p.log), "{:?}", a.points);
        assert!(a.infinity.as_ref().is_some_and(|p| p.log), "{n}: {:?}", a.infinity);
    }
    // 原点がマスの内側の log（値が発散する小さな三角形のかたまり）
    let (_, a) = analysis("log(z - (0.123 + 0.456*i))", 64);
    assert_eq!(a.points.len(), 1, "{:?}", a.points);
    assert!((a.points[0].z - C::new(0.123, 0.456)).norm() < 0.05 && a.points[0].log, "{:?}", a.points);
}

/// 値が発散する分岐点（$1/\sqrt z$ の原点は穴）と、値に掛かる極（入れ替わらないので表に入れない）。
/// 極がマスの内側にあると R2 が対応を取り違えていた（#256。R5 で、2 つ以上の値に掛かる極の周りを穴にして直した）。
/// つまんだ頂点があるときに種数を出さないガードは残す
#[test]
fn holes_poles_and_the_pinch_guard() {
    // 原点は格子の頂点（穴）。穴の周りの円で分岐指数 2、無限遠も 2、種数 0
    let (m, a) = analysis("1/sqrt(z)", 64);
    assert_eq!(a.genus, Some(0), "{:?}・{:?}", a.why, a.points);
    assert_eq!(finite_points(&a, Place::Inside), vec![(C::new(0.0, 0.0), vec![2])]);
    assert_eq!(a.chi_formula, Some(topology(&m).iter().map(|c| c.chi).sum()));
    // 極 2 が格子の頂点（1 辺 96）: 穴。入れ替わらないので表に入れず、種数 0
    let (m, a) = analysis("sqrt(z^2 - 1)/(z - 2)", 96);
    assert_eq!(a.genus, Some(0), "{:?}・{:?}", a.why, a.points);
    assert_eq!(a.points.len(), 2, "{:?}", a.points);
    assert_eq!(a.chi_formula, Some(-2));
    assert_eq!(topology(&m).iter().map(|c| c.chi).sum::<i64>(), -2);
    // 極 2 がマスの内側（1 辺 64・75）: 2 つの値に掛かる極を探して周りを穴にする（#256。R5 で直した）ので、頂点のときと同じ
    for n in [64, 75] {
        let (m, a) = analysis("sqrt(z^2 - 1)/(z - 2)", n);
        assert!(!a.pinched, "{n}: {a:?}");
        assert_eq!((a.genus, a.why, a.chi_formula), (Some(0), Why::Shown, Some(-2)), "{n}: {a:?}");
        assert_eq!(topology(&m).iter().map(|c| c.chi).sum::<i64>(), -2, "{n}");
    }
    // 枝が交わるだけの所（z√(z − 1) の 0）は入れ替わらないので表に入れない
    let (_, a) = analysis("z*sqrt(z - 1)", 64);
    assert_eq!(finite_points(&a, Place::Inside), vec![(C::new(1.0, 0.0), vec![2])]);
    assert_eq!(a.genus, Some(0));
}

/// 時間（計画 R2: 1 辺 128 で 200 ms 以内。値の集合を作る所から、分岐点・対応・二分まで。ネイティブの release、5 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn riemann_mesh_time() {
    for c in cases() {
        let ms = (0..5)
            .map(|_| {
                let t = Instant::now();
                drop(build(c.src, 128));
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        eprintln!("{}: {ms:.1} ms", c.name);
        assert!(ms < 200.0, "{}: {ms} ms", c.name);
    }
}


// ---- plot（lib.rs）から ----

const FLAG_RIEMANN: u32 = 16384;

/// 陽関数の行を、複素数の色分け `mode`（1: |w|, 2: Re, 3: Im, 4: arg）で描く
fn draw(src: &str, dims: u32, mode: u32, flags: u32, n: u32, params: &[(&str, f64, f64)]) -> graph_core::MeshResult {
    draw_rotated(src, dims, mode, flags, n, params, &[0.0; 10])
}

/// [`draw`] を、n 次元の回転 `rot`（(0,1), (0,2), … の順の 10 個）をかけて
fn draw_rotated(src: &str, dims: u32, mode: u32, flags: u32, n: u32, params: &[(&str, f64, f64)], rot: &[f64]) -> graph_core::MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::definitions("");
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, p.2]).collect();
    let complex: Vec<&str> = params.iter().filter(|p| p.2 != 0.0).map(|p| p.0).collect();
    let d = dims as usize;
    graph_core::plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        n,
        24,
        "t",
        &[0.0, 5.0],
        &names.join(","),
        &values,
        &complex.join(","),
        dims,
        &[0, 1, 2],
        &vec![0.0; d],
        &vec![f64::NAN; 2 * d],
        "",
        &[],
        16,
        rot,
        &[0.0; 5],
        0.0,
        mode,
        false,
        false,
        1,
        false,
        flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn plot_draws_the_riemann_surface() {
    let r = draw("z = sqrt(x + i y)", 3, 2, FLAG_RIEMANN, 64, &[]);
    assert_eq!(r.riemann_available(), 1);
    assert!(r.kind().contains("リーマン面（2 枚）"), "{}", r.kind());
    let info = r.riemann_info();
    assert_eq!(&info[..6], &[2.0, 0.0, 0.0, 0.0, 0.0, 1.0], "{info:?}");
    // 2 枚とも全部の三角形（分岐点の扇形を含む）
    assert!(r.indices().len() / 3 >= 2 * 2 * 64 * 64, "{}", r.indices().len() / 3);
    // 色分けの値は頂点ごと
    assert_eq!(r.complex_values().len(), r.positions().len());
}

/// ⚙ を切っていれば今の描き方（リーマン面の情報だけを返す）
#[test]
fn plot_without_the_flag_is_unchanged() {
    for (src, multi) in [("z = sqrt(x + i y)", 1), ("z = ln(x + i y)", 2), ("z = (x + i y)^2", 0), ("z = floor(x) + sqrt(x + i y)", 1), ("z = abs(sqrt(x + i y)) + i", 0)] {
        let r = draw(src, 3, 2, 0, 64, &[]);
        assert_eq!(r.riemann_available(), multi, "{src}");
        assert!(r.riemann_info().is_empty(), "{src}");
        assert!(!r.kind().contains("リーマン面"), "{src}: {}", r.kind());
    }
    // 色分けをしない陽関数は、⚙ を付けても今のまま
    let a = draw("z = sqrt(x + i y)", 3, 0, FLAG_RIEMANN, 64, &[]);
    let b = draw("z = sqrt(x + i y)", 3, 0, 0, 64, &[]);
    assert_eq!(a.riemann_available(), 0);
    assert_eq!((a.positions(), a.indices(), a.kind()), (b.positions(), b.indices(), b.kind()));
    // 一価の関数は、⚙ を付けても今のまま
    let a = draw("z = (x + i y)^2", 3, 2, FLAG_RIEMANN, 64, &[]);
    let b = draw("z = (x + i y)^2", 3, 2, 0, 64, &[]);
    assert_eq!((a.positions(), a.indices(), a.kind()), (b.positions(), b.indices(), b.kind()));
}

/// 枚数の欄（D2）: 打ち切りの枚数は `riemann_sheets` で、その 1 回だけ効く
#[test]
fn plot_uses_the_sheet_count() {
    graph_core::riemann_sheets(5);
    let r = draw("z = ln(x + i y)", 3, 3, FLAG_RIEMANN, 48, &[]);
    assert!(r.kind().contains("リーマン面（5 枚で打ち切り）"), "{}", r.kind());
    assert_eq!(r.riemann_info()[..2], [5.0, 1.0]);
    let r = draw("z = ln(x + i y)", 3, 3, FLAG_RIEMANN, 48, &[]);
    assert!(r.kind().contains("（3 枚で打ち切り）"), "{}", r.kind());
    // 1 枚は今の描き方（主値）
    graph_core::riemann_sheets(1);
    let a = draw("z = ln(x + i y)", 3, 3, FLAG_RIEMANN, 48, &[]);
    let b = draw("z = ln(x + i y)", 3, 3, 0, 48, &[]);
    assert_eq!((a.positions(), a.indices()), (b.positions(), b.indices()));
    assert!(a.kind().contains("1 枚なので"), "{}", a.kind());
}

/// 複素数のスライダー: 分岐点がスライダーの値の所に動く（√((z − 1)(z − c))）
#[test]
fn plot_follows_a_complex_slider() {
    let r = draw("z = sqrt((x + i y - 1)(x + i y - c))", 3, 2, FLAG_RIEMANN, 64, &[("c", -1.0, 0.5)]);
    let info = r.riemann_info();
    assert_eq!(info[5], 2.0, "{info:?}");
    let bp: Vec<C> = info[6..10].chunks_exact(2).map(|p| C::new(p[0], p[1])).collect();
    assert!(bp.iter().any(|b| (b - C::new(-1.0, 0.5)).norm() < 1e-6), "{bp:?}");
    assert!(bp.iter().any(|b| (b - C::new(1.0, 0.0)).norm() < 1e-6), "{bp:?}");
    assert!(r.used_params().split(',').any(|p| p == "c"));
}

/// 4 次元で回した表示で ⚙ を切っても、⚙ のチェックを出し続ける（多価の関数かを、回転を 0 にした式で調べる）。
/// 2026-12-10 の文書 1 の区切りで見つけた: サンプル「√(x + iy) のリーマン面」（4 次元で回す）でチェックを外すと、
/// 回した陽関数（`Plot::Tilted`）では ⚙ がオンのときしか回転を戻して調べていなかったので、チェックが消えて二度と付けられなかった
#[test]
fn checkbox_stays_when_turned_off_in_a_rotated_view() {
    let mut rot = [0.0; 10];
    rot[7] = 0.6; // (z, w) の面
    rot[2] = 0.3; // (x, w) の面
    for dims in [3, 4] {
        let on = draw_rotated("z = sqrt(x + i y)", dims, 2, FLAG_RIEMANN, 32, &[], &rot);
        let off = draw_rotated("z = sqrt(x + i y)", dims, 2, 0, 32, &[], &rot);
        assert_eq!(on.riemann_available(), 1, "{dims} 次元・オン: {}", on.kind());
        assert_eq!(off.riemann_available(), 1, "{dims} 次元・オフ: {}", off.kind());
        assert!(!off.kind().contains("リーマン面"), "{}", off.kind());
        let one = draw_rotated("z = (x + i y)^2", dims, 2, 0, 32, &[], &rot);
        assert_eq!(one.riemann_available(), 0, "{dims} 次元・一価");
    }
}

/// 4 次元: 高さ Re w の面の隠れた座標 w に Im w が入り、(z, w) の面で 90° 回すと高さが Im w になる
#[test]
fn four_dimensional_rotation_shows_the_imaginary_part() {
    let mut r = draw("z = sqrt(x + i y)", 4, 2, FLAG_RIEMANN, 32, &[]);
    assert!(r.kind().contains("リーマン面"), "{}", r.kind());
    let shape = r.take_shape().expect("形");
    assert!(shape.view_dependent());
    // 回転の並び (0,1), (0,2), (0,3), (0,4), (1,2), (1,3), (1,4), (2,3), …: (2,3) は 8 番目
    let mut rot = [0.0; 10];
    rot[7] = std::f64::consts::FRAC_PI_2;
    let turned = shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &rot, &[0.0; 5], 0.0).unwrap();
    let pos = turned.positions();
    let flat = shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &[0.0; 10], &[0.0; 5], 0.0).unwrap();
    let pos0 = flat.positions();
    assert_eq!(pos.len(), pos0.len());
    // 回す前の高さは Re √z、回した後の高さは ±Im √z（向きは回転の符号による）
    let mut max_diff = 0.0f64;
    for (p, q) in pos.chunks_exact(3).zip(pos0.chunks_exact(3)) {
        let z = C::new(q[0] as f64, q[1] as f64);
        let w = z.sqrt();
        assert!((q[2] as f64 - w.re).abs() < 1e-4 || (q[2] as f64 + w.re).abs() < 1e-4, "{q:?}");
        let im = p[2] as f64;
        max_diff = max_diff.max((im.abs() - w.im.abs()).abs());
    }
    assert!(max_diff < 1e-4, "{max_diff}");
    // 回転を 0 に戻しても作り直さずに射影できる（回した陽関数とちがい RECOMPUTE にならない）
    assert!(shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &[0.0; 10], &[0.0; 5], 0.0).is_ok());
}

/// `riemann_info` の R3 の並び（R2 の並びの後ろ）: (種数, 理由, 行（Re, Im, 場所, 印, 巡回）, 位相の成分の数, 印の点の数)
#[allow(clippy::type_complexity)]
fn r3_part(info: &[f64]) -> (f64, f64, Vec<(f64, f64, f64, f64, Vec<f64>)>, usize, usize) {
    let mut k = 6 + 2 * info[5] as usize;
    let (genus, why) = (info[k], info[k + 1]);
    let m = info[k + 4] as usize;
    k += 5;
    let mut rows = Vec::new();
    for _ in 0..m {
        let c = info[k + 4] as usize;
        rows.push((info[k], info[k + 1], info[k + 2], info[k + 3], info[k + 5..k + 5 + c].to_vec()));
        k += 5 + c;
    }
    let q = info[k] as usize;
    k += 1 + 8 * q;
    (genus, why, rows, q, info[k] as usize)
}

/// R3: `plot` の `riemann_info` に種数・分岐点の表・描いた面の位相・印が入り、分岐点に塗った丸の印が付く（射影し直しても）
#[test]
fn plot_reports_branch_points_and_genus() {
    let r = draw("z = sqrt((x + i y)^3 - 1)", 3, 2, FLAG_RIEMANN, 64, &[]);
    let (genus, why, rows, comps, marks) = r3_part(&r.riemann_info());
    assert_eq!((genus, why), (1.0, 0.0));
    // 範囲の中の 3 つ（場所 0、分岐指数 2）と無限遠（場所 3、分岐指数 2）
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(rows[..3].iter().all(|r| r.2 == 0.0 && r.3 == 0.0 && r.4 == vec![2.0]), "{rows:?}");
    assert!(rows[3].0.is_nan() && rows[3].2 == 3.0 && rows[3].4 == vec![2.0], "{rows:?}");
    // 描いた面: 1 つの成分（χ = −1・縁 1 本は U0 の 8 個の並び）
    assert_eq!(comps, 1);
    let info = r.riemann_info();
    let topo_at = info.len() - 1 - marks * 3 - 8;
    assert_eq!((info[topo_at + 3], info[topo_at + 4]), (-1.0, 1.0));
    // 印: 3 つの分岐点の上（高さ Re w = 0）
    assert_eq!(marks, 3);
    let mut r = r;
    let m = r.take_marks();
    assert_eq!(m.len(), 9, "{m:?}");
    assert!(m.chunks_exact(3).all(|p| p[2].abs() < 1e-6 && ((p[0] as f64).hypot(p[1] as f64) - 1.0).abs() < 1e-5), "{m:?}");
    // 打ち切った log: 種数なし（理由 1）、原点と無限遠が対数の分岐点（印 1）
    let r = draw("z = ln(x + i y)", 3, 3, FLAG_RIEMANN, 64, &[]);
    let (genus, why, rows, _, _) = r3_part(&r.riemann_info());
    assert!(genus.is_nan() && why == 1.0, "{genus} {why}");
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().all(|r| r.3 == 1.0), "{rows:?}");
}

/// 4 次元で回しても、分岐点の印は射影し直す（√z の原点の印は (0, 0, 0)、値 w = 0）
#[test]
fn branch_marks_follow_the_rotation() {
    let mut r = draw("z = sqrt(x + i y)", 4, 2, FLAG_RIEMANN, 32, &[]);
    assert_eq!(r.take_marks().len(), 3);
    let shape = r.take_shape().expect("形");
    let mut rot = [0.0; 10];
    rot[7] = std::f64::consts::FRAC_PI_2;
    let mut turned = shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &rot, &[0.0; 5], 0.0).unwrap();
    let m = turned.take_marks();
    assert_eq!(m.len(), 3, "{m:?}");
    assert!(m.iter().all(|v| v.abs() < 1e-6), "{m:?}");
}

/// 枝が交わるだけで入れ替わらない所（Δ = 0 だが分岐しない）: 2 枚をその頂点でつままない（扇形の一周の置換の巡回ごとに頂点を分ける）
#[test]
fn crossing_sheets_are_not_pinched() {
    for (src, comps_n, chi, b) in [("z*sqrt(z - 1)", 1, 1, 1), ("sqrt(z^2)", 2, 2, 2), ("(z - 1)*sqrt(z*(z + 2))", 1, 0, 2)] {
        for n in [64, 75, 150] {
            let m = build(src, n);
            let comps = topology(&m);
            let (pinched, ram) = links(&m);
            eprintln!("{src} {n}: {comps:?}・{:?}・{ram:?}", m.branch_points);
            assert_eq!(m.stats.failed(), 0, "{src} {n}: {:?}", m.stats);
            assert_eq!(pinched, 0, "{src} {n}");
            assert_eq!(comps.len(), comps_n, "{src} {n}: {comps:?}");
            let total: i64 = comps.iter().map(|c| c.chi).sum();
            let bd: usize = comps.iter().map(|c| c.boundaries).sum();
            assert_eq!((total, bd), (chi, b), "{src} {n}");
        }
    }
}


// ---- 方程式で書くリーマン面（R4。D5 の ⦃(z, w) ∣ P(z, w) = 0⦄）----

use graph_core::branch::Algebraic;

/// $P(z, w)$（`src`。$w$ の多項式）の根の集合
fn algebraic(src: &str) -> Algebraic {
    Algebraic::new(&parse(src).unwrap(), "z", "w", &Params::new(), &DOM).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// [`row`] と同じ数を、方程式の根の集合（`c.src` は $P$）で作ったメッシュから
fn equation_row(c: &Case, n: usize) -> Row {
    let a = algebraic(c.src);
    let t = Instant::now();
    let m = riemann_mesh(&a, DOM, n, true).unwrap_or_else(|e| panic!("{}: {e}", c.src));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let comps = topology(&m);
    let (pinched, ram) = links(&m);
    let j = jumps(c, &m);
    Row {
        n,
        h: m.h,
        chi: comps.iter().map(|c| c.chi).sum(),
        boundaries: comps.iter().map(|c| c.boundaries).sum(),
        comps,
        pinched,
        ram,
        j,
        ms,
        m,
    }
}

/// [`check`] と同じことを方程式で。返すのは格子ごとの行
fn check_equation(c: &Case) -> Vec<Row> {
    header();
    let rows: Vec<Row> = SIDES.iter().chain(&OTHER_SIDES).map(|&n| equation_row(c, n)).collect();
    for r in &rows {
        print(c, r);
    }
    for r in &rows {
        check_row(c, r);
    }
    for w in rows[..SIDES.len()].windows(2) {
        let ratio = w[0].j.far / w[1].j.far;
        assert!((1.9..2.1).contains(&ratio), "{}: 遠くの飛びの比 {ratio}（{} → {}）", c.name, w[0].n, w[1].n);
    }
    rows
}

/// 縁を円板でふさいだ閉じた面の種数 $g = (2 - \chi - b)/2$（全部の分岐点が範囲の中なら、縁の輪は無限遠の周りの置換の巡回。
/// $2g - 2 = -2n + \sum_p (e_p - 1) + (n - b)$ と同じ）
fn genus(r: &Row) -> i64 {
    (2 - r.chi - r.boundaries as i64) / 2
}

fn w_squared_case() -> Case {
    let om = omega();
    Case {
        name: "w²=z³−1",
        src: "w^2 - (z^3 - 1)",
        sheets: 2,
        chi: -1,
        boundaries: 1,
        points: vec![C::new(1.0, 0.0), om, om * om],
        ram: vec![2, 2, 2],
        deriv: |z, w| 3.0 * z * z / (2.0 * w),
    }
}

fn w_cubed_case() -> Case {
    // 判別式 −4 − 27z² = 0: z = ±2i/(3√3)。どちらでも 2 つの根が重なり（e = 2）、残りの 1 つは分岐しない（e = 1）
    let b = 2.0 / (3.0 * 3f64.sqrt());
    Case {
        name: "w³+w=z",
        src: "w^3 + w - z",
        sheets: 3,
        chi: 1,
        boundaries: 1,
        points: vec![C::new(0.0, -b), C::new(0.0, b)],
        ram: vec![1, 1, 2, 2],
        deriv: |_, w| 1.0 / (3.0 * w * w + 1.0),
    }
}

/// 計画 R4 の完了の条件: $w^2 = z^3 - 1$ は R2 の $\sqrt{z^3 - 1}$ と同じ $\chi$・縁・分岐点・分岐指数。閉じた面の種数は 1
#[test]
fn equation_matches_sqrt_cubic() {
    let rows = check_equation(&w_squared_case());
    let r2 = case("√(z³−1)");
    for r in &rows {
        let s = row(&r2, r.n);
        assert_eq!((r.chi, r.boundaries), (s.chi, s.boundaries), "{}", r.n);
        assert_eq!(r.ram, s.ram, "{}", r.n);
        assert_eq!(genus(r), 1, "{}", r.n);
    }
}

/// 計画 R4 の完了の条件: $w^3 + w = z$（主値の式で書けない）。分岐点 2 つ（e = 2）と無限遠（e = 3。縁 1 本）から、
/// リーマン・フルヴィッツで $\chi = 3 - 2 = 1$、閉じた面の種数 0（$2g - 2 = -6 + 1 + 1 + 2$）
#[test]
fn equation_w_cubed_plus_w_is_genus_zero() {
    let rows = check_equation(&w_cubed_case());
    for r in &rows {
        assert_eq!(genus(r), 0, "{}", r.n);
    }
}

/// 最高次の係数 $a_d(z)$ が 0 になる点（根が無限遠へ飛ぶ）は、節点にして穴にする（R2 の穴と同じ。[`graph_core::branch::ValueSet::poles`]）。
/// 穴は全部の枚から小さな円板を除くので、$\chi$ は穴の上の枚数だけ減り、縁が増える。
/// - $(z - 2)w^2 + w - 1$: $z = 2$ で片方の根が極。分岐点 $7/4$（判別式 $4z - 7$）。2 枚とも穴が開き $\chi = 1 - 2 = -1$・縁 3
/// - 同じ形で零点がマスの内側（$c = 0.123 + 0.456i$）。分岐点 $c - 1/4$
/// - $z w^2 = 1$（$w = \pm 1/\sqrt z$）: 原点は分岐点で極。2 枚がつながった円環 $\chi = 0$・縁 2
///
/// 穴にしないと、零点がマスの内側のとき（1 辺 64・128 で $z = 2$）極の周りの対応を取り違え、$\chi = -3$・つまんだ頂点 2 つになっていた
#[test]
fn equation_leading_coefficient_zero() {
    let c = C::new(0.123, 0.456);
    for (src, chi, b, points) in [
        ("(z - 2) w^2 + w - 1", -1, 3, vec![C::new(1.75, 0.0)]),
        ("(z - (0.123 + 0.456 i)) w^2 + w - 1", -1, 3, vec![c - 0.25]),
        ("z w^2 - 1", 0, 2, vec![]),
    ] {
        for n in [60, 64, 75, 128] {
            let a = algebraic(src);
            let m = riemann_mesh(&a, DOM, n, true).unwrap();
            let comps = topology(&m);
            let (pinched, ram) = links(&m);
            eprintln!("{src} {n}: {comps:?}・分岐点 {:?}・{ram:?}・つまみ {pinched}・{:?}", m.branch_points, m.stats);
            let s = &m.stats;
            assert_eq!(s.failed(), 0, "{src} {n}: {s:?}");
            assert!(s.holes > 0, "{src} {n}");
            assert_eq!(comps.len(), 1, "{src} {n}: {comps:?}");
            assert_eq!((comps[0].chi, comps[0].boundaries, pinched), (chi, b, 0), "{src} {n}");
            assert_eq!(m.branch_points.len(), points.len(), "{src} {n}: {:?}", m.branch_points);
            for p in &points {
                assert!(m.branch_points.iter().any(|q| (q - p).norm() < 1e-6), "{src} {n}: {p}");
            }
        }
    }
}

/// 時間（1 辺 128 で 200 ms 以内。根を求める所から。ネイティブの release、5 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn equation_riemann_mesh_time() {
    for c in [w_squared_case(), w_cubed_case()] {
        let ms = (0..5)
            .map(|_| {
                let t = Instant::now();
                let a = algebraic(c.src);
                drop(riemann_mesh(&a, DOM, 128, true).unwrap());
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        eprintln!("{}: {ms:.1} ms", c.name);
        assert!(ms < 200.0, "{}: {ms} ms", c.name);
    }
}

/// plot を通して: ⚙ を付けると 2 つの複素数の点の方程式として読み（D5）、切れば今の描き方（像集合）
#[test]
fn plot_reads_the_equation_as_a_riemann_surface() {
    let src = "⦃(z,w)∣w^2=z^3-1⦄";
    let off = draw(src, 3, 0, 0, 64, &[]);
    assert_eq!(off.riemann_available(), 3);
    assert!(off.riemann_info().is_empty());
    assert!(!off.kind().contains("リーマン面"), "{}", off.kind());
    let on = draw(src, 3, 0, FLAG_RIEMANN, 64, &[]);
    assert!(on.kind().contains("リーマン面（2 枚）"), "{}", on.kind());
    let info = on.riemann_info();
    assert_eq!(&info[..6], &[2.0, 0.0, 0.0, 0.0, 0.0, 3.0], "{info:?}");
    // 高さは Re w（色分けを選んでいなくても）
    for p in on.positions().chunks_exact(3) {
        let z = C::new(p[0] as f64, p[1] as f64);
        let w = (z * z * z - 1.0).sqrt();
        assert!((p[2] as f64 - w.re).abs() < 1e-3 || (p[2] as f64 + w.re).abs() < 1e-3, "{p:?}");
    }
    // 色分けの高さ（|w|）を選んでいればそのとおり
    let abs = draw(src, 3, 1, FLAG_RIEMANN, 32, &[]);
    for p in abs.positions().chunks_exact(3) {
        let z = C::new(p[0] as f64, p[1] as f64);
        assert!((p[2] as f64 - (z * z * z - 1.0).sqrt().norm()).abs() < 1e-3, "{p:?}");
    }
    // 4 次元: 点の名前 w は 4 つ目の座標 w（断面の値）ではなく方程式の変数。4 つ目の座標に Im w が入り、(z, w) の面で 90° 回すと高さが ±Im w
    let mut r4 = draw(src, 4, 0, FLAG_RIEMANN, 32, &[]);
    assert!(r4.kind().contains("リーマン面（2 枚）"), "{}", r4.kind());
    let shape = r4.take_shape().expect("形");
    let mut rot = [0.0; 10];
    rot[7] = std::f64::consts::FRAC_PI_2;
    let turned = shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &rot, &[0.0; 5], 0.0).unwrap();
    for p in turned.positions().chunks_exact(3) {
        let z = C::new(p[0] as f64, p[1] as f64);
        let w = (z * z * z - 1.0).sqrt();
        assert!((p[2].abs() as f64 - w.im.abs()).abs() < 1e-3, "{p:?}");
    }
    // 複素数のスライダーの値で分岐点が動く
    let r = draw("⦃(z,w)∣w^2=(z-1)(z-c)⦄", 3, 0, FLAG_RIEMANN, 64, &[("c", -1.0, 0.5)]);
    let info = r.riemann_info();
    let bp: Vec<C> = info[6..].chunks_exact(2).map(|p| C::new(p[0], p[1])).collect();
    assert!(bp.iter().any(|b| (b - C::new(-1.0, 0.5)).norm() < 1e-6), "{bp:?}");
    // 方程式にならない行は ⚙ を出さない（多項式でない・1 次・不等式・名前 3 つ）
    for src in ["⦃(z,w)∣sqrt(w)=z⦄", "⦃(z,w)∣2w=z^2⦄", "⦃(x,y)∣x^2+y^2<1⦄", "⦃(x,y,z)∣x=y⦄"] {
        let r = draw(src, 3, 0, FLAG_RIEMANN, 32, &[]);
        assert_eq!(r.riemann_available(), 0, "{src}");
        assert!(!r.kind().contains("リーマン面"), "{src}: {}", r.kind());
    }
}
