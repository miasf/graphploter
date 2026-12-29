//! 集合の境界の物差し（文書 11 の BD0）。答えの表を先にテストにする。
//! 今通る行は普通のテスト。通らない行は `#[ignore = "BD2"]` のように、通すステップの名前を付ける。
//! 通らない行の一覧: `cargo test --release --test set_boundary -- --ignored`

use graph_core::boundary::{Cand, EdgeKind, Node, Place, SetScene, Triple};
use graph_core::eval::Params;
use graph_core::mesh::Domain;
use graph_core::{definitions, plot, MeshResult};
use std::f64::consts::PI;

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];

/// 画面と同じ入口（`sets_and_slices.rs` の `draw` と同じ引数）。表示範囲は ±3
fn draw(src: &str, defs: &str, flat: bool) -> MeshResult {
    definitions(defs);
    plot(src, &DOM, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 線の長さ。`take_outline`・`take_outline_dashed` は (x, y, z) の 3 つ組を並べ、NaN の組で折れ線を区切る
fn length(segs: &[f32]) -> f64 {
    let mut total = 0.0;
    let mut prev: Option<[f64; 3]> = None;
    for c in segs.chunks_exact(3) {
        if !c.iter().all(|v| v.is_finite()) {
            prev = None;
            continue;
        }
        let p = [c[0] as f64, c[1] as f64, c[2] as f64];
        if let Some(q) = prev {
            total += ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        }
        prev = Some(p);
    }
    total
}

/// 三角形の面積の和
fn area(m: &MeshResult) -> f64 {
    let (pos, idx) = (m.positions(), m.indices());
    let p = |i: u32| {
        let i = i as usize * 3;
        [pos[i] as f64, pos[i + 1] as f64, pos[i + 2] as f64]
    };
    idx.chunks_exact(3)
        .map(|t| {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
        })
        .sum()
}

// ---------------------------------------------------------------- 1. 2D の線の表

/// 表の 1 行。長さは ±1 %（0 のときは 1e-3 まで）、丸の位置は ±1e-3
struct Row2d {
    src: &'static str,
    defs: &'static str,
    solid: f64,
    dashed: f64,
    holes: Vec<[f64; 2]>,
    marks: Vec<[f64; 2]>,
    /// |x| < 0.01・|y| < 0.9 に線の点が無いこと（左半分だけ開いた円板の x = 0 の偽の線）
    no_line_on_x0: bool,
}

fn row(src: &'static str, defs: &'static str, solid: f64, dashed: f64) -> Row2d {
    Row2d { src, defs, solid, dashed, holes: vec![], marks: vec![], no_line_on_x0: false }
}

fn near_len(got: f64, want: f64) -> bool {
    (got - want).abs() <= 0.01 * want + 1e-3
}

fn has_point(pts: &[f32], q: [f64; 2]) -> bool {
    pts.chunks_exact(3).any(|p| (p[0] as f64 - q[0]).abs() < 1e-3 && (p[1] as f64 - q[1]).abs() < 1e-3)
}

fn check(r: &Row2d) {
    let mut m = draw(r.src, r.defs, true);
    let (solid, dashed) = (m.take_outline(), m.take_outline_dashed());
    let (holes, marks) = (m.take_holes(), m.take_marks());
    let (s, d) = (length(&solid), length(&dashed));
    assert!(near_len(s, r.solid), "{}: 実線 {s}（正解 {}）", r.src, r.solid);
    assert!(near_len(d, r.dashed), "{}: 破線 {d}（正解 {}）", r.src, r.dashed);
    assert_eq!(holes.len() / 3, r.holes.len(), "{}: 白丸 {holes:?}", r.src);
    assert_eq!(marks.len() / 3, r.marks.len(), "{}: 黒丸 {marks:?}", r.src);
    for q in &r.holes {
        assert!(has_point(&holes, *q), "{}: 白丸 {q:?} が無い: {holes:?}", r.src);
    }
    for q in &r.marks {
        assert!(has_point(&marks, *q), "{}: 黒丸 {q:?} が無い: {marks:?}", r.src);
    }
    if r.no_line_on_x0 {
        let bad = solid.chunks_exact(3).chain(dashed.chunks_exact(3)).any(|p| p[0].is_finite() && (p[0] as f64).abs() < 0.01 && (p[1] as f64).abs() < 0.9);
        assert!(!bad, "{}: x = 0 の上に偽の線がある", r.src);
    }
}

macro_rules! rows {
    ($($(#[$a:meta])* $name:ident => $row:expr;)*) => {
        $( $(#[$a])* #[test] fn $name() { check(&$row) } )*
    };
}

const RING_DEFS: &str = "A = ⦃(x,y)∣x^2+y^2<=4⦄\nB = ⦃(x,y)∣x^2+y^2<=1⦄";

/// 曲線 y = √x（0 ≤ x ≤ 3）の長さ
fn sqrt_arc() -> f64 {
    let t = 3f64.sqrt();
    t / 2.0 * 13f64.sqrt() + (2.0 * t).asinh() / 4.0
}

/// 双曲線 y = 1/x の、表示範囲（|y| ≤ 3）の中の長さ（2 つの枝）
fn hyperbola_arc() -> f64 {
    let (a, b, n) = (1.0 / 3.0, 3.0, 200_000);
    let h = (b - a) / n as f64;
    let one: f64 = (0..n).map(|i| (1.0 + (a + (i as f64 + 0.5) * h).powi(-4)).sqrt() * h).sum();
    2.0 * one
}

rows! {
    // 今の動きで正しい行
    open_disk_is_dashed => row("x^2+y^2<1", "", 0.0, 2.0 * PI);
    closed_disk_is_solid => row("x^2+y^2<=1", "", 2.0 * PI, 0.0);
    annulus_inequalities => row("1<x^2+y^2<=4", "", 4.0 * PI, 2.0 * PI);
    thin_circle_is_solid => row("(x^2+y^2-1)^2<=0", "", 2.0 * PI, 0.0);
    open_union_is_dashed => row("x^2+y^2<1∨x^2+y^2>1", "", 0.0, 2.0 * PI);
    hyperbola_and_pole => row("y<=1/x", "", hyperbola_arc(), 6.0);

    // 集合の書き方・名前の集合は、今は像集合の道で線が無い
    open_disk_set_builder => row("⦃(x,y)∣x^2+y^2<1⦄", "", 0.0, 2.0 * PI);
    closed_disk_set_builder => row("⦃(x,y)∣x^2+y^2<=1⦄", "", 2.0 * PI, 0.0);
    annulus_set_builder => row("⦃(x,y)∣1<x^2+y^2<=4⦄", "", 4.0 * PI, 2.0 * PI);
    annulus_difference => row("A∖B", RING_DEFS, 4.0 * PI, 2.0 * PI);
    annulus_membership => row("(x,y)∈A∖B", RING_DEFS, 4.0 * PI, 2.0 * PI);
    // 角を除いた正方形・原点を除いた円板
    square_minus_corner_set => Row2d { holes: vec![[0.0, 0.0]], ..row("⦃(x,y)∣0<=x<=1,0<=y<=1⦄∖⦃(0,0)⦄", "", 4.0, 0.0) };
    square_minus_corner_neq => Row2d { holes: vec![[0.0, 0.0]], ..row("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", 4.0, 0.0) };
    punctured_disk_boundary => Row2d { holes: vec![[0.0, 0.0]], ..row("0<x^2+y^2<=1", "", 2.0 * PI, 0.0) };
    // 境界でない零点・混ざった不等号・かたまりの継ぎ目
    square_everywhere_has_no_boundary => row("y^2>=0", "", 0.0, 0.0);
    half_open_disk => Row2d { no_line_on_x0: true, ..row("(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)", "", PI, PI) };
    union_of_closed_and_open_disks => Row2d { marks: vec![[0.5, 3f64.sqrt() / 2.0], [0.5, -(3f64.sqrt()) / 2.0]], ..row("x^2+y^2<1∨(x-1)^2+y^2<=1", "", 4.0 * PI / 3.0, 4.0 * PI / 3.0) };
    neq_cut_line => row("x≠0", "", 0.0, 6.0);
    sqrt_domain_edge => row("y<=sqrt(x)", "", sqrt_arc() + 3.0, 0.0);
}

/// `0<=x<=1,mod(floor(3x),3)≠1`: `≠` を捨てず、帯 [0,1/3) と [2/3,1] だけを塗る（面積 6 × 2/3 = 4）
#[test]
fn stripes_with_neq_fill_two_thirds() {
    let m = draw("0<=x<=1,mod(floor(3x),3)≠1", "", true);
    let a = area(&m);
    assert!((a - 4.0).abs() < 0.04, "面積 {a}（正解 4）");
}

/// `y >= sqrt(x)`: 定義域の縁 x = 0 と曲線 y = √x の角（原点）は集合に入るので、白丸も黒丸も付けない。
/// 縁の上の種類の変わり目が、零点の幅の分だけ原点の下（y = −10⁻⁶ ほど）にずれて、範囲が正方形でないときに偽の白丸になっていた
#[test]
fn sqrt_corner_has_no_marks_in_any_view() {
    definitions("");
    for dom in [[-1.0, 1.0, -0.8, 0.8, -1.0, 1.0], [-4.6, 4.6, -3.68, 3.68, -4.6, 4.6], [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], [-1.5, 1.5, -1.2, 1.2, -1.5, 1.5], [-2.0, 3.0, -0.5, 1.7, -1.0, 1.0]] {
        for res in [24u32, 40, 80, 150] {
            let mut m = plot("y >= sqrt(x)", &dom, 40, res, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
                .unwrap_or_else(|_| panic!("{dom:?} {res}"));
            assert!(m.take_holes().is_empty() && m.take_marks().is_empty(), "{dom:?} {res}");
            assert!(length(&m.take_outline()) > 0.5, "{dom:?} {res}: 実線");
        }
    }
}

/// 折れ線の長さの測り方（NaN で区切る）の確かめ
#[test]
fn length_of_polylines_is_summed() {
    let n = f32::NAN;
    assert!((length(&[0.0, 0.0, 0.0, 3.0, 4.0, 0.0, n, n, n, 1.0, 1.0, 0.0, 1.0, 2.0, 0.0]) - 6.0).abs() < 1e-9);
}

// ---------------------------------------------------------------- 2. 点ごとの型の表

/// 点の型の表: (集合の式, 点, 法線, 期待する (V(p−δn), V(p), V(p+δn)) の文字列)。
/// 法線は、候補の線に垂直な単位ベクトル（円は外向き）。候補は、点の上で 0 になる原子（全部の原子で同じ型になること）
const TABLE_TYPES: &[(&str, [f64; 2], [f64; 2], &str)] = &[
    ("x^2+y^2<=1", [1.0, 0.0], [1.0, 0.0], "(1,1,0)"),
    ("x^2+y^2<1", [1.0, 0.0], [1.0, 0.0], "(1,0,0)"),
    ("y^2>=0", [1.0, 0.0], [0.0, 1.0], "(1,1,1)"),
    ("(x^2+y^2-1)^2<=0", [1.0, 0.0], [1.0, 0.0], "(0,1,0)"),
    ("x≠0", [0.0, 1.0], [1.0, 0.0], "(1,0,1)"),
];

/// 2.2 の演算の表: (名前, 入力, 演算, 期待)。演算は closure・interior・boundary・exterior
const TABLE_OPS:&[(&str, &str, &str, &str)] = &[
    ("閉じた円板の円", "(1,1,0)", "boundary", "(0,1,0)"),
    ("円の境界の境界", "(0,1,0)", "boundary", "(0,1,0)"),
    ("円の境界の内部", "(0,1,0)", "interior", "(0,0,0)"),
    ("閉じた円板の内部", "(1,1,0)", "interior", "(1,0,0)"),
    ("開いた円板の閉包", "(1,0,0)", "closure", "(1,1,0)"),
    ("はみ出した線分の内部", "(0,1,0)", "interior", "(0,0,0)"),
    ("はみ出した線分の内部の閉包", "(0,0,0)", "closure", "(0,0,0)"),
    ("切れ目の境界", "(1,0,1)", "boundary", "(0,1,0)"),
    ("境界でない点の境界", "(1,1,1)", "boundary", "(0,0,0)"),
    ("閉じた円板の外部", "(1,1,0)", "exterior", "(0,0,1)"),
];

fn triple(s: &str) -> [bool; 3] {
    let v: Vec<bool> = s.trim_matches(|c| c == '(' || c == ')').split(',').map(|t| t.trim() == "1").collect();
    assert_eq!(v.len(), 3, "{s}");
    [v[0], v[1], v[2]]
}

/// 2.2 の表の規則を、そのままタプルの上で書いた参照実装（表のデータの自己検査用。BD1 の `Triple` と比べる）
fn apply(op: &str, [a, b, c]: [bool; 3]) -> [bool; 3] {
    match op {
        "closure" => [a, a || b || c, c],
        "interior" => [a, a && b && c, c],
        "boundary" => [false, (a || b || c) && !(a && b && c), false],
        "exterior" => [!a, !a && !b && !c, !c],
        _ => panic!("{op}"),
    }
}

#[test]
fn type_tables_are_consistent() {
    for (_, _, _, t) in TABLE_TYPES {
        triple(t);
    }
    for (name, input, op, want) in TABLE_OPS {
        assert_eq!(apply(op, triple(input)), triple(want), "{name}");
    }
    // ∂∂V = ∂V・(∂V)° = ∅ は、どの 3 つ組でも成り立つ
    for bits in 0..8u8 {
        let t = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
        let b = apply("boundary", t);
        assert_eq!(apply("boundary", b), b);
        assert_eq!(apply("interior", b), [false; 3]);
    }
}

// ---- BD1: 所属の式と点の型（`graph_core::boundary` を直接呼ぶ）

/// 2.4 の δ（表示範囲 ±3 の対角線の 10⁻⁴ 倍）
const DELTA: f64 = 1e-4 * 6.0 * std::f64::consts::SQRT_2;

fn view() -> Domain {
    Domain { lo: [-3.0; 3], hi: [3.0; 3] }
}

fn scene_in(src: &str, coords: &[&str]) -> SetScene {
    let f = graph_core::parser::parse_formula(src, &[]).unwrap_or_else(|e| panic!("{src}: {e}"));
    let coords: Vec<String> = coords.iter().map(|c| c.to_string()).collect();
    let mut s = SetScene::from_formula(&f, &coords, &Params::new(), &|_| None).unwrap_or_else(|e| panic!("{src}: {e}"));
    s.set_view(&view());
    s
}

/// 2D の集合（座標 x, y）
fn scene(src: &str) -> SetScene {
    scene_in(src, &["x", "y"])
}

fn bits(t: Triple) -> [bool; 3] {
    [t.minus, t.on, t.plus]
}

/// 根を入れ替えた集合（`∂V` などの記法は BD3 なので、木を直接作る）
fn with_root(s: &SetScene, f: impl Fn(Box<Node>) -> Node) -> SetScene {
    let mut t = s.clone();
    t.root = f(Box::new(s.root.clone()));
    t
}

/// 候補の上の点ごとの型。候補は点の上で 0 になる原子で、0 になる原子が複数あれば、どれを候補にしても同じ型になること
fn types_on(s: &SetScene, pts: &[([f64; 3], [f64; 3])]) -> Vec<Triple> {
    pts.iter()
        .map(|&(p, n)| {
            let zero = s.atoms_zero_at(p);
            assert!(!zero.is_empty(), "{p:?} で 0 になる原子が無い");
            let ts: Vec<Triple> = zero.iter().map(|&k| s.triples(Cand::Zero(k), &[p], &[n], DELTA)[0]).collect();
            assert!(ts.iter().all(|t| *t == ts[0]), "{p:?}: 候補の原子で型が違う {ts:?}");
            ts[0]
        })
        .collect()
}

/// 円 r の上の 64 点（法線は外向き）
fn circle(r: f64) -> Vec<([f64; 3], [f64; 3])> {
    (0..64)
        .map(|i| {
            let t = std::f64::consts::TAU * (i as f64 + 0.5) / 64.0;
            ([r * t.cos(), r * t.sin(), 0.0], [t.cos(), t.sin(), 0.0])
        })
        .collect()
}

#[test]
fn point_types_table() {
    for (src, p, n, want) in TABLE_TYPES {
        let s = scene(src);
        let t = types_on(&s, &[([p[0], p[1], 0.0], [n[0], n[1], 0.0])])[0];
        assert_eq!(bits(t), triple(want), "{src} の {p:?}: {t}");
    }
}

#[test]
fn triple_operations_table() {
    let of = |b: [bool; 3]| Triple { minus: b[0], on: b[1], plus: b[2] };
    for (name, input, op, want) in TABLE_OPS {
        let t = of(triple(input));
        let got = match *op {
            "closure" => t.closure(),
            "interior" => t.interior(),
            "boundary" => t.boundary(),
            "exterior" => t.exterior(),
            _ => panic!("{op}"),
        };
        assert_eq!(bits(got), triple(want), "{name}");
    }
    // 8 通り全部で、参照実装と同じ。型の名前も 2.2 の表のとおり
    for b in 0..8u8 {
        let x = [b & 1 != 0, b & 2 != 0, b & 4 != 0];
        let t = of(x);
        for op in ["closure", "interior", "boundary", "exterior"] {
            let got = match op {
                "closure" => t.closure(),
                "interior" => t.interior(),
                "boundary" => t.boundary(),
                _ => t.exterior(),
            };
            assert_eq!(bits(got), apply(op, x), "{op} {t}");
        }
        let want = match x {
            [a, true, c] if a != c => EdgeKind::Closed,
            [a, false, c] if a != c => EdgeKind::Open,
            [true, false, true] => EdgeKind::Crack,
            [false, true, false] => EdgeKind::Thin,
            _ => EdgeKind::None,
        };
        assert_eq!(t.kind(), want, "{t}");
    }
}

/// 2.2 の確かめ: ∂∂V = ∂V・(∂V)° = ∅・V̄ ∖ V° = ∂V が、候補の上の 64 点ずつで成り立つ。木の評価が参照実装と同じ
fn check_operations(src: &str, pts: &[([f64; 3], [f64; 3])]) -> Vec<Triple> {
    let v = scene(src);
    let types = |s: &SetScene| types_on(s, pts);
    let base = types(&v);
    let b = types(&with_root(&v, Node::Boundary));
    let bb = types(&with_root(&v, |n| Node::Boundary(Box::new(Node::Boundary(n)))));
    let ib = types(&with_root(&v, |n| Node::Interior(Box::new(Node::Boundary(n)))));
    let diff = types(&with_root(&v, |n| Node::And(vec![Node::Closure(n.clone()), Node::Not(Box::new(Node::Interior(n)))])));
    for (k, t) in base.iter().enumerate() {
        let x = bits(*t);
        assert_eq!(bits(b[k]), apply("boundary", x), "{src} の {:?}: ∂V", pts[k].0);
        assert_eq!(bb[k], b[k], "{src} の {:?}: ∂∂V = ∂V", pts[k].0);
        assert_eq!(bits(ib[k]), [false; 3], "{src} の {:?}: (∂V)° = ∅", pts[k].0);
        assert_eq!(diff[k], b[k], "{src} の {:?}: V̄ ∖ V° = ∂V", pts[k].0);
    }
    base
}

#[test]
fn operations_on_candidates() {
    // 閉じた円板: 円の上は (1,1,0)
    let disk = check_operations("x^2+y^2<=1", &circle(1.0));
    assert!(disk.iter().all(|t| bits(*t) == [true, true, false]), "{disk:?}");
    // 円環: 内の円は (0,1,1)、外の円は (1,1,0)
    let inner = check_operations("1<=x^2+y^2<=4", &circle(1.0));
    assert!(inner.iter().all(|t| bits(*t) == [false, true, true]), "{inner:?}");
    let outer = check_operations("1<=x^2+y^2<=4", &circle(2.0));
    assert!(outer.iter().all(|t| bits(*t) == [true, true, false]), "{outer:?}");
    // 線分付きの円板: 線分の上は薄い部分 (0,1,0)。V° の閉包で消え、円の上は残る
    let src = "x^2+y^2<=1∨(y=0∧1<=x∧x<=2)";
    let segment: Vec<_> = (0..64).map(|i| ([1.0 + (i as f64 + 0.5) / 64.0, 0.0, 0.0], [0.0, 1.0, 0.0])).collect();
    let on_segment = check_operations(src, &segment);
    assert!(on_segment.iter().all(|t| t.kind() == EdgeKind::Thin), "{on_segment:?}");
    let on_circle = check_operations(src, &circle(1.0));
    assert!(on_circle.iter().all(|t| bits(*t) == [true, true, false]), "{on_circle:?}");
    let v = scene(src);
    let ci = with_root(&v, |n| Node::Closure(Box::new(Node::Interior(n))));
    assert!(types_on(&ci, &segment).iter().all(|t| bits(*t) == [false; 3]), "V° の閉包に線分が残る");
    assert!(types_on(&ci, &circle(1.0)).iter().all(|t| bits(*t) == [true, true, false]), "V° の閉包の円");
}

/// 同じ線を共有する原子: 点の上では、候補でない原子も「ちょうど 0」
#[test]
fn shared_lines() {
    let line = |x: f64| -> Vec<_> { (0..32).map(|i| ([x, -3.0 + 6.0 * (i as f64 + 0.5) / 32.0, 0.0], [1.0, 0.0, 0.0])).collect() };
    let s = scene("abs(x)<=2∧x<=2");
    assert_eq!(s.atoms.len(), 2);
    for t in types_on(&s, &line(2.0)) {
        assert_eq!(bits(t), [true, true, false], "abs(x)<=2∧x<=2 の x = 2: {t}");
    }
    // x ≥ 0 は x ≤ 0 と同じ原子の、向きが逆の条件
    let s = scene("x<=0∨x>=0");
    assert_eq!(s.atoms.len(), 1);
    for t in types_on(&s, &line(0.0)) {
        assert_eq!(bits(t), [true, true, true], "x<=0∨x>=0 の x = 0: {t}");
    }
}

/// 薄い輪（厚さ 10⁻⁴）は、δ を縮めて調べ直すので「内部の無い線」にならない
#[test]
fn thin_ring_is_not_a_thin_part() {
    let s = scene("1<=x^2+y^2<=1.0001");
    for t in types_on(&s, &circle(1.0)) {
        assert_eq!(bits(t), [false, true, true], "内の円: {t}");
    }
    for t in types_on(&s, &circle(1.0001f64.sqrt())) {
        assert_eq!(bits(t), [true, true, false], "外の円: {t}");
    }
    // 補集合（薄い切れ目）も、調べ直して含まない縁になる
    let s = scene("x^2+y^2<1∨x^2+y^2>1.0001");
    for t in types_on(&s, &circle(1.0)) {
        assert_eq!(bits(t), [true, false, false], "補集合の内の円: {t}");
    }
}

/// 定義されない点（極・定義域の縁）。候補は原子の零点ではないので、点の上も原子の値をそのまま使う
#[test]
fn undefined_points() {
    let s = scene("y<=1/x");
    let t = s.triples(Cand::Jump(0), &[[0.0, 1.0, 0.0]], &[[1.0, 0.0, 0.0]], DELTA)[0];
    assert_eq!(bits(t), [false, false, true], "y<=1/x の (0,1): {t}");
    let s = scene("y<=sqrt(x)");
    let t = s.triples(Cand::Jump(0), &[[0.0, -1.0, 0.0]], &[[1.0, 0.0, 0.0]], DELTA)[0];
    assert_eq!(bits(t), [false, true, true], "y<=sqrt(x) の (0,-1): {t}");
}

/// 原子 8 個・点 4,096 個の型が 2 ms 以内（リリースのビルド。7 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn triples_are_fast() {
    let s = scene("x^2+y^2<=4∧x<=1.9∧-1.9<=x∧y<=1.9∧-1.9<=y∧x+y<=2.7∧y-x<=2.7∧x^2-y^2<=3");
    assert_eq!(s.atoms.len(), 8);
    let n = 4096;
    let (pts, normals): (Vec<[f64; 3]>, Vec<[f64; 3]>) = (0..n)
        .map(|i| {
            let t = std::f64::consts::TAU * (i as f64 + 0.5) / n as f64;
            ([2.0 * t.cos(), 2.0 * t.sin(), 0.0], [t.cos(), t.sin(), 0.0])
        })
        .unzip();
    let mut best = f64::INFINITY;
    for _ in 0..7 {
        let start = std::time::Instant::now();
        let ts = s.triples(Cand::Zero(0), &pts, &normals, DELTA);
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
        assert_eq!(ts.len(), n);
    }
    assert!(best < 2.0, "{best:.2} ms");
}

/// 塗る所の式（∂ → 空、閉包・内部 → 中身、外部 → 補集合）は、候補の上に無い点で `member` と同じ
#[test]
fn fill_clauses_match_member() {
    let pts: Vec<[f64; 3]> = (0..41 * 41).map(|k| [-3.0 + 0.15 * (k % 41) as f64 + 0.013, -3.0 + 0.15 * (k / 41) as f64 + 0.007, 0.0]).collect();
    for src in ["x^2+y^2<=1", "1<x^2+y^2<=4", "x^2+y^2<=1∨(y=0∧1<=x∧x<=2)", "x≠0∧y<x", "abs(x)<=2∧x<=2"] {
        let v = scene(src);
        let roots: Vec<(&str, SetScene)> = vec![
            ("V", v.clone()),
            ("∂V", with_root(&v, Node::Boundary)),
            ("V̄", with_root(&v, Node::Closure)),
            ("V°", with_root(&v, Node::Interior)),
            ("ext V", with_root(&v, Node::Exterior)),
            ("Vᶜ", with_root(&v, Node::Not)),
            ("V̄ ∖ V°", with_root(&v, |n| Node::And(vec![Node::Closure(n.clone()), Node::Not(Box::new(Node::Interior(n)))]))),
            ("V ∪ ext V", with_root(&v, |n| Node::Or(vec![(*n).clone(), Node::Exterior(n)]))),
        ];
        for (name, s) in roots {
            let mut fill = s.clone();
            fill.root = Node::Dnf(s.fill_clauses().unwrap_or_else(|e| panic!("{src} の {name}: {e}")));
            assert_eq!(s.member(&pts), fill.member(&pts), "{src} の {name}");
        }
    }
}

/// 内点・境界点・外点（2.3。特別な点は中心とまわり 16 方向）
#[test]
fn places_of_points() {
    let place = |src: &str, p: [f64; 2]| scene(src).place([p[0], p[1], 0.0], DELTA);
    // 原点を除いた円板: 原点は境界点で、V に入らない（白丸）
    let s = scene("0<x^2+y^2<=1");
    let o = s.point_type([0.0; 3], &s.atoms_zero_at([0.0; 3]), &[], DELTA);
    assert!(!o.center && o.ring.iter().all(|&b| b), "{o:?}");
    assert_eq!(o.place(), Place::Boundary);
    assert_eq!(place("0<x^2+y^2<=1", [0.0, 0.0]), Place::Boundary);
    assert_eq!(place("0<x^2+y^2<=1", [0.5, 0.0]), Place::Interior);
    assert_eq!(place("0<x^2+y^2<=1", [1.0, 0.0]), Place::Boundary);
    assert_eq!(place("0<x^2+y^2<=1", [2.0, 0.0]), Place::Exterior);
    // 角を除いた正方形
    let sq = "0<=x∧x<=1∧0<=y∧y<=1∧x^2+y^2≠0";
    assert_eq!(place(sq, [0.0, 0.0]), Place::Boundary);
    assert_eq!(place(sq, [0.5, 0.5]), Place::Interior);
    assert_eq!(place(sq, [1.0, 1.0]), Place::Boundary);
    assert_eq!(place(sq, [0.5, 0.0]), Place::Boundary);
    // 境界でない零点・切れ目・薄い部分
    assert_eq!(place("y^2>=0", [1.0, 0.0]), Place::Interior);
    assert_eq!(place("x<=0∨x>=0", [0.0, 1.0]), Place::Interior);
    assert_eq!(place("x≠0", [0.0, 1.0]), Place::Boundary);
    assert_eq!(place("(x^2+y^2-1)^2<=0", [1.0, 0.0]), Place::Boundary);
    assert_eq!(place("(x^2+y^2-1)^2<=0", [0.5, 0.0]), Place::Exterior);
    // 線の型から: (1,1,1) は内点、(0,0,0) は外点、ほかは境界点
    assert_eq!(Triple { minus: true, on: true, plus: true }.place(), Place::Interior);
    assert_eq!(Triple { minus: false, on: false, plus: false }.place(), Place::Exterior);
    assert_eq!(Triple { minus: true, on: false, plus: true }.place(), Place::Boundary);
    // 入れ子: ∂V の上の点は ∂V の境界点、V° の閉包は線分を含まない
    let v = scene("x^2+y^2<=1∨(y=0∧1<=x∧x<=2)");
    assert_eq!(with_root(&v, Node::Boundary).place([1.5, 0.0, 0.0], DELTA), Place::Boundary);
    assert_eq!(with_root(&v, |n| Node::Closure(Box::new(Node::Interior(n)))).place([1.5, 0.0, 0.0], DELTA), Place::Exterior);
    assert_eq!(with_root(&v, Node::Interior).place([0.0, 0.0, 0.0], DELTA), Place::Interior);
}

/// 等式のある集合は、その面の中で考える（2.6。BD1 では形だけ）
#[test]
fn relative_edges_of_surfaces() {
    let xyz = ["x", "y", "z"];
    // 平らな円板: 縁の円の上は (1,1,0)。法線が面から外れていても、面に沿わせる
    let s = scene_in("z=0∧x^2+y^2<=1", &xyz);
    assert_eq!(s.relative.len(), 1);
    let n = [1.0 / 1.25f64.sqrt(), 0.0, 0.5 / 1.25f64.sqrt()];
    let t = types_on(&s, &[([1.0, 0.0, 0.0], n), ([0.6, 0.8, 0.0], [0.6, 0.8, 0.0])]);
    assert!(t.iter().all(|t| bits(*t) == [true, true, false]), "{t:?}");
    assert_eq!(s.place([0.0, 0.0, 0.0], DELTA), Place::Interior);
    assert_eq!(s.place([1.0, 0.0, 0.0], DELTA), Place::Boundary);
    // 半球面: 赤道の上は (0,1,1)（ずらした点を球面の上へ寄せる）。北極は面の中の内点
    let s = scene_in("x^2+y^2+z^2=1∧z>=0", &xyz);
    assert_eq!(s.relative.len(), 1);
    let t = types_on(&s, &[([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), ([0.0, -1.0, 0.0], [0.0, 0.0, 1.0])]);
    assert!(t.iter().all(|t| bits(*t) == [false, true, true]), "{t:?}");
    assert_eq!(s.place([0.0, 0.0, 1.0], DELTA), Place::Interior);
    assert_eq!(s.place([0.0, 1.0, 0.0], DELTA), Place::Boundary);
}

// ---------------------------------------------------------------- 3. 3D の表

fn solid(src: &str) -> MeshResult {
    draw(src, "", false)
}

#[test]
fn ball_surface_area() {
    let a = area(&solid("x^2+y^2+z^2<=4"));
    assert!((a - 16.0 * PI).abs() < 0.01 * 16.0 * PI, "{a}");
}

#[test]
fn thin_sphere_is_drawn() {
    let a = area(&solid("(x^2+y^2+z^2-1)^2<=0"));
    assert!((a - 4.0 * PI).abs() < 0.01 * 4.0 * PI, "{a}");
}

#[test]
fn shell_surface_area() {
    let a = area(&solid("1<=x^2+y^2+z^2<=4"));
    assert!((a - 20.0 * PI).abs() < 0.01 * 20.0 * PI, "{a}");
}

#[test]
fn whole_space_has_no_faces() {
    let m = solid("z^2>=0");
    assert_eq!(m.indices().len(), 0, "三角形 {} 枚", m.indices().len() / 3);
}

#[test]
fn sqrt_domain_edge_wall_in_3d() {
    let m = solid("z<=sqrt(x)");
    let n = m.positions().chunks_exact(3).filter(|p| (p[0] as f64).abs() < 0.05 && (p[2] as f64) < -0.5).count();
    assert!(n > 0, "x = 0 の壁の頂点が無い");
    // 壁は z ≤ 0 だけ（z > 0 の x = 0 は境界でない。z = √x の面は x = 0 の近くで z < 0.25）
    let up = m.positions().chunks_exact(3).filter(|p| (p[0] as f64).abs() < 1e-3 && (p[2] as f64) > 0.3).count();
    assert_eq!(up, 0, "z > 0 にも壁がある");
}

// ---------------------------------------------------------------- 4. 積分の表（BD5・BD6）

/// 境界の上の積分の式の組み立て。`set` は集合の式、`mark`・`body` は `@intset` の印と中身
fn boundary_integral(vars: &str, set: &str, mark: &str, body: &str) -> String {
    format!("@intset(({vars}), ({vars})∈∂{set}; {mark})({body})")
}

fn disk() -> &'static str {
    "⦃(x,y)∣x^2+y^2<=1⦄"
}

fn integral_rows() -> Vec<(String, f64, f64)> {
    let f2 = "(-y,x)";
    let v = "{vec}";
    let mut t = vec![
        (boundary_integral("x,y", disk(), v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣x^2+y^2<1⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", v, f2), 6.0 * PI, 1e-7),
        (boundary_integral("x,y", "(⦃(x,y)∣x^2+y^2<=4⦄∖⦃(x,y)∣x^2+y^2<=1⦄)", v, f2), 6.0 * PI, 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣0<=x<=1,0<=y<=1⦄", v, f2), 2.0, 1e-10),
        (boundary_integral("x,y", "⦃(x,y)∣abs(x)+abs(y)<=1⦄", v, f2), 4.0, 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣abs(x)+abs(y)<=1⦄", "{d_s}", "1"), 4.0 * 2f64.sqrt(), 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣x^2+y^2<=1∧y^2>=0⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", disk(), v, "(-y^3,x^3)"), 1.5 * PI, 1e-8),
    ];
    let f3 = "(x,y,z)";
    t.extend([
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2+z^2<=1⦄", v, f3), 4.0 * PI, 1e-7),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄", v, f3), 28.0 * PI, 1e-6),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣abs(x)<=1,abs(y)<=1,abs(z)<=1⦄", v, f3), 24.0, 1e-8),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2<=1,0<=z<=1⦄", v, f3), 3.0 * PI, 1e-7),
    ]);
    t
}

#[test]
fn boundary_integrals_of_regions() {
    let mut bad = vec![];
    for (src, want, tol) in integral_rows() {
        match graph_core::equation::eval_constant(&src) {
            Ok(v) if (v - want).abs() <= tol * want.abs().max(1.0) => {}
            r => bad.push(format!("{src} = {r:?}（正解 {want}、許し {tol}）")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn unbounded_region_boundary_is_an_error() {
    let src = boundary_integral("x,y", "⦃(x,y)∣y>=x^2⦄", "{vec}", "(-y,x)");
    let e = graph_core::equation::eval_constant(&src).expect_err("限りなく続く集合は誤り");
    assert!(e.contains("不等式で区切"), "{e}");
}

/// 定義 `defs`（集合の名前の行）を入れて値と注意（式の下の説明に足すもの）を返す
fn boundary_value(src: &str, defs: &str) -> (Result<f64, String>, Vec<String>) {
    let params = Params::new();
    let _installed = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    let v = graph_core::equation::eval_constant(src);
    (v, graph_core::expand::notes())
}

/// 円環の境界の部分ごとの値: 外の円 8π（反時計回り）・内の円 −2π（時計回り）。部分を直接作って確かめる
#[test]
fn annulus_boundary_pieces_have_their_own_values() {
    use graph_core::parser::{parse_formula, Formula};
    let coords = vec!["x".to_string(), "y".to_string()];
    for src in ["1<=x^2+y^2<=4", "1<x^2+y^2∧x^2+y^2<=4", "(x,y)∈A∖B"] {
        let defs = "A = ⦃(x,y)∣x^2+y^2<=4⦄\nB = ⦃(x,y)∣x^2+y^2<=1⦄";
        let params = Params::new();
        let _installed = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
        let f: Formula = parse_formula(src, &graph_core::expand::names()).expect("式");
        let mut scene = SetScene::from_formula(&f, &coords, &params, &graph_core::expand::set_def).expect("集合");
        let parts = graph_core::boundary::boundary_parts(&mut scene, &coords, &params).expect("境界");
        let mut values: Vec<f64> = parts
            .pieces
            .iter()
            .map(|p| p.nodes.iter().zip(&p.signs).map(|(n, s)| s * n.w * (-n.u[1] * n.frame[0][0] + n.u[0] * n.frame[0][1])).sum())
            .collect();
        values.sort_by(f64::total_cmp);
        assert_eq!(values.len(), 2, "{src}: 部分 {values:?}");
        assert!((values[0] + 2.0 * PI).abs() < 1e-9 && (values[1] - 8.0 * PI).abs() < 1e-9, "{src}: {values:?}");
        assert!(parts.pieces.iter().all(|p| !p.mixed), "{src}");
        // 連結成分: 外向き（正）1 つ・穴（負）1 つ
        let comps = parts.components();
        assert_eq!(comps.len(), 2, "{src}: {comps:?}");
        assert!(comps[0] > 0.0 && comps[1] < 0.0, "{src}: {comps:?}");
    }
}

/// 名前を付けた集合 A∖B（同じ円環）と、パラメータを使う集合
#[test]
fn boundary_integrals_of_named_sets_and_parameters() {
    let defs = "A = ⦃(x,y)∣x^2+y^2<=4⦄\nB = ⦃(x,y)∣x^2+y^2<=1⦄\nD = ⦃(x,y)∣x^2+y^2<=1⦄";
    for (set, want) in [("(A∖B)", 6.0 * PI), ("A", 8.0 * PI), ("D", 2.0 * PI), ("(A∩D)", 2.0 * PI)] {
        let (v, notes) = boundary_value(&boundary_integral("x,y", set, "{vec}", "(-y,x)"), defs);
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - want).abs() < 1e-7 * want, "{set} = {v}（正解 {want}）");
        assert!(!notes.iter().any(|n| n.contains("精度に注意")), "{set}: {notes:?}");
    }
    let mut params = Params::new();
    params.insert("a".into(), num_complex::Complex64::new(1.5, 0.0));
    let src = boundary_integral("x,y", "⦃(x,y)∣x^2+y^2<=a^2⦄", "{vec}", "(-y,x)");
    let (v, mut used) = graph_core::equation::eval_constant_with(&src, &params).expect("パラメータの集合");
    // 値が数になる積分は、展開の途中で使ったパラメータに記録する（画面の `eval_range` と同じく合わせて見る）
    used.extend(graph_core::expand::used_params());
    assert!((v - 2.0 * PI * 2.25).abs() < 1e-8, "{v}");
    assert!(used.iter().any(|u| u == "a"), "使ったパラメータ {used:?}");
}

/// 向きは、不等式の書き方（左右・符号）に依らない（等式の書き方で向きが変わる今の道に巻き込まれない。2.8）
#[test]
fn boundary_orientation_ignores_how_the_set_is_written() {
    for set in [
        "⦃(x,y)∣x^2+y^2<=1⦄",
        "⦃(x,y)∣1>=x^2+y^2⦄",
        "⦃(x,y)∣-x^2-y^2>=-1⦄",
        "⦃(x,y)∣0<=1-x^2-y^2⦄",
        "⦃(x,y)∣¬(x^2+y^2>1)⦄",
    ] {
        let (v, _) = boundary_value(&boundary_integral("x,y", set, "{vec}", "(-y,x)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 2.0 * PI).abs() < 1e-9, "{set} = {v}");
    }
    for set in ["⦃(x,y)∣0<=x<=1,0<=y<=1⦄", "⦃(x,y)∣-x<=0,x-1<=0,0<=y,1>=y⦄", "⦃(x,y)∣0<=x∧x<=1∧-y<=0∧y<=1⦄"] {
        let (v, _) = boundary_value(&boundary_integral("x,y", set, "{vec}", "(-y,x)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 2.0).abs() < 1e-10, "{set} = {v}");
    }
    for set in ["⦃(x,y,z)∣x^2+y^2+z^2<=1⦄", "⦃(x,y,z)∣1>=x^2+y^2+z^2⦄"] {
        let (v, _) = boundary_value(&boundary_integral("x,y,z", set, "{vec}", "(x,y,z)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 4.0 * PI).abs() < 1e-7 * 4.0 * PI, "{set} = {v}");
    }
}

/// 印 ds・dx・dy・dS・dx dy は、ほかの範囲の積分と同じ決まり（ds・dS は向きに依らない）
#[test]
fn boundary_integral_marks() {
    let disk = disk();
    let rows: Vec<(String, f64, f64)> = vec![
        // 円周の長さ
        (boundary_integral("x,y", disk, "{d_s}", "1"), 2.0 * PI, 1e-9),
        // 円環の境界の長さ（外 4π + 内 2π。向きに依らない）
        (boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", "{d_s}", "1"), 6.0 * PI, 1e-8),
        // P dx + Q dy = −y dx + x dy
        (format!("{}+{}", boundary_integral("x,y", disk, "{d_x}", "-y"), boundary_integral("x,y", disk, "{d_y}", "x")), 2.0 * PI, 1e-9),
        // ∮ x dy = 面積
        (boundary_integral("x,y", "⦃(x,y)∣0<=x<=2,0<=y<=3⦄", "{d_y}", "x"), 6.0, 1e-10),
        // 球面の面積・∯ z dx dy = 体積
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2+z^2<=1⦄", "{d_S}", "1"), 4.0 * PI, 1e-7),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2+z^2<=1⦄", "{d_x},{d_y}", "z"), 4.0 * PI / 3.0, 1e-7),
        // 中身がほかの変数を含まない関数でも（ベクトル場の名前は使わない書き方）
        (boundary_integral("x,y", disk, "{vec}", "(x^2-y,x+y^3)"), 2.0 * PI, 1e-9),
    ];
    let mut bad = vec![];
    for (src, want, tol) in rows {
        match boundary_value(&src, "").0 {
            Ok(v) if (v - want).abs() <= tol * want.abs().max(1.0) => {}
            r => bad.push(format!("{src} = {r:?}（正解 {want}）")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 説明の文: 境界の曲線・曲面の数と向き、入れなかった薄い部分・切れ目
#[test]
fn boundary_integral_notes() {
    let (v, notes) = boundary_value(&boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", "{vec}", "(-y,x)"), "");
    assert!(v.is_ok());
    assert!(notes.iter().any(|n| n == "境界は 2 本の曲線: 外 1 本は反時計回り、内 1 本は時計回り（領域を左に見る向き）"), "{notes:?}");
    let (_, notes) = boundary_value(&boundary_integral("x,y,z", "⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄", "{vec}", "(x,y,z)"), "");
    assert!(notes.iter().any(|n| n.starts_with("境界は 2 枚の曲面: 外 1 枚は外向き、内 1 枚は内向き")), "{notes:?}");
    let (_, notes) = boundary_value(&boundary_integral("x,y", disk(), "{d_s}", "1"), "");
    assert!(notes.iter().any(|n| n == "境界は 1 本の曲線"), "{notes:?}");
    // 内部の無い円（薄い部分だけ）: 0 と説明
    let (v, notes) = boundary_value(&boundary_integral("x,y", "⦃(x,y)∣(x^2+y^2-1)^2<=0⦄", "{vec}", "(-y,x)"), "");
    assert_eq!(v, Ok(0.0));
    assert!(notes.iter().any(|n| n.contains("内部") && n.contains("打ち消す")), "{notes:?}");
    // 切れ目（x ≠ 0 で抜いた線）と、円板にはみ出した線分（薄い部分）は入れない
    for set in ["⦃(x,y)∣x^2+y^2<=1∧x≠0⦄", "⦃(x,y)∣x^2+y^2<=1∨(y=0∧0<=x<=2)⦄"] {
        let (v, notes) = boundary_value(&boundary_integral("x,y", set, "{vec}", "(-y,x)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 2.0 * PI).abs() < 1e-9, "{set} = {v}");
        assert!(notes.iter().any(|n| n == "内部の無い線・抜いた線は、行きと帰りで打ち消すので入れていません"), "{set}: {notes:?}");
        assert!(!notes.iter().any(|n| n.contains("精度に注意")), "{set}: {notes:?}");
    }
}

/// 自己検査: 境界の一部（√x の定義域の縁 x = 0）を見つけられない集合は、値に注意を付ける（黙って間違った値を出さない）
#[test]
fn boundary_self_check_flags_missing_parts() {
    // 正しい境界は、y = −1・x = 1・y = √x と、x = 0（−1 ≤ y ≤ 0。定義域の縁で、原子の零点ではない）
    let src = boundary_integral("x,y", "⦃(x,y)∣-1<=y,y<=sqrt(x),x<=1⦄", "{vec}", "(-y,x)");
    let (v, notes) = boundary_value(&src, "");
    assert!(v.is_ok(), "{v:?}");
    assert!(notes.iter().any(|n| n.starts_with("精度に注意: 境界の検査が合いません。差 ")), "{notes:?}");
    // 正しく見つかる集合には付かない
    for (vars, set, f) in [
        ("x,y", "⦃(x,y)∣0<=y,y<=sqrt(x),x<=1⦄", "(-y,x)"),
        ("x,y", "⦃(x,y)∣abs(x)+abs(y)<=1⦄", "(-y,x)"),
        ("x,y,z", "⦃(x,y,z)∣x^2+y^2<=1,0<=z<=1⦄", "(x,y,z)"),
    ] {
        let (v, notes) = boundary_value(&boundary_integral(vars, set, "{vec}", f), "");
        assert!(v.is_ok(), "{set}: {v:?}");
        assert!(!notes.iter().any(|n| n.contains("精度に注意")), "{set}: {notes:?}");
    }
}

/// 曲線（等式のある 2D の集合）の ∂ は端の点なので誤り（黙って 0 にしない）。曲面の ∂ は縁で、値が出る（BD6）
#[test]
fn boundary_of_curves_is_an_error_but_surface_edges_are_integrated() {
    let e = graph_core::equation::eval_constant(&boundary_integral("x,y", "⦃(x,y)∣y=x^2,0<=x<=1⦄", "{vec}", "(-y,x)")).expect_err("曲線の端");
    assert!(e.contains("曲線の端"), "{e}");
    let e = graph_core::equation::eval_constant(&boundary_integral("x,y,z", "⦃(cos(t),sin(t),t)∣0<=t<=1⦄", "{vec}", "(-y,x,0)")).expect_err("曲線の端");
    assert!(e.contains("曲線の端"), "{e}");
    let v = graph_core::equation::eval_constant(&boundary_integral("x,y,z", "⦃(x,y,z)∣z=0,x^2+y^2<=1⦄", "{vec}", "(-y,x,0)")).expect("曲面の縁");
    assert!((v - 2.0 * PI).abs() < 1e-9, "{v}");
}

/// 時間（ネイティブの timing の設定。`node scripts/timing.mjs`。ほかのビルドで忙しい PC では落ちることがあるので、3 回の最小）:
/// 2D の行は 20 ms（円環の 2 行は 30 ms）・球は 330 ms・殻は 1 秒以内。
/// 円環は BD5 の精密な境界の検査（面積の求積）を残すと決めた（2026-12-08、利用者「おすすめどおり」）ので、静かな PC でも 21〜22 ms かかる。
/// 球は release で決めた 300 ms の際にあった（2026-12-16 に交互に測って、release の中央値 285 ms・timing 289 ms。release でも 312・357・402 ms で落ちていた）。
/// 時間のテストを timing の設定で流すことにしたので、timing の 18 回の最大 325 ms を上回る 330 ms にした
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn boundary_integral_times() {
    let best = |src: &str| -> f64 {
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let r = boundary_value(src, "").0;
                assert!(r.is_ok(), "{src}: {r:?}");
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let rows = integral_rows();
    let mut slow = vec![];
    for (src, _, _) in &rows {
        let limit = if src.contains("x^2+y^2+z^2<=1⦄") {
            0.33
        } else if src.contains("1<=x^2+y^2+z^2<=4") {
            1.0
        } else if src.contains("(x,y,z)") {
            1.0
        } else if src.contains("1<=x^2+y^2<=4") || src.contains("x^2+y^2<=1⦄)") {
            0.03
        } else {
            0.02
        };
        let t = best(src);
        eprintln!("{src}: {:.1} ms（上限 {:.0} ms）", t * 1e3, limit * 1e3);
        if t > limit {
            slow.push(format!("{src}: {:.1} ms（上限 {:.0} ms）", t * 1e3, limit * 1e3));
        }
    }
    assert!(slow.is_empty(), "{}", slow.join("\n"));
}

/// 曲面 S の縁の上の積分と面積分（F = (-y, x, 0)、∇×F = (0,0,2)）。(曲面の点, 曲面の条件, 縁の値, 面積分の値, 許し)。
/// 面積分は、LaTeX の変換が書くのと同じ形（`@intset(点, 条件; {vec})`。集合 `∈⦃…⦄` の形は面積分にならない）
const STOKES_ROWS: &[(&str, &str, f64, f64, f64)] = &[
    ("(x,y,z)", "z=0,x^2+y^2<=1", 2.0 * PI, 2.0 * PI, 1e-9),
    // 書き方では反転しない（今の面積分と同じ）
    ("(x,y,z)", "0=z,x^2+y^2<=1", 2.0 * PI, 2.0 * PI, 1e-9),
    ("(x,y,z)", "-z=0,x^2+y^2<=1", 2.0 * PI, 2.0 * PI, 1e-9),
    // 縁は外 8π・内 −2π
    ("(x,y,z)", "z=0,1<=x^2+y^2<=4", 6.0 * PI, 6.0 * PI, 1e-7),
    ("(x,y,z)", "x^2+y^2+z^2=1,z>=0", 2.0 * PI, 2.0 * PI, 1e-7),
    ("(x,y,z)", "z=x^2+y^2,z<=1", 2.0 * PI, 2.0 * PI, 1e-7),
    ("(sin(u)cos(v),sin(u)sin(v),cos(u))", "0<=u<=pi/2,0<=v<=2pi", 2.0 * PI, 2.0 * PI, 1e-8),
    // 1 次式に解けない等式の向きは ∇F（F = 左辺 − 右辺。今の面積分と同じ）なので、この書き方は内向きの法線: 両辺とも −2π
    ("(x,y,z)", "1=x^2+y^2+z^2,z>=0", -2.0 * PI, -2.0 * PI, 1e-7),
    // 縁が 2 本（z = 0 と z = 1 の円が逆向き）で打ち消し合う円柱の側面・縁が z 軸に垂直でない面
    ("(cos(v),sin(v),z)", "0<=z<=1,0<=v<=2pi", 0.0, 0.0, 1e-9),
    ("(x,y,z)", "y=0,x^2+z^2<=1", 0.0, 0.0, 1e-9),
];

/// ストークスの定理の両辺 (∮_{∂S} F · dr, ∬_S (∇×F) · dS)。`rev` なら両方に向きの反転の印 {rev}
fn stokes_sides(point: &str, cond: &str, rev: bool) -> (String, String) {
    let mark = if rev { "{vec},{rev}" } else { "{vec}" };
    (boundary_integral("x,y,z", &format!("⦃{point}∣{cond}⦄"), mark, "(-y,x,0)"), format!("@intset({point}, {cond}; {mark})((0,0,2))"))
}

/// どの行でも、縁の積分と面積分が正解に合い、両辺の差が許しの中。向きを逆にすると、両辺の符号が一緒に変わる
#[test]
fn stokes_both_sides_agree() {
    let mut bad = vec![];
    for &(point, cond, edge, surface, tol) in STOKES_ROWS {
        for rev in [false, true] {
            let sign = if rev { -1.0 } else { 1.0 };
            let (l, r) = stokes_sides(point, cond, rev);
            let lv = graph_core::equation::eval_constant(&l);
            let rv = graph_core::equation::eval_constant(&r);
            let (Ok(lv), Ok(rv)) = (&lv, &rv) else {
                bad.push(format!("{l} = {lv:?}\n{r} = {rv:?}"));
                continue;
            };
            let scale = edge.abs().max(1.0);
            if (lv - sign * edge).abs() > tol * scale || (rv - sign * surface).abs() > tol * scale || (lv - rv).abs() > tol * scale {
                bad.push(format!("{l} = {lv}（正解 {}）\n{r} = {rv}（正解 {}）", sign * edge, sign * surface));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// LaTeX の変換が書く形 `∂(⦃…⦄)`（括弧つき）: 条件のカンマを区間のカンマと読まない（BD5 の円板は条件が 1 つなので通っていた）
#[test]
fn latex_forms_of_boundary_integrals() {
    let rows = [
        ("@intset((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄); {vec},{d_r})((-y,x,0))", 2.0 * PI),
        ("@intset((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄); {vec},{d_r},{rev})((-y,x,0))", -2.0 * PI),
        ("@intset((x,y),(x,y)∈∂(⦃(x,y)∣0<=x<=1,0<=y<=1⦄); {vec},{d_r})((-y,x))", 2.0),
        ("@intset((x,y),(x,y)∈∂(⦃(r cos theta ,r sin theta )∣0<=r<=1,0<= theta <=2 pi⦄); {vec},{d_r})((-y,x))", 2.0 * PI),
        ("@intset((x,y,z),(x,y,z)∈∂(⦃( sin u cos v, sin u sin v, cos u)∣0<=u<=((pi)/(2)),0<=v<=2 pi⦄); {vec},{d_r})((-y,x,0))", 2.0 * PI),
    ];
    for (src, want) in rows {
        let v = graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-8, "{src} = {v}（正解 {want}）");
    }
}

/// 縁の無い曲面（球面）: 値は 0 と「縁がありません」。媒介変数の球の継ぎ目（v = 0 と 2π）・極は打ち消し合う
#[test]
fn closed_surfaces_have_no_edge() {
    for set in ["⦃(sin(u)cos(v),sin(u)sin(v),cos(u))∣0<=u<=pi,0<=v<=2pi⦄", "⦃(x,y,z)∣x^2+y^2+z^2=1⦄"] {
        let (v, notes) = boundary_value(&boundary_integral("x,y,z", set, "{vec}", "(-y,x,0)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!(v.abs() < 1e-9, "{set} = {v}");
        assert!(notes.iter().any(|n| n == "縁がありません（閉じた曲面。値は 0）"), "{set}: {notes:?}");
        // 向きに依らない積分（縁の長さ）も 0
        let (v, _) = boundary_value(&boundary_integral("x,y,z", set, "{d_s}", "1"), "");
        assert!(v.as_ref().is_ok_and(|v| v.abs() < 1e-9), "{set}: 長さ {v:?}");
    }
    let r = graph_core::equation::eval_constant("@intset((sin(u)cos(v),sin(u)sin(v),cos(u)), 0<=u<=pi,0<=v<=2pi; {vec})((0,0,2))").expect("面積分");
    assert!(r.abs() < 1e-9, "{r}");
}

/// 媒介変数で書いた平面の領域の境界（極座標の円板）: 向きは写した領域を左に見る向き。写像が向きを逆にしても（θ ↦ −θ）同じ値
#[test]
fn boundary_of_parametric_plane_regions() {
    for (set, flipped) in [("⦃(r cos(t), r sin(t))∣0<=r<=1,0<=t<=2pi⦄", false), ("⦃(r cos(t), -r sin(t))∣0<=r<=1,0<=t<=2pi⦄", true)] {
        let (v, notes) = boundary_value(&boundary_integral("x,y", set, "{vec}", "(-y,x)"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 2.0 * PI).abs() < 1e-9, "{set} = {v}");
        assert!(notes.iter().any(|n| n == "境界は 1 本の曲線（写した領域を左に見る向き）"), "{set}: {notes:?}");
        assert_eq!(notes.iter().any(|n| n.contains("写像が向きを逆にする")), flipped, "{set}: {notes:?}");
        assert!(notes.iter().any(|n| n.contains("継ぎ目")), "{set}: {notes:?}");
        // 円周の長さ: 継ぎ目（θ = 0 と 2π の線分）と中心（r = 0）は入れない
        let (v, _) = boundary_value(&boundary_integral("x,y", set, "{d_s}", "1"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - 2.0 * PI).abs() < 1e-9, "{set}: 長さ {v}");
    }
    // 球座標で書いた球の表面: ∯ (x, y, z) · dS = 3 · 体積 = 4π、面積 4π（継ぎ目の面・つぶれた面は入れない）
    let ball = "⦃(r sin(u)cos(v),r sin(u)sin(v),r cos(u))∣0<=r<=1,0<=u<=pi,0<=v<=2pi⦄";
    for (mark, body) in [("{vec}", "(x,y,z)"), ("{d_S}", "1")] {
        let (v, notes) = boundary_value(&boundary_integral("x,y,z", ball, mark, body), "");
        let v = v.unwrap_or_else(|e| panic!("{mark}: {e}"));
        assert!((v - 4.0 * PI).abs() < 1e-7, "{mark}: {v}");
        assert!(notes.iter().any(|n| n.starts_with("境界は 1 枚の曲面")), "{mark}: {notes:?}");
    }
}

/// 曲面の縁の説明（縁の本数・向き・継ぎ目）と、向きに依らない積分（縁の長さ ∮ ds）
#[test]
fn surface_edge_notes_and_lengths() {
    let rows: &[(&str, usize, bool, f64)] = &[
        ("⦃(x,y,z)∣z=0,x^2+y^2<=1⦄", 1, false, 2.0 * PI),
        ("⦃(x,y,z)∣z=0,1<=x^2+y^2<=4⦄", 2, false, 6.0 * PI),
        ("⦃(x,y,z)∣x^2+y^2+z^2=1,z>=0⦄", 1, false, 2.0 * PI),
        ("⦃(sin(u)cos(v),sin(u)sin(v),cos(u))∣0<=u<=pi/2,0<=v<=2pi⦄", 1, true, 2.0 * PI),
        ("⦃(cos(v),sin(v),z)∣0<=z<=1,0<=v<=2pi⦄", 2, true, 4.0 * PI),
    ];
    for &(set, n, seams, length) in rows {
        let (v, notes) = boundary_value(&boundary_integral("x,y,z", set, "{vec}", "(-y,x,0)"), "");
        assert!(v.is_ok(), "{set}: {v:?}");
        let want = format!("曲面の縁は {n} 本の曲線: 向きは面の法線から右ねじ（法線の先から見て反時計回り）");
        assert!(notes.iter().any(|x| *x == want), "{set}: {notes:?}");
        assert_eq!(notes.iter().any(|x| x.contains("継ぎ目")), seams, "{set}: {notes:?}");
        assert!(!notes.iter().any(|x| x.contains("精度に注意")), "{set}: {notes:?}");
        let (v, _) = boundary_value(&boundary_integral("x,y,z", set, "{d_s}", "1"), "");
        let v = v.unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - length).abs() < 1e-7 * length, "{set}: 長さ {v}（正解 {length}）");
    }
}

/// 向きの反転の印 {rev}: 向きのある積分（F · dr・F · dS・座標の dx）は −1 倍、向きに依らない積分（ds・dS・dA）は同じ値と説明
#[test]
fn reversed_orientation_marks() {
    let oriented = [
        ("@intset((cos(t),sin(t)), 0<=t<=pi; {vec})((-y,x))", PI),
        ("@intset((x,y), y=x^2,0<=x<=1; {vec})((1,1))", 2.0),
        // ∮ dx = x(π) − x(0)（d の文字が媒介変数そのものなら ∫ f dt で、向きの無い積分）
        ("@intset((cos(t),sin(t)), 0<=t<=pi; {d_x})(1)", -2.0),
        ("@intset((x,y,z), x^2+y^2+z^2=1; {vec})((x,y,z))", 4.0 * PI),
        (&*boundary_integral("x,y", disk(), "{vec}", "(-y,x)"), 2.0 * PI),
        (&*boundary_integral("x,y", disk(), "{d_y}", "x"), PI),
    ];
    for (src, want) in oriented {
        let rev = src.replacen("; {", "; {rev},{", 1);
        let (v, _) = boundary_value(src, "");
        let (w, notes) = boundary_value(&rev, "");
        let (v, w) = (v.unwrap_or_else(|e| panic!("{src}: {e}")), w.unwrap_or_else(|e| panic!("{rev}: {e}")));
        assert!((v - want).abs() < 1e-7 * want.abs(), "{src} = {v}（正解 {want}）");
        assert_eq!(w, -v, "{rev}: {w}（反転しない値 {v}）");
        assert!(!notes.iter().any(|n| n.contains("向きに依らない")), "{rev}: {notes:?}");
    }
    let unoriented = [
        ("@intset((cos(t),sin(t)), 0<=t<=pi; {d_s})(1)", PI),
        ("@intset((x,y,z), z=0,x^2+y^2<=1; {d_S})(1)", PI),
        ("@intset((x,y), x^2+y^2<=1; {d_A})(1)", PI),
        ("@intset((x,y), y=x^2,0<=x<=1; {d_x})(1)", 1.0),
        (&*boundary_integral("x,y", disk(), "{d_s}", "1"), 2.0 * PI),
    ];
    for (src, want) in unoriented {
        let rev = src.replacen("; {", "; {rev},{", 1);
        let (v, _) = boundary_value(src, "");
        let (w, notes) = boundary_value(&rev, "");
        let (v, w) = (v.unwrap_or_else(|e| panic!("{src}: {e}")), w.unwrap_or_else(|e| panic!("{rev}: {e}")));
        assert!((v - want).abs() < 1e-7 * want, "{src} = {v}（正解 {want}）");
        assert_eq!(w, v, "{rev}");
        assert!(notes.iter().any(|n| n == "向きに依らない積分です（範囲の向きを逆にしても値は変わりません）"), "{rev}: {notes:?}");
    }
    // 2 回逆にすると元に戻る
    let twice = boundary_integral("x,y", disk(), "{rev},{rev},{vec}", "(-y,x)");
    let v = graph_core::equation::eval_constant(&twice).expect("2 回");
    assert!((v - 2.0 * PI).abs() < 1e-9, "{v}");
}

/// 縁の積分の時間（ネイティブの --release。3 回の最小）: 1 次式に解ける等式・媒介変数は 100 ms、解けない等式（球面）は 1 秒以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn surface_edge_times() {
    let mut slow = vec![];
    for &(point, cond, _, _, _) in STOKES_ROWS {
        let (l, _) = stokes_sides(point, cond, false);
        let t = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                assert!(graph_core::equation::eval_constant(&l).is_ok(), "{l}");
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min);
        let limit = if cond.contains("x^2+y^2+z^2") { 1.0 } else { 0.1 };
        if t > limit {
            slow.push(format!("{l}: {:.1} ms（上限 {:.0} ms）", t * 1e3, limit * 1e3));
        }
    }
    assert!(slow.is_empty(), "{}", slow.join("\n"));
}

// ---------------------------------------------------------------- BD3: ∂V・V̄・V° の記法と 2D の絵

/// 円環 A: 1 < r² ≤ 4（外の円は A に入り、内の円は入らない）
const ANNULUS_DEF: &str = "A = ⦃(x,y)∣1<x^2+y^2<=4⦄";

/// (実線の長さ, 破線の長さ, 白丸, 黒丸, 塗りの面積, 分類の文)
fn picture(src: &str, defs: &str) -> (f64, f64, Vec<f32>, Vec<f32>, f64, String) {
    let mut m = draw(src, defs, true);
    let (s, d) = (length(&m.take_outline()), length(&m.take_outline_dashed()));
    let (h, k) = (m.take_holes(), m.take_marks());
    (s, d, h, k, area(&m), m.kind())
}

/// 長さ ±0.5 %
fn near_half_percent(got: f64, want: f64) -> bool {
    (got - want).abs() <= 0.005 * want + 1e-3
}

/// ∂A は塗りなし・実線 6π、閉包は実線 6π・破線 0、内部は実線 0・破線 6π。閉包と内部の塗りは 3π（A と同じ）
#[test]
fn boundary_closure_interior_of_annulus() {
    let six_pi = 6.0 * PI;
    let three_pi = 3.0 * PI;
    for (src, solid, dashed, fill, label) in [
        ("∂A", six_pi, 0.0, 0.0, "集合の境界"),
        ("@cl(A)", six_pi, 0.0, three_pi, "閉包"),
        ("conj(A)", six_pi, 0.0, three_pi, "閉包"),
        ("@cl A", six_pi, 0.0, three_pi, "閉包"),
        ("A^(°)", 0.0, six_pi, three_pi, "内部"),
        ("@interior(A)", 0.0, six_pi, three_pi, "内部"),
        ("(x,y)∈∂A", six_pi, 0.0, 0.0, "集合の境界"),
    ] {
        let (s, d, h, k, a, kind) = picture(src, ANNULUS_DEF);
        assert!(near_half_percent(s, solid), "{src}: 実線 {s}（正解 {solid}）");
        assert!(near_half_percent(d, dashed), "{src}: 破線 {d}（正解 {dashed}）");
        assert!(h.is_empty() && k.is_empty(), "{src}: 丸 {h:?} {k:?}");
        assert!((a - fill).abs() <= 0.01 * fill + 1e-6, "{src}: 塗り {a}（正解 {fill}）");
        assert!(kind.contains(label), "{src}: 分類 {kind}");
    }
}

/// 外部 ext A: 塗りは A の補集合（表示範囲 36 − 3π）、線は全部が入らない縁（破線）。外の円の外側は塗る、内の円板は塗る
#[test]
fn exterior_of_annulus() {
    let (s, d, h, k, a, kind) = picture("@ext(A)", ANNULUS_DEF);
    assert!(near_half_percent(d, 6.0 * PI) && s < 1e-3, "実線 {s}・破線 {d}");
    assert!(h.is_empty() && k.is_empty());
    let want = 36.0 - 3.0 * PI;
    assert!((a - want).abs() <= 0.01 * want, "塗り {a}（正解 {want}）");
    assert!(kind.contains("外部"), "{kind}");
}

/// V̄ ∖ V° = ∂V・∂∂V = ∂V・V° の閉包（入れ子と集合の演算の中も 2.2 の規則のまま）
#[test]
fn nested_operations_match_boundary() {
    let (s0, d0, ..) = picture("∂A", ANNULUS_DEF);
    for src in ["@cl(A)∖A^(°)", "conj(A)∖A^(°)", "∂∂A", "∂(∂A)", "(x,y)∈∂∂A"] {
        let (s, d, h, k, a, _) = picture(src, ANNULUS_DEF);
        assert!(near_half_percent(s, s0) && near_half_percent(d, d0), "{src}: 実線 {s}・破線 {d}（∂A は {s0}・{d0}）");
        assert!(h.is_empty() && k.is_empty() && a < 1e-6, "{src}: 丸 {h:?} {k:?}・塗り {a}");
    }
    // 内部の閉包は閉じた円環（全部実線）、閉包の内部は開いた円環（全部破線）
    let (s, d, ..) = picture("@cl(A^(°))", ANNULUS_DEF);
    assert!(near_half_percent(s, 6.0 * PI) && d < 1e-3, "内部の閉包: {s} {d}");
    let (s, d, ..) = picture("@interior(@cl(A))", ANNULUS_DEF);
    assert!(near_half_percent(d, 6.0 * PI) && s < 1e-3, "閉包の内部: {s} {d}");
    // ∂A ∩ {x ≥ 0}: 2 つの円の右半分（実線 3π）。端は ∂A ∩ B に入るので丸なし
    let (s, d, h, k, ..) = picture("∂A∩⦃(x,y)∣x>=0⦄", ANNULUS_DEF);
    assert!(near_half_percent(s, 3.0 * PI) && d < 1e-3, "∂A ∩ B: {s} {d}");
    assert!(h.is_empty() && k.is_empty(), "∂A ∩ B: {h:?} {k:?}");
}

/// 名前を付けた ∂A・閉包の定義の行（B = ∂A・B = conj(A)）を、ほかの行から名前で使える
#[test]
fn named_topology_sets() {
    let defs = format!("{ANNULUS_DEF}\nB = ∂A\nC = conj(A)\nD = A^(°)");
    let (s, d, ..) = picture("B", &defs);
    assert!(near_half_percent(s, 6.0 * PI) && d < 1e-3, "B = ∂A: {s} {d}");
    let (s, d, _, _, a, _) = picture("C", &defs);
    assert!(near_half_percent(s, 6.0 * PI) && d < 1e-3 && (a - 3.0 * PI).abs() < 0.03 * PI, "C = conj(A): {s} {d} {a}");
    let (s, d, ..) = picture("C∖D", &defs);
    assert!(near_half_percent(s, 6.0 * PI) && d < 1e-3, "C ∖ D: {s} {d}");
}

/// 境界の無い集合（平面全体 y² ≥ 0）の ∂ は何も描かず、説明に「境界はありません」
#[test]
fn boundary_of_whole_plane_is_empty() {
    let (s, d, h, k, a, kind) = picture("∂⦃(x,y)∣y^2>=0⦄", "");
    assert!(s < 1e-3 && d < 1e-3 && h.is_empty() && k.is_empty() && a < 1e-6, "{s} {d} {h:?} {k:?} {a}");
    assert!(kind.contains("境界はありません"), "{kind}");
}

/// 曲線 y = x²（0 ≤ x < 1）の ∂ は、曲線の中の相対位相の端の 2 点（2.6・D6）。説明に「曲線の端」。
/// **計画との違い**: 指示書は (0,0) に黒丸・(1,1) に白丸だが、∂S は閉集合で 2 つの端は両方 ∂S に入るので、両方黒丸
/// （∂A の円が A に入るかによらず全部実線になるのと同じ決まり。(1,1) が S に入らないことは S そのものの絵で見る）
#[test]
fn boundary_of_curve_is_its_ends() {
    let (s, d, h, k, a, kind) = picture("∂⦃(x,y)∣y=x^2,0<=x<1⦄", "");
    assert!(s < 1e-3 && d < 1e-3 && a < 1e-6, "線・塗りは無い: {s} {d} {a}");
    assert!(h.is_empty(), "白丸 {h:?}");
    assert_eq!(k.len(), 6, "黒丸 {k:?}");
    assert!(has_point(&k, [0.0, 0.0]) && has_point(&k, [1.0, 1.0]), "黒丸 {k:?}");
    assert!(kind.contains("曲線の端"), "{kind}");
}

/// 今までどおり: 共役・度・偏微分。∂ の後が集合でなければ誤り
#[test]
fn conjugate_degree_and_errors_unchanged() {
    definitions("");
    let c = graph_core::equation::eval_constant_complex("conj(3+4i)", &Params::new()).expect("conj の値");
    assert!((c.re - 3.0).abs() < 1e-15 && (c.im + 4.0).abs() < 1e-15, "{c:?}");
    for src in ["30^(°)", "30^°", "30°"] {
        let v = graph_core::equation::eval_constant(src).expect("度");
        assert!((v - PI / 6.0).abs() < 1e-15, "{src} = {v}");
    }
    let v = graph_core::equation::eval_constant("2*30^(°)+1").expect("度の式");
    assert!((v - (PI / 3.0 + 1.0)).abs() < 1e-15, "{v}");
    let v = graph_core::equation::eval_constant("@at(@diff(x) sin(x y), x, 0, y, 2)").expect("偏微分");
    assert!((v - 2.0).abs() < 1e-9, "{v}");
    for src in ["∂x", "∂(x+1)", "∂x<1"] {
        let e = graph_core::equation::compile(src).err().unwrap_or_else(|| panic!("{src} が通った"));
        assert!(e.contains("∂ の後には集合を書いてください（偏微分は ∂/∂x の形で）"), "{src}: {e}");
    }
    // 共役 conj(z) の行（z は複素数の座標）・度の行は、集合として読まない
    assert!(graph_core::equation::compile("y = 30^(°) x").is_ok());
}

// ---------------------------------------------------------------- BD7: 両辺を並べる表示と、向きの矢印

/// 向きの矢印の (点, 向き, 曲面か)。曲線の矢じりは尾と先の真ん中、曲面の矢印は尾
fn arrows_of(src: &str, defs: &str, flat: bool) -> Vec<([f64; 3], [f64; 3], bool)> {
    let a = graph_core::orientation_of(src, defs, &DOM, flat).unwrap_or_else(|e| panic!("{src}: {e}"));
    a.into_iter()
        .map(|(tail, tip, size)| {
            let d = [tip[0] - tail[0], tip[1] - tail[1], tip[2] - tail[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let surface = l > 0.5; // 曲面の法線の矢印は幅の 1/8（0.75）、曲線の矢じりは約 0.33
            let p = if surface { tail } else { [0.5 * (tail[0] + tip[0]), 0.5 * (tail[1] + tip[1]), 0.5 * (tail[2] + tip[2])] };
            let _ = size;
            (p, [d[0] / l, d[1] / l, d[2] / l], surface)
        })
        .collect()
}

#[test]
fn annulus_arrowheads_go_around_the_right_way() {
    let src = "@orient((x,y),(x,y)∈∂(⦃(x,y)∣1<=x^2+y^2<=4⦄); {vec},{d_r})((-y,x))";
    let arrows = arrows_of(src, "", true);
    let (mut outer, mut inner) = (0, 0);
    for (p, d, surface) in &arrows {
        assert!(!surface);
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let dot = -p[1] * d[0] + p[0] * d[1];
        if (r - 2.0).abs() < 0.05 {
            outer += 1;
            assert!(dot > 0.0, "外の円の矢じりが反時計回りでない: {p:?} {d:?}");
        } else if (r - 1.0).abs() < 0.05 {
            inner += 1;
            assert!(dot < 0.0, "内の円の矢じりが時計回りでない: {p:?} {d:?}");
        } else {
            panic!("円の上に無い矢じり {p:?}");
        }
    }
    eprintln!("外 {outer}・内 {inner}");
    assert!(outer >= 6 && inner >= 3, "外 {outer}・内 {inner}");
}

/// 単位円板 S（z = 0、法線 +z）: 法線の矢印が全部 +z、縁の矢じりが反時計回り。「向きを逆にする」（{rev}）で両方が逆
#[test]
fn disk_surface_normals_and_edge_arrows() {
    let edge = "⦃(x,y,z)∣z=0,x^2+y^2<=1⦄";
    for rev in [false, true] {
        let mark = if rev { "{vec},{d_r},{rev}" } else { "{vec},{d_r}" };
        let src = format!("@orient((x,y,z),(x,y,z)∈∂({edge}); {mark})((0,0,0))");
        let arrows = arrows_of(&src, "", false);
        let sign = if rev { -1.0 } else { 1.0 };
        let normals: Vec<_> = arrows.iter().filter(|a| a.2).collect();
        let heads: Vec<_> = arrows.iter().filter(|a| !a.2).collect();
        assert!((7..=12).contains(&normals.len()), "法線 {} 本", normals.len());
        assert!(heads.len() >= 5, "矢じり {} 個", heads.len());
        for (p, d, _) in &normals {
            assert!(sign * d[2] > 0.999, "法線 {p:?} {d:?}（rev {rev}）");
            assert!(p[0] * p[0] + p[1] * p[1] <= 1.0 + 1e-9 && p[2].abs() < 1e-9);
        }
        for (p, d, _) in &heads {
            assert!(sign * (-p[1] * d[0] + p[0] * d[1]) > 0.0, "縁の矢じり {p:?} {d:?}（rev {rev}）");
            assert!(((p[0] * p[0] + p[1] * p[1]).sqrt() - 1.0).abs() < 0.02);
        }
    }
}

/// 曲面のいろいろな書き方でも、法線と縁の向きが右ねじ（半球面は外向きの法線と、上から見て反時計回りの縁）。立体の境界は外向き
#[test]
fn orientation_arrows_of_other_surfaces() {
    let ccw = |p: &[f64; 3], d: &[f64; 3]| -p[1] * d[0] + p[0] * d[1] > 0.0;
    let surfaces = [
        "⦃(x,y,z)∣x^2+y^2+z^2=1,z>=0⦄",
        "⦃(sin(u)cos(v),sin(u)sin(v),cos(u))∣0<=u<=pi/2,0<=v<=2pi⦄",
        "⦃(x,y,z)∣z=x^2+y^2,z<=1⦄",
    ];
    for (k, set) in surfaces.iter().enumerate() {
        let src = format!("@orient((x,y,z),(x,y,z)∈∂({set}); {{vec}},{{d_r}})((0,0,0))");
        let arrows = arrows_of(&src, "", false);
        assert!(arrows.iter().any(|a| a.2) && arrows.iter().any(|a| !a.2), "{set}: {arrows:?}");
        for (p, d, surface) in &arrows {
            if *surface {
                // 半球面は外向き（p · n > 0）、放物面 z = x² + y² は解いた座標の向き（+z の側。面積分と同じ）
                let up = if k == 2 { d[2] > 0.0 } else { p[0] * d[0] + p[1] * d[1] + p[2] * d[2] > 0.0 };
                assert!(up, "{set}: 法線 {p:?} {d:?}");
            } else {
                assert!(ccw(p, d), "{set}: 縁 {p:?} {d:?}");
            }
        }
    }
    // 立体の境界（殻）: 外の球面は外向き、内の球面は内向き（どちらも立体の外へ）
    let shell = "@orient((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄); {vec},{d_S})((0,0,0))";
    let arrows = arrows_of(shell, "", false);
    let (mut outer, mut inner) = (0, 0);
    for (p, d, surface) in &arrows {
        assert!(surface);
        let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        let radial = (p[0] * d[0] + p[1] * d[1] + p[2] * d[2]) / r;
        if (r - 2.0).abs() < 0.05 {
            outer += 1;
            assert!(radial > 0.99, "外 {p:?} {d:?}");
        } else {
            inner += 1;
            assert!((r - 1.0).abs() < 0.05 && radial < -0.99, "内 {p:?} {d:?}");
        }
    }
    assert!(outer >= 5 && inner >= 2, "外 {outer}・内 {inner}");
}

/// 境界の上の積分でない積分の向きの矢印は 0 本（誤りにしない）。2D の円板は矢じりが全部 z = 0 の平面の上
#[test]
fn orientation_arrows_edge_cases() {
    let none = graph_core::orientation_of("@orient((cos(t),sin(t)),0<=t<=pi; {vec},{d_r})((0,0))", "", &DOM, true).unwrap();
    assert!(none.is_empty());
    let disk = arrows_of("@orient((x,y),(x,y)∈∂(⦃(x,y)∣x^2+y^2<=1⦄); {vec},{d_r},{rev})((0,0))", "", true);
    assert!(disk.len() >= 5);
    for (p, d, _) in &disk {
        assert!(p[2] == 0.0 && d[2] == 0.0);
        assert!(-p[1] * d[0] + p[0] * d[1] < 0.0, "逆向きの円板は時計回り {p:?} {d:?}");
    }
    // 向きを逆にした球: 法線は内向き。球の中に隠れないように、矢印は外から面へ刺さる（先が球面の上、尾は外）
    let ball = graph_core::orientation_of("@orient((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣x^2+y^2+z^2<=1⦄); {vec},{d_S},{rev})((0,0,0))", "", &DOM, false).unwrap();
    assert!(ball.len() >= 5, "{}", ball.len());
    let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    for (tail, tip, _) in &ball {
        let d = [tip[0] - tail[0], tip[1] - tail[1], tip[2] - tail[2]];
        assert!((norm(*tip) - 1.0).abs() < 0.02 && norm(*tail) > 1.5, "逆向きの球の矢印 {tail:?} → {tip:?}");
        assert!((tip[0] * d[0] + tip[1] * d[1] + tip[2] * d[2]) / norm(d) < -0.99, "内向き {tail:?} → {tip:?}");
    }
}

/// 定理の相手側（latex.ts の theoremPartner が作る LaTeX を latexToText に通した文字列。latex.test.ts と同じ文字列）。
/// 単位円板・単位円板の曲面で、両辺の差が 10⁻⁹ 未満（単位球は BD5 の許し 10⁻⁷。境界の求積の誤差 1.5 × 10⁻⁹）
#[test]
fn theorem_partners_agree() {
    const DEFS: &str = "{vec_F} (x,y)=(-y,x)\n{vec_G} (x,y,z)=(x,y,z)\n{vec_H} (x,y,z)=(-y,x,0)";
    let disk = "(x,y),(x,y)∈∂(⦃(x,y)∣x^(2)+y^(2)<=1⦄)";
    let ball = "(x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄)";
    let edge = "(x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄)";
    let rows: Vec<(String, String, f64, f64)> = vec![
        // グリーン（成分で書いた場・P dx + Q dy は同じ相手側）
        (format!("@intset({disk}; {{vec}},{{d_r}})((-y,x))"), "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(( @diff(x) (x)- @diff(y) (-y)))".into(), 2.0 * PI, 1e-9),
        (format!("( @intset({disk}; {{d_x}})(-y) + @intset({disk}; {{d_y}})(x) )"), "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(( @diff(x) (x)- @diff(y) (-y)))".into(), 2.0 * PI, 1e-9),
        // グリーン（名前の場）と、その逆向き
        (format!("@intset({disk}; {{vec}},{{d_r}})({{vec_F}})"), "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(@rot {vec_F})".into(), 2.0 * PI, 1e-9),
        // ガウス
        (format!("@intset({ball}; {{vec}},{{d_S}})((x,y,z))"), "@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(( @diff(x) (x)+ @diff(y) (y)+ @diff(z) (z)))".into(), 4.0 * PI, 1e-7),
        (format!("@intset({ball}; {{vec}},{{d_S}})({{vec_G}})"), "@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div {vec_G})".into(), 4.0 * PI, 1e-7),
        // ストークス（成分・名前・向きを逆に）
        (
            format!("@intset({edge}; {{vec}},{{d_r}})((-y,x,0))"),
            "@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S})(( @diff(y) (0)- @diff(z) (x), @diff(z) (-y)- @diff(x) (0), @diff(x) (x)- @diff(y) (-y)))".into(),
            2.0 * PI,
            1e-9,
        ),
        (format!("@intset({edge}; {{vec}},{{d_r}})({{vec_H}})"), "@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S})(( @rot {vec_H} ))".into(), 2.0 * PI, 1e-9),
        (format!("@intset({edge}; {{vec}},{{d_r}},{{rev}})({{vec_H}})"), "@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S},{rev})(( @rot {vec_H} ))".into(), -2.0 * PI, 1e-9),
        // 境界の向きを逆に: 向きに依らない側（dA・dV）は − を付けた相手側（latex.ts の theoremPartner）
        (format!("@intset({disk}; {{vec}},{{d_r}},{{rev}})({{vec_F}})"), "-@intset((x,y),x^(2)+y^(2)<=1; {d_A})(@rot {vec_F})".into(), -2.0 * PI, 1e-9),
        (format!("@intset({ball}; {{vec}},{{d_S}},{{rev}})({{vec_G}})"), "-@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div {vec_G})".into(), -4.0 * PI, 1e-7),
    ];
    let mut bad = vec![];
    for (l, r, want, tol) in rows {
        let (lv, _) = boundary_value(&l, DEFS);
        let (rv, _) = boundary_value(&r, DEFS);
        match (lv, rv) {
            (Ok(a), Ok(b)) if (a - want).abs() < tol * want.abs() && (b - want).abs() < tol * want.abs() && (a - b).abs() < tol * want.abs() => {}
            (a, b) => bad.push(format!("{l} = {a:?}\n{r} = {b:?}（正解 {want}）")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 向きの矢印の行の時間（値の計算と同じ道。矢印を選ぶのは軽い）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn orientation_arrows_are_fast() {
    let rows = [
        ("@orient((x,y),(x,y)∈∂(⦃(x,y)∣1<=x^2+y^2<=4⦄); {vec},{d_r})((0,0))", true, 100.0),
        ("@orient((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^2+y^2<=1⦄); {vec},{d_r})((0,0,0))", false, 100.0),
        ("@orient((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣x^2+y^2+z^2=1,z>=0⦄); {vec},{d_r})((0,0,0))", false, 1500.0),
    ];
    for (src, flat, limit) in rows {
        let mut best = f64::INFINITY;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            graph_core::orientation_of(src, "", &DOM, flat).unwrap();
            best = best.min(t.elapsed().as_secs_f64() * 1e3);
        }
        eprintln!("{src}: {best:.1} ms");
        assert!(best < limit, "{src}: {best:.1} ms");
    }
}

/// 説明の文に部分ごとの値と符号（円環: 外 +8π、内 −2π、合計 6π。立体の殻: 外 +32π、内 −4π）。向きを逆にすると符号が逆
#[test]
fn component_values_in_notes() {
    let ring = boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", "{vec}", "(-y,x)");
    let (v, notes) = boundary_value(&ring, "");
    assert!((v.unwrap() - 6.0 * PI).abs() < 1e-7);
    assert!(notes.iter().any(|n| n == "曲線ごとの値: 外 +25.13274、内 −6.283185（合計 18.84956）"), "{notes:?}");
    let (_, notes) = boundary_value(&boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", "{vec},{rev}", "(-y,x)"), "");
    assert!(notes.iter().any(|n| n == "曲線ごとの値: 外 −25.13274、内 +6.283185（合計 −18.84956）"), "{notes:?}");
    let (_, notes) = boundary_value(&boundary_integral("x,y,z", "⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄", "{vec}", "(x,y,z)"), "");
    assert!(notes.iter().any(|n| n.starts_with("曲面ごとの値: 外 +100.53") && n.contains("内 −12.566")), "{notes:?}");
    // 1 本だけの境界・向きの無い積分には出さない
    let (_, notes) = boundary_value(&boundary_integral("x,y", disk(), "{vec}", "(-y,x)"), "");
    assert!(!notes.iter().any(|n| n.contains("ごとの値")), "{notes:?}");
    let (_, notes) = boundary_value(&boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", "{d_s}", "1"), "");
    assert!(!notes.iter().any(|n| n.contains("ごとの値")), "{notes:?}");
}

// ---------------------------------------------------------------- PT0: 開・閉の判定と外部の塗り

/// `set_info` の 1 つ目（0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない）と、境界の長さ・そのうち集合に入る分（±1 %）。
/// 長さが負なら見ない
fn judge(src: &str, defs: &str, want: f64, len: f64, inside: f64) {
    let m = draw(src, defs, true);
    let info = m.set_info();
    assert!(info.len() >= 8, "{src}: set_info が無い {info:?}");
    assert_eq!(info[0], want, "{src}: 判定 {}（正解 {want}）{info:?}", info[0]);
    if len >= 0.0 {
        assert!(near_len(info[1], len), "{src}: 境界の長さ {}（正解 {len}）", info[1]);
        assert!(near_len(info[2], inside), "{src}: 集合に入る分 {}（正解 {inside}）", info[2]);
    }
}

const OPEN: f64 = 1.0;
const CLOSED: f64 = 2.0;
const NEITHER: f64 = 3.0;
const BOTH: f64 = 0.0;

#[test]
fn open_sets_are_open() {
    judge("x^2+y^2<1", "", OPEN, 2.0 * PI, 0.0);
    judge("⦃(x,y)∣x^2+y^2<1⦄", "", OPEN, 2.0 * PI, 0.0);
    judge("x≠0", "", OPEN, 6.0, 0.0);
    judge("x^2+y^2<1∨x^2+y^2>1", "", OPEN, 2.0 * PI, 0.0);
    judge("A^(°)", ANNULUS_DEF, OPEN, 6.0 * PI, 0.0);
    judge("@ext(A)", ANNULUS_DEF, OPEN, 6.0 * PI, 0.0);
}

#[test]
fn closed_sets_are_closed() {
    judge("x^2+y^2<=1", "", CLOSED, 2.0 * PI, 2.0 * PI);
    judge("⦃(x,y)∣x^2+y^2<=1⦄", "", CLOSED, 2.0 * PI, 2.0 * PI);
    // 内部の無い円（集合が境界そのもの）・点だけの集合（黒丸）・定義域の縁のある集合
    judge("(x^2+y^2-1)^2<=0", "", CLOSED, 2.0 * PI, 2.0 * PI);
    judge("x^2+y^2<=0", "", CLOSED, 0.0, 0.0);
    judge("y<=sqrt(x)", "", CLOSED, -1.0, 0.0);
    // 境界・閉包は閉集合
    judge("∂A", ANNULUS_DEF, CLOSED, 6.0 * PI, 6.0 * PI);
    judge("@cl(A)", ANNULUS_DEF, CLOSED, 6.0 * PI, 6.0 * PI);
    // 半平面: 境界 y = 0 は実線（表示範囲の端で切れているが、端は境界に数えない）
    let m = draw("y>=0", "", true);
    let info = m.set_info();
    assert_eq!((info[0], info[7]), (CLOSED, 1.0), "y>=0: {info:?}");
}

#[test]
fn half_open_sets_are_neither() {
    judge("1<x^2+y^2<=4", "", NEITHER, 6.0 * PI, 4.0 * PI);
    judge("⦃(x,y)∣1<x^2+y^2<=4⦄", "", NEITHER, 6.0 * PI, 4.0 * PI);
    judge("A∖B", RING_DEFS, NEITHER, 6.0 * PI, 4.0 * PI);
    judge("(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)", "", NEITHER, 2.0 * PI, PI);
    // 白丸だけが「入らない」部分（実線は全部入る）でも、どちらでもない
    judge("0<x^2+y^2<=1", "", NEITHER, 2.0 * PI, 2.0 * PI);
    judge("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", NEITHER, 4.0, 4.0);
    // 黒丸だけが「入る」部分（破線の交点）でも、どちらでもない
    judge("x^2+y^2<1∨(x-1)^2+y^2<=1", "", NEITHER, 8.0 * PI / 3.0, 4.0 * PI / 3.0);
    judge("y<=1/x", "", NEITHER, -1.0, 0.0);
}

#[test]
fn whole_and_empty_are_both_open_and_closed() {
    // 全体（表示範囲の端で切れている）
    let m = draw("y^2>=0", "", true);
    let info = m.set_info();
    assert_eq!((info[0], info[1], info[7]), (BOTH, 0.0, 1.0), "y^2>=0: {info:?}");
    // 空集合（端で切れていない）
    for src in ["x^2+y^2<0", "⦃(x,y)∣x^2+y^2<0⦄", "x>0∧x<0"] {
        let m = draw(src, "", true);
        let info = m.set_info();
        assert_eq!((info[0], info[1], info[7]), (BOTH, 0.0, 0.0), "{src}: {info:?}");
    }
}

/// 外部の三角形の面積の和（頂点 3 つずつ）
fn outside_area(tris: &[f32]) -> f64 {
    tris.chunks_exact(9)
        .map(|t| {
            let (ax, ay, bx, by, cx, cy) = (t[0] as f64, t[1] as f64, t[3] as f64, t[4] as f64, t[6] as f64, t[7] as f64);
            0.5 * ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs()
        })
        .sum()
}

/// `boundary_style(true)` の次の 1 回だけ、領域の外（表示範囲 36 の中）の三角形が来る。面積は 36 − 領域の面積
#[test]
fn outside_is_the_complement_in_the_view() {
    for (src, defs, inner) in [
        ("x^2+y^2<=1", "", PI),
        ("x^2+y^2<1", "", PI),
        ("1<x^2+y^2<=4", "", 3.0 * PI),
        ("⦃(x,y)∣1<x^2+y^2<=4⦄", "", 3.0 * PI),
        ("A∖B", RING_DEFS, 3.0 * PI),
        ("0<=x<=1,0<=y<=1", "", 1.0),
        ("y^2>=0", "", 36.0),
    ] {
        graph_core::boundary_style(true, false, "", 0);
        let mut m = draw(src, defs, true);
        let a = outside_area(&m.take_set_outside());
        let want = 36.0 - inner;
        assert!((a - want).abs() <= 0.01 * want + 1e-3, "{src}: 外部の面積 {a}（正解 {want}）");
        // 次の 1 回には効かない
        let mut m = draw(src, defs, true);
        assert!(m.take_set_outside().is_empty(), "{src}: 2 回目にも外部がある");
    }
    // 3D 表示では作らない
    graph_core::boundary_style(true, false, "", 0);
    let mut m = draw("x^2+y^2<=1", "", false);
    assert!(m.take_set_outside().is_empty());
}

// ---------------------------------------------------------------- PT1: 近傍（点を調べる）

/// 点を調べた結果（`set_probe` の並び）。`probe` は欄（点・半径・距離の種類を改行でつないだもの）。パラメータ a の値も渡せる
fn probe_in(src: &str, defs: &str, probe: &str, flat: bool, a: Option<f64>) -> (Vec<f64>, MeshResult) {
    graph_core::boundary_style(false, false, probe, 0);
    definitions(defs);
    let (names, values) = match a {
        Some(v) => ("a", vec![v, 0.0]), // 実部と虚部
        None => ("", vec![]),
    };
    let mut m = plot(src, &DOM, 150, 80, "t", &[0.0, 5.0], names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    let info = m.set_probe();
    let _ = m.take_set_probe_fill();
    (info, m)
}

const INTERIOR: f64 = 0.0;
const BOUNDARY: f64 = 1.0;
const EXTERIOR: f64 = 2.0;

/// 2D の点 p の判定（位置・集合に入るか）と、境界までの距離（`dist` が負なら見ない。許し `tol`）
fn probe_2d(src: &str, defs: &str, p: [f64; 2], metric: u32, place: f64, member: bool, dist: f64, tol: f64) {
    let (info, _) = probe_in(src, defs, &format!("({},{})\n0.5\n{metric}", p[0], p[1]), true, None);
    assert_eq!(info.len(), 10, "{src} {p:?}: set_probe {info:?}");
    let what = ["内点", "境界点", "外点"];
    assert_eq!(info[5], place, "{src} {p:?}: {}（正解 {}）{info:?}", what[info[5] as usize], what[place as usize]);
    assert_eq!(info[7] == 1.0, member, "{src} {p:?}: 集合に入るか {info:?}");
    if dist >= 0.0 {
        assert!((info[6] - dist).abs() <= tol, "{src} {p:?} d{metric}: 境界までの距離 {}（正解 {dist}）", info[6]);
    }
    if place == BOUNDARY {
        assert!(info[6] <= 1e-3, "{src} {p:?}: 境界点なのに境界までの距離が {}", info[6]);
    }
}

/// 完了の条件の表（PT1）: 単位円板・開いた円板・y² ≥ 0・角を除いた正方形・原点を除いた円板
#[test]
fn probe_places_of_points() {
    let d = 1e-3;
    probe_2d("x^2+y^2<=1", "", [0.5, 0.0], 2, INTERIOR, true, 0.5, d);
    probe_2d("x^2+y^2<=1", "", [1.0, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("x^2+y^2<=1", "", [2.0, 0.0], 2, EXTERIOR, false, 1.0, d);
    probe_2d("x^2+y^2<1", "", [1.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("⦃(x,y)∣x^2+y^2<1⦄", "", [1.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    // 境界でない零点 y = 0 の上は内点（境界が無いので距離は無限大）
    probe_2d("y^2>=0", "", [1.0, 0.0], 2, INTERIOR, true, -1.0, d);
    let (info, _) = probe_in("y^2>=0", "", "(1,0)\n0.5\n2", true, None);
    assert!(info[6].is_infinite(), "y^2>=0: 境界までの距離 {}", info[6]);
    // 角を除いた正方形（2 つの書き方）の角 (0,0)、原点を除いた円板の原点
    probe_2d("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", [0.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("⦃(x,y)∣0<=x<=1,0<=y<=1⦄∖⦃(0,0)⦄", "", [0.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("0<x^2+y^2<=1", "", [0.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("0<x^2+y^2<=1", "", [0.5, 0.0], 2, INTERIOR, true, 0.5, d);
}

/// 紛らわしい所: 角・穴（円環の中の穴）・抜いた線・薄い円・定義域の縁・極・黒丸・∂ の行
#[test]
fn probe_tricky_points() {
    let d = 2e-3;
    // 閉じた正方形の角と辺、角を除いた正方形のほかの角（集合に入る）
    probe_2d("0<=x<=1,0<=y<=1", "", [1.0, 1.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("0<=x<=1,0<=y<=1", "", [0.5, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", [1.0, 1.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", [0.25, 0.5], 2, INTERIOR, true, 0.25, d);
    // 円環: 穴の中は外点、内の円は入らない境界点、外の円は入る境界点
    probe_2d("1<x^2+y^2<=4", "", [0.0, 0.0], 2, EXTERIOR, false, 1.0, d);
    probe_2d("1<x^2+y^2<=4", "", [1.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("1<x^2+y^2<=4", "", [0.0, -2.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("A∖B", RING_DEFS, [1.5, 0.0], 2, INTERIOR, true, 0.5, d);
    probe_2d("A∖B", RING_DEFS, [-1.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    // 抜いた線 x = 0 の上は境界点（入らない）、線の脇は内点で、距離は線まで
    probe_2d("x≠0", "", [0.0, 1.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d("x≠0", "", [0.5, 1.0], 2, INTERIOR, true, 0.5, d);
    probe_2d("x^2+y^2<=4∧x≠0", "", [0.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    // 薄い円（集合が境界そのもの）
    probe_2d("(x^2+y^2-1)^2<=0", "", [1.0, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("(x^2+y^2-1)^2<=0", "", [0.5, 0.0], 2, EXTERIOR, false, 0.5, d);
    // 定義域の縁: y ≤ √x の x = 0 の上（y < 0）は入る境界点。x < 0 は外点（式が定義されない）
    probe_2d("y<=sqrt(x)", "", [0.0, -1.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("y<=sqrt(x)", "", [-1.0, -1.0], 2, EXTERIOR, false, 1.0, d);
    probe_2d("y<=sqrt(x)", "", [1.0, -1.0], 2, INTERIOR, true, 1.0, d);
    // 極 x = 0 の上は入らない境界点
    probe_2d("y<=1/x", "", [0.0, 1.0], 2, BOUNDARY, false, 0.0, d);
    // 左半分だけ開いた円板: 右の弧は入る・左の弧は入らない。y 軸の上の中は内点（かたまりの継ぎ目は境界でない）
    let half = "(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)";
    probe_2d(half, "", [1.0, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d(half, "", [-1.0, 0.0], 2, BOUNDARY, false, 0.0, d);
    probe_2d(half, "", [0.0, 0.5], 2, INTERIOR, true, 0.5, d);
    // 開いた円板と閉じた円板の和の黒丸（破線の交点で、集合に入る）
    probe_2d("x^2+y^2<1∨(x-1)^2+y^2<=1", "", [0.5, 3f64.sqrt() / 2.0], 2, BOUNDARY, true, 0.0, d);
    // ∂A（円環の境界 = 2 つの円。閉集合）: 円の上は入る境界点、円の間は外点
    probe_2d("∂A", ANNULUS_DEF, [1.0, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("∂A", ANNULUS_DEF, [1.5, 0.0], 2, EXTERIOR, false, 0.5, d);
    // 閉包・内部
    probe_2d("@cl(A)", ANNULUS_DEF, [1.0, 0.0], 2, BOUNDARY, true, 0.0, d);
    probe_2d("A^(°)", ANNULUS_DEF, [2.0, 0.0], 2, BOUNDARY, false, 0.0, d);
}

/// 距離の種類（d₂・d∞・d₁）。単位円板の (0.5, 0.5) から円まで: d₂ = 1 − 1/√2、
/// d∞ = 1/√2 − 1/2（p を中心にした正方形の角 (0.5+s, 0.5+s) が円に触れる）、d₁ = (√3 − 1)/2（ひし形の頂点 (0.5+r, 0.5) が円に触れる）。
/// どの距離でも内点・境界点・外点は同じ
#[test]
fn probe_distances_by_metric() {
    let d = 2e-3;
    let h = 0.5f64.sqrt();
    probe_2d("x^2+y^2<=1", "", [0.5, 0.5], 2, INTERIOR, true, 1.0 - h, d);
    probe_2d("x^2+y^2<=1", "", [0.5, 0.5], 0, INTERIOR, true, h - 0.5, d);
    probe_2d("x^2+y^2<=1", "", [0.5, 0.5], 1, INTERIOR, true, (3f64.sqrt() - 1.0) / 2.0, d);
    // 外点・境界点でも、距離の種類によらず同じ判定
    for metric in [2, 1, 0] {
        probe_2d("x^2+y^2<=1", "", [2.0, 0.0], metric, EXTERIOR, false, 1.0, d);
        probe_2d("x^2+y^2<1", "", [0.0, 1.0], metric, BOUNDARY, false, 0.0, d);
        // 正方形の角 (1,1) まで: d₂ = √2、d₁ = 2、d∞ = 1
        let corner = match metric {
            2 => 2f64.sqrt(),
            1 => 2.0,
            _ => 1.0,
        };
        probe_2d("0<=x<=1,0<=y<=1", "", [2.0, 2.0], metric, EXTERIOR, false, corner, d);
    }
    // 線分までの距離（d∞・d₁ は折れ目で最小）
    use graph_core::boundary::probe::{segment_distance, METRIC_MAX, METRIC_TAXI};
    let seg = |p: [f64; 2], m| segment_distance([p[0], p[1], 0.0], [0.0, 0.0, 0.0], [2.0, 1.0, 0.0], m);
    assert!((seg([1.0, 1.0], METRIC_MAX) - 1.0 / 3.0).abs() < 1e-12, "{}", seg([1.0, 1.0], METRIC_MAX));
    assert!((seg([1.0, 1.0], METRIC_TAXI) - 0.5).abs() < 1e-12, "{}", seg([1.0, 1.0], METRIC_TAXI));
    assert!((seg([3.0, 1.0], METRIC_MAX) - 1.0).abs() < 1e-12);
}

/// 欄: 定義した点の名前・パラメータ（使ったパラメータは used_params に入る）・空欄は原点と 0.5・誤りは説明に出して図形は描く
#[test]
fn probe_fields() {
    let (info, _) = probe_in("x^2+y^2<=1", "P = (2, 0)", "P\n1\n2", true, None);
    assert_eq!((info[0], info[1], info[3], info[5]), (2.0, 0.0, 1.0, EXTERIOR), "点の名前 P: {info:?}");
    let (info, m) = probe_in("x^2+y^2<=1", "", "(a,0)\na/2\n2", true, Some(1.0));
    assert_eq!((info[0], info[3], info[5]), (1.0, 0.5, BOUNDARY), "パラメータ a = 1: {info:?}");
    assert!(m.used_params().split(',').any(|n| n == "a"), "used_params {}", m.used_params());
    let (info, _) = probe_in("x^2+y^2<=1", "", "(a,0)\n0.5\n2", true, Some(0.999));
    assert_eq!(info[5], INTERIOR, "a = 0.999: {info:?}");
    let (info, _) = probe_in("x^2+y^2<=1", "", "(a,0)\n0.5\n2", true, Some(1.001));
    assert_eq!(info[5], EXTERIOR, "a = 1.001: {info:?}");
    let (info, _) = probe_in("x^2+y^2<=1", "", "\n\n", true, None);
    assert_eq!((info[0], info[1], info[3], info[4], info[5]), (0.0, 0.0, 0.5, 2.0, INTERIOR), "空欄: {info:?}");
    for bad in ["(1,0)\n-1\n2", "(1,0,0,0)\n0.5\n2", "(1,\n0.5\n2"] {
        let (info, m) = probe_in("x^2+y^2<=1", "", bad, true, None);
        assert!(info.is_empty(), "{bad:?}: {info:?}");
        assert!(m.kind().contains("点を調べる"), "{bad:?}: 説明 {}", m.kind());
    }
    // 調べない行・次の 1 回には効かない
    let (info, m) = probe_in("x^2+y^2<=1", "", "", true, None);
    assert!(info.is_empty() && m.probe_available());
    graph_core::boundary_style(false, false, "(0,0)\n0.5\n2", 0);
    let _ = draw("x^2+y^2<=1", "", true);
    let m = draw("x^2+y^2<=1", "", true);
    assert!(m.set_probe().is_empty(), "2 回目にも結果がある");
    // 領域でない行では使えない
    let (info, m) = probe_in("y=x^2", "", "(0,0)\n0.5\n2", true, None);
    assert!(info.is_empty() && !m.probe_available());
}

/// 球と集合の重なり B(p, ε) ∩ V（2D）の面積
#[test]
fn probe_ball_overlap() {
    let fill = |src: &str, probe: &str| {
        graph_core::boundary_style(false, false, probe, 0);
        let mut m = draw(src, "", true);
        outside_area(&m.take_set_probe_fill())
    };
    // 中の点: 球まるごと（円 π/4・正方形 1・ひし形 1/2）
    for (metric, want) in [(2, PI / 4.0), (0, 1.0), (1, 0.5)] {
        let a = fill("x^2+y^2<=1", &format!("(0,0)\n0.5\n{metric}"));
        assert!((a - want).abs() < 0.01 * want, "d{metric}: 重なり {a}（正解 {want}）");
    }
    // 境界点 (1,0) の半径 0.5 の円と単位円板の重なり（レンズ形）
    let lens = 0.25 * 0.25f64.acos() + 0.875f64.acos() - 0.5 * 0.9375f64.sqrt();
    let a = fill("x^2+y^2<=1", "(1,0)\n0.5\n2");
    assert!((a - lens).abs() < 0.02 * lens, "レンズ {a}（正解 {lens}）");
    // 外点で、球が集合に届かない: 重なりなし
    assert_eq!(fill("x^2+y^2<=1", "(2.5,0)\n0.5\n2"), 0.0);
}

/// 3D: 点と球（面までの距離は、境界の面のメッシュの頂点までの最小。近似）
#[test]
fn probe_in_3d() {
    let check = |src: &str, p: [f64; 3], place: f64, member: bool, dist: f64| {
        let (info, m) = probe_in(src, "", &format!("({},{},{})\n0.5\n2", p[0], p[1], p[2]), false, None);
        assert!(m.probe_available(), "{src}");
        assert_eq!(info.len(), 10, "{src} {p:?}: {info:?}");
        assert_eq!((info[5], info[7] == 1.0, info[8], info[9]), (place, member, 3.0, 1.0), "{src} {p:?}: {info:?}");
        if dist >= 0.0 {
            assert!((info[6] - dist).abs() < 0.03, "{src} {p:?}: 面までの距離 {}（正解 {dist}）", info[6]);
        }
    };
    check("x^2+y^2+z^2<=1", [0.0, 0.0, 0.0], INTERIOR, true, 1.0);
    check("x^2+y^2+z^2<=1", [1.0, 0.0, 0.0], BOUNDARY, true, 0.0);
    check("x^2+y^2+z^2<=1", [0.0, 2.0, 0.0], EXTERIOR, false, 1.0);
    check("x^2+y^2+z^2<1", [0.0, 0.0, 1.0], BOUNDARY, false, 0.0);
    check("1<x^2+y^2+z^2<=4", [0.0, 0.0, 0.0], EXTERIOR, false, 1.0);
    check("0<x^2+y^2+z^2<=1", [0.0, 0.0, 0.0], BOUNDARY, false, -1.0);
    // 2 成分の点は 3D では誤り
    let (info, m) = probe_in("x^2+y^2+z^2<=1", "", "(1,0)\n0.5\n2", false, None);
    assert!(info.is_empty() && m.kind().contains("点を調べる"), "{info:?} {}", m.kind());
}

// ---------------------------------------------------------------- PT2: 連結成分の数と色分け

/// 連結成分を数えた結果（`set_components` の並び: [成分, 穴, 端で切れた成分, 小さすぎる部分, 横の升, 縦の升]）と、成分ごとの色の画像。
/// 表示範囲は ±r（2D）。パラメータ a の値も渡せる。`flags` = 1 は動かしている間（細かくしない）
fn components_in(src: &str, defs: &str, r: f64, a: Option<f64>, flags: u32) -> (Vec<f64>, MeshResult) {
    graph_core::boundary_style(false, true, "", 0);
    definitions(defs);
    let (names, values) = match a {
        Some(v) => ("a", vec![v, 0.0]),
        None => ("", vec![]),
    };
    let dom = [-r, r, -r, r, -r, r];
    let m = plot(src, &dom, 150, 80, "t", &[0.0, 5.0], names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, flags)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    (m.set_components(), m)
}

/// 完了の条件の表（PT2）: 成分・穴・端で切れた成分の数
#[test]
fn components_table() {
    // (式, 定義, 表示範囲 ±r, 成分, 穴, 端で切れた成分)
    let rows: &[(&str, &str, f64, f64, f64, f64)] = &[
        ("x^2+y^2<=1", "", 3.0, 1.0, 0.0, 0.0),
        ("x^2+y^2<1", "", 3.0, 1.0, 0.0, 0.0),
        ("1<x^2+y^2<=4", "", 3.0, 1.0, 1.0, 0.0),
        ("A∖B", RING_DEFS, 3.0, 1.0, 1.0, 0.0),
        ("⦃(x,y)∣1<x^2+y^2<=4⦄", "", 3.0, 1.0, 1.0, 0.0),
        ("(x-1.5)^2+y^2<=1∨(x+1.5)^2+y^2<=1", "", 3.0, 2.0, 0.0, 0.0),
        // 切れ目で分かれる（升の中心は x = 0 に乗らないが、切れ目の線を横切るつながりを切る）
        ("x^2+y^2<=1,x≠0", "", 3.0, 2.0, 0.0, 0.0),
        // 切れ目の輪: 円板から円を抜くと、中の円板と外の輪の 2 個・穴 1 個（抜いた円が穴）
        ("x^2+y^2<=4,x^2+y^2≠1", "", 3.0, 2.0, 1.0, 0.0),
        // 端で切れる成分。±3 では x > 0, y > 0 と x < 0, y < 0 の 2 個（文書の「4 個」は ±3 では誤り。0 章）
        ("sin(x)sin(y)>0", "", 3.0, 2.0, 0.0, 2.0),
        // ±5 では 8 個（−π < x < 0 と 0 < x < π の 2 × 2 の 2 個は端に触れない）
        ("sin(x)sin(y)>0", "", 5.0, 8.0, 0.0, 6.0),
        // 全体と空集合
        ("y^2>=0", "", 3.0, 1.0, 0.0, 1.0),
        ("x^2+y^2<0", "", 3.0, 0.0, 0.0, 0.0),
        // 角を除いた正方形・点を抜いた円板（点は升に乗らないので穴に数えない。近似）
        ("0<=x<=1,0<=y<=1,¬(x=0∧y=0)", "", 3.0, 1.0, 0.0, 0.0),
        ("0<x^2+y^2<=1", "", 3.0, 1.0, 0.0, 0.0),
        // 穴 2 個の板
        ("x^2/4+y^2<=2,(x-1)^2+y^2>=0.25,(x+1)^2+y^2>=0.25", "", 3.0, 1.0, 2.0, 0.0),
    ];
    for &(src, defs, r, count, holes, cut) in rows {
        let (info, m) = components_in(src, defs, r, None, 0);
        assert!(m.components_available(), "{src}");
        assert_eq!(info.len(), 6, "{src}: {info:?}");
        assert_eq!((info[0], info[1], info[2], info[3]), (count, holes, cut, 0.0), "{src}（±{r}）: {info:?}");
        assert_eq!((info[4], info[5]), (512.0, 512.0), "{src}");
    }
}

/// 成分ごとの色の画像: 分類の画像（番号 0〜7・その他 −3・集合の外 NaN）で、升の数は 512 × 512（動かしている間は 128 × 128）
#[test]
fn components_raster() {
    let (info, mut m) = components_in("(x-1.5)^2+y^2<=1∨(x+1.5)^2+y^2<=1", "", 3.0, None, 0);
    assert_eq!(info[0], 2.0);
    let ri = m.raster_info();
    assert_eq!(ri, vec![0.0, 512.0, 512.0, -3.0, 3.0, -3.0, 3.0, 1.0]);
    let data = m.take_raster();
    assert_eq!(data.len(), 512 * 512);
    let at = |x: f64, y: f64| {
        let (i, j) = (((x + 3.0) / 6.0 * 512.0) as usize, ((y + 3.0) / 6.0 * 512.0) as usize);
        data[j * 512 + i]
    };
    // 真ん中からの距離が同じなら、左の円板が先（左下から行ごとに見て、最初の升が先）
    assert_eq!((at(-1.5, 0.0), at(1.5, 0.0)), (0.0, 1.0));
    assert!(at(0.0, 0.0).is_nan() && at(2.9, 2.9).is_nan());
    let mut area = [0usize; 2];
    for v in &data {
        if *v == 0.0 || *v == 1.0 {
            area[*v as usize] += 1;
        }
    }
    let cell = (6.0f64 / 512.0).powi(2);
    for a in area {
        assert!((a as f64 * cell - PI).abs() < 0.02 * PI, "面積 {}", a as f64 * cell);
    }
    // 9 個目からは「その他」（−3）: 3 × 3 の 9 個の小さい円板
    let (info, mut m) = components_in("(mod(x+1,2)-1)^2+(mod(y+1,2)-1)^2<=0.25", "", 3.0, None, 0);
    assert_eq!(info[0], 9.0, "{info:?}");
    let data = m.take_raster();
    assert!(data.iter().any(|v| *v == -3.0) && data.iter().any(|v| *v == 7.0) && !data.iter().any(|v| *v >= 8.0));
    // 色は真ん中に近い成分から: 原点の円板が 0、隅の 4 つ（(±2, ±2)）は 9 個目以降で「その他」
    assert_eq!((data[256 * 512 + 256], data[(256 + 171) * 512 + 256 + 171]), (0.0, -3.0));
    // 動かしている間（細かくしない）は 128 × 128
    let (info, mut m) = components_in("x^2+y^2<=1", "", 3.0, None, 1);
    assert_eq!((info[0], info[4], info[5]), (1.0, 128.0, 128.0));
    assert_eq!(m.take_raster().len(), 128 * 128);
}

/// 2 つの円板が近づいて重なると 2 個 → 1 個（中心の距離のスライダー a）
#[test]
fn components_merge_when_discs_overlap() {
    let src = "(x-a/2)^2+y^2<=1∨(x+a/2)^2+y^2<=1";
    for (a, want) in [(3.0, 2.0), (2.1, 2.0), (1.9, 1.0), (1.0, 1.0), (0.0, 1.0)] {
        let (info, _) = components_in(src, "", 3.0, Some(a), 0);
        assert_eq!(info[0], want, "a = {a}: {info:?}");
    }
    // 小さすぎる部分（升 4 個以下）は別に数える: 半径 0.006 の円板（升の幅 6/512 ≈ 0.0117 の半分ほど）
    let (info, _) = components_in("x^2+y^2<=1∨(x-2.5)^2+(y-2.5)^2<=0.0001", "", 3.0, None, 0);
    assert_eq!((info[0], info[3]), (1.0, 1.0), "{info:?}");
}

/// 次の 1 回だけ効く・3D と曲線の集合・境界だけの行では数えない
#[test]
fn components_only_when_asked() {
    let (info, _) = components_in("x^2+y^2<=1", "", 3.0, None, 0);
    assert_eq!(info[0], 1.0);
    let mut m = draw("x^2+y^2<=1", "", true);
    assert!(m.set_components().is_empty() && m.raster_info().is_empty() && m.take_raster().is_empty());
    assert!(m.components_available());
    // 3D 表示
    graph_core::boundary_style(false, true, "", 0);
    let m = draw("x^2+y^2<=1", "", false);
    assert!(m.set_components().is_empty() && m.raster_info().is_empty() && !m.components_available());
    // 境界だけの行（∂A）は数えない（升より細い）
    let (info, m) = components_in("∂A", RING_DEFS, 3.0, None, 0);
    assert!(info.is_empty() && !m.components_available(), "{info:?}");
    // 閉包は中身の塗りで数える
    let (info, _) = components_in("@cl(⦃(x,y)∣x^2+y^2<=1,x≠0⦄)", "", 3.0, None, 0);
    assert_eq!(info[0], 1.0, "閉包: {info:?}");
}

/// 時間（PT2 の完了の条件）: 512 × 512 で 15 ms 以内（成分の数え方だけ。3 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn components_are_fast() {
    for src in ["1<x^2+y^2<=4", "(x-1.5)^2+y^2<=1∨(x+1.5)^2+y^2<=1", "sin(x)sin(y)>0"] {
        let set = scene_in(src, &["x", "y"]);
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let c = graph_core::boundary::components_2d(&set, [-3.0, 3.0, -3.0, 3.0], 512, 512, &[]);
                assert!(c.count > 0);
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        eprintln!("連結成分 {src}: {best:.2} ms");
        assert!(best < 15.0, "{src}: {best:.1} ms");
    }
}

// ---------------------------------------------------------------- BD4: 3D の面の型

/// 3D の絵（`flags` は `plot` の印。8192 は位相を調べる）
fn solid_with(src: &str, defs: &str, flags: u32) -> MeshResult {
    definitions(defs);
    plot(src, &DOM, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, flags)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 面の型と関係の無い式は、型を使っても使わなくても同じメッシュ（BD4 の完了の条件: 三角形の数が前と ±1 %。ここでは全く同じ）
#[test]
fn faces_unchanged_where_types_do_not_matter() {
    graph_core::mesh::set_fixed_timing(true);
    for src in [
        "x^2+y^2+z^2<=4",
        "x^2+y^2+z^2<4",
        "1<=x^2+y^2+z^2<=4",
        "1/x<=z",
        "x^2+y^2<=1,0<=z<=x^3+y^3",
        "1<=x^2+y^2+z^2<=1.0001",
        "abs(x)<=2,abs(y)<=2,abs(z)<=2",
        "(x^2+y^2+z^2-1)^2<=0",
        "0<=x*y<=x,z<=1",
    ] {
        graph_core::boundary::faces::set_face_types(false);
        let before = solid(src);
        graph_core::boundary::faces::set_face_types(true);
        let after = solid(src);
        assert!(!before.indices().is_empty(), "{src}: 面が無い");
        assert_eq!(before.indices(), after.indices(), "{src}: 三角形 {} → {}", before.indices().len() / 3, after.indices().len() / 3);
        assert_eq!(before.positions(), after.positions(), "{src}: 頂点");
    }
    graph_core::mesh::set_fixed_timing(false);
}

/// 型で捨てる面: z² ≥ 0（全体）・z² < 0（空）の z = 0、和集合の継ぎ目。残す面: 切れ目 z² > 0、薄い球面
#[test]
fn faces_dropped_and_kept_by_type() {
    assert_eq!(solid("z^2<0").indices().len(), 0, "空集合の z = 0");
    // 切れ目 (1,0,1)（V から抜いた面）は残す（面は表示範囲の 1 マス外まで作り、端は描く側で切る）
    let a = area(&solid("z^2>0"));
    assert!(a > 0.99 * 36.0 && a < 6.2 * 6.2, "z² > 0 の z = 0: {a}");
    // 和集合の継ぎ目（x = 0 の円板）は描かない: 球面だけ
    for src in ["(x^2+y^2+z^2<=1∧x>=0)∨(x^2+y^2+z^2<=1∧x<0)", "(x^2+y^2+z^2<=1∧x>=0)∨(x^2+y^2+z^2<1∧x<0)"] {
        let a = area(&solid(src));
        assert!((a - 4.0 * PI).abs() < 0.01 * 4.0 * PI, "{src}: {a}（球面 4π）");
    }
    let a = area(&solid("(x^2+y^2+z^2-1)^2<=0"));
    assert!((a - 4.0 * PI).abs() < 0.01 * 4.0 * PI, "薄い球面: {a}");
}

/// 定義域の縁の面は、ほかの不等式の面と重ねない（x ≥ 0 の x = 0 で描く）。√ の外の式の縁は、領域に接する所だけ
#[test]
fn domain_edges_in_3d() {
    // x = 0 の面（z ≤ 0 の所、6 × 3 = 18）が 1 枚だけ
    let m = solid("x>=0,z<=sqrt(x)");
    let (pos, idx) = (m.positions(), m.indices());
    let on_wall: f64 = idx
        .chunks_exact(3)
        .filter(|t| t.iter().all(|&k| (pos[k as usize * 3] as f64).abs() < 1e-4))
        .map(|t| {
            let p = |k: u32| [pos[k as usize * 3] as f64, pos[k as usize * 3 + 1] as f64, pos[k as usize * 3 + 2] as f64];
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
        })
        .sum();
    assert!((on_wall - 18.0).abs() < 0.02 * 18.0, "x = 0 の面の面積 {on_wall}（18）");
    // 定義域の縁が領域に接しない式（√x + 1 ≤ 0 は空）は描かない
    assert_eq!(solid("sqrt(x)+1<=0").indices().len(), 0);
}

/// 殻 1 ≤ r² ≤ 4 の ∂（BD0 の 3 の表）: 面積 20π ± 1 %、U0 で成分 2 つ・どちらも χ = 2。端のふたは作らない
#[test]
fn boundary_of_shell_in_3d() {
    for (src, defs) in [("∂⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄", ""), ("∂A", "A = ⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄")] {
        let mut m = solid_with(src, defs, 8192);
        let a = area(&m);
        assert!((a - 20.0 * PI).abs() < 0.01 * 20.0 * PI, "{src}: 面積 {a}（20π）");
        assert!(m.kind().contains("集合の境界（面）"), "{src}: {}", m.kind());
        assert!(m.topology_available(), "{src}: 位相を測れない");
        let t = m.topology();
        assert_eq!(t.len(), 16, "{src}: 成分 {t:?}");
        for c in t.chunks_exact(8) {
            assert_eq!((c[3], c[4]), (2.0, 0.0), "{src}: χ・縁 {c:?}");
        }
        assert!(m.take_field().is_none(), "{src}: 端のふたの元がある");
    }
}

/// 閉包・内部は V と同じ絵で、文で含む・含まないを示す。V の行は、含む面と含まない面が混ざれば「境界の一部を含みません」
#[test]
fn closure_interior_notes_in_3d() {
    let defs = "A = ⦃(x,y,z)∣1<x^2+y^2+z^2<=4⦄";
    for (src, label, note) in [("@cl(A)", "閉包", "境界をすべて含みます"), ("A^(°)", "内部", "境界を含みません"), ("@ext(A)", "外部", "境界を含みません")] {
        let m = solid_with(src, defs, 0);
        let a = area(&m);
        assert!((a - 20.0 * PI).abs() < 0.01 * 20.0 * PI, "{src}: 面積 {a}（20π）");
        assert!(m.kind().contains(label) && m.kind().contains(note), "{src}: {}", m.kind());
    }
    for src in ["x^2+y^2+z^2<=4,z<1", "(x^2+y^2+z^2<1∧x<0)∨(x^2+y^2+z^2<=1∧x>=0)", "A"] {
        let m = solid_with(src, defs, 0);
        assert!(m.kind().contains("境界の一部を含みません"), "{src}: {}", m.kind());
    }
    for src in ["x^2+y^2+z^2<=4", "x^2+y^2+z^2<4", "⦃(x,y,z)∣x^2+y^2+z^2<=4⦄"] {
        let m = solid_with(src, "", 0);
        assert!(!m.kind().contains("含"), "{src}: {}", m.kind());
    }
}

/// ∂ の面: 定義域の縁（z ≤ √x の x = 0 の壁）・入れ子（閉包から内部を除く）・表示範囲の中に境界が無い
#[test]
fn boundary_faces_in_3d() {
    let m = solid_with("∂⦃(x,y,z)∣z<=sqrt(x)⦄", "", 0);
    let wall = m.positions().chunks_exact(3).filter(|p| (p[0] as f64).abs() < 0.05 && (p[2] as f64) < -0.5).count();
    assert!(wall > 0, "∂ に x = 0 の壁が無い");
    let defs = "A = ⦃(x,y,z)∣1<x^2+y^2+z^2<=4⦄";
    let a = area(&solid_with("@cl(A)∖A^(°)", defs, 0));
    assert!((a - 20.0 * PI).abs() < 0.01 * 20.0 * PI, "閉包 ∖ 内部: {a}（20π）");
    let m = solid_with("∂⦃(x,y,z)∣x^2+y^2+z^2<=100⦄", "", 0);
    assert!(m.indices().is_empty() && m.kind().contains("表示範囲の中に境界はありません"), "{}", m.kind());
}

/// 時間（BD4 の完了の条件）: 球・殻の 3D の描画が、型を使わないときの 1.15 倍以下（5 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn typed_faces_are_fast() {
    graph_core::mesh::set_fixed_timing(true);
    for src in ["x^2+y^2+z^2<=4", "1<=x^2+y^2+z^2<=4"] {
        let best = |on: bool| {
            graph_core::boundary::faces::set_face_types(on);
            (0..5)
                .map(|_| {
                    let t = std::time::Instant::now();
                    solid(src);
                    t.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::INFINITY, f64::min)
        };
        let (before, after) = (best(false), best(true));
        eprintln!("{src}: {before:.1} → {after:.1} ms");
        assert!(after <= 1.15 * before + 1.0, "{src}: {before:.1} → {after:.1} ms");
    }
    graph_core::boundary::faces::set_face_types(true);
    graph_core::mesh::set_fixed_timing(false);
}

// ---------------------------------------------------------------- PT3: 集積点・孤立点と、曲線の閉包

/// set_accumulation の並びを読んだもの: (種類, 様子, 項の数, 集積点 (点, 集合に入るか))
fn accumulation(m: &MeshResult) -> (i32, i32, usize, Vec<([f64; 3], bool)>) {
    let a = m.set_accumulation();
    assert!(a.len() >= 6, "set_accumulation が無い: {a:?}");
    let k = a[5] as usize;
    let pts = if a[0] == 3.0 { Vec::new() } else { (0..k).map(|i| ([a[6 + 4 * i], a[7 + 4 * i], a[8 + 4 * i]], a[9 + 4 * i] == 1.0)).collect() };
    (a[0] as i32, a[1] as i32, a[2] as usize, pts)
}

/// 点の数（[p, p, NaN] の並び）
fn dots(m: &mut MeshResult) -> usize {
    m.take_positions().chunks_exact(9).filter(|c| c[0].is_finite()).count()
}

fn near_point(p: [f64; 3], q: [f64; 2], tol: f64) -> bool {
    (p[0] - q[0]).abs() <= tol && (p[1] - q[1]).abs() <= tol
}

/// 完了の条件: 1/n は 2,000 個・集積点 (0, 0)（10⁻⁶）が白丸、閉包の行は塗った丸。(−1)ⁿ(1 + 1/n) は 2 個
#[test]
fn accumulation_points_of_sequences() {
    let mut m = draw("⦃(1/n,0)∣n∈ℕ⦄", "", true);
    let (kind, status, terms, pts) = accumulation(&m);
    assert_eq!((kind, status, terms), (1, 1, 2000));
    assert!(pts.len() == 1 && near_point(pts[0].0, [0.0, 0.0], 1e-6) && !pts[0].1, "{pts:?}");
    assert_eq!(dots(&mut m), 2000);
    let holes = m.take_holes();
    assert!(holes.len() == 3 && holes.iter().all(|v| v.abs() < 1e-6), "白丸 {holes:?}");
    assert!(m.take_marks().is_empty());
    // 閉包の行（名前を付けた集合でも）
    for (src, defs) in [("@cl(⦃(1/n,0)∣n∈ℕ⦄)", ""), ("conj(A)", "A = ⦃(1/n,0)∣n∈ℕ⦄")] {
        let mut m = draw(src, defs, true);
        let (kind, status, _, pts) = accumulation(&m);
        assert_eq!((kind, status, pts.len()), (2, 1, 1), "{src}");
        let marks = m.take_marks();
        assert!(marks.len() == 3 && marks.iter().all(|v| v.abs() < 1e-6), "{src}: 塗った丸 {marks:?}");
        assert!(m.take_holes().is_empty(), "{src}");
    }
    // 集積点 2 個
    let (_, status, _, pts) = accumulation(&draw("⦃((-1)^n*(1+1/n),0)∣n∈ℕ⦄", "", true));
    assert_eq!((status, pts.len()), (1, 2), "{pts:?}");
    assert!(pts.iter().any(|p| near_point(p.0, [1.0, 0.0], 1e-6)) && pts.iter().any(|p| near_point(p.0, [-1.0, 0.0], 1e-6)), "{pts:?}");
    // 数直線の点の列
    let (_, status, _, pts) = accumulation(&draw("⦃1/n∣n∈ℕ⦄", "", true));
    assert!(status == 1 && pts.len() == 1 && pts[0].0[0].abs() < 1e-6, "{pts:?}");
    // ℤ（両方の向き）: 0 の両側から集まる 1 点
    let (_, status, terms, pts) = accumulation(&draw("⦃(1/n,0)∣n∈ℤ,n≠0⦄", "", true));
    assert!(status == 1 && terms == 2000 && pts.len() == 1 && near_point(pts[0].0, [0.0, 0.0], 1e-6), "{status} {terms} {pts:?}");
}

/// 本当の集積点を落とさない: 周期の無い列（升でまとめる道）・集合に入る集積点・遅い（1/√n）収束
#[test]
fn accumulation_points_are_not_missed() {
    let (_, status, _, pts) = accumulation(&draw("⦃((-1)^floor(sqrt(n))+1/n,0)∣n∈ℕ⦄", "", true));
    assert_eq!((status, pts.len()), (1, 2), "{pts:?}");
    assert!(pts.iter().all(|p| (p.0[0].abs() - 1.0).abs() < 1e-3 && p.0[1].abs() < 1e-9), "{pts:?}");
    // 偶数の項はちょうど 0: 集積点 0 は集合に入る（白丸でなく、画面が二重の丸にする）
    let mut m = draw("⦃(mod(n,2)/n,0)∣n∈ℕ⦄", "", true);
    let (_, status, _, pts) = accumulation(&m);
    assert!(status == 1 && pts.len() == 1 && near_point(pts[0].0, [0.0, 0.0], 1e-9) && pts[0].1, "{pts:?}");
    assert!(m.take_holes().is_empty());
    let (_, status, _, pts) = accumulation(&draw("⦃(1/sqrt(n),1/n)∣n∈ℕ⦄", "", true));
    assert!(status == 1 && pts.len() == 1 && near_point(pts[0].0, [0.0, 0.0], 1e-6), "{status} {pts:?}");
    // 2 つ目の成分だけが振動して縮む（螺旋）
    // （周期の部分列が収まらないので、群れの外挿で推定する。精度は 1e-4 ほど）
    let (_, status, _, pts) = accumulation(&draw("⦃(cos(n)/n,sin(n)/n)∣n∈ℕ⦄", "", true));
    assert!(status == 1 && pts.len() == 1 && near_point(pts[0].0, [0.0, 0.0], 1e-4), "{status} {pts:?}");
}

/// 偽の集積点を出さない: 遠くへ行く・区間を埋める・とても遅い収束・有限個を繰り返す・有限集合
#[test]
fn false_accumulation_points_are_not_reported() {
    for (src, want) in [
        ("⦃(n,0)∣n∈ℕ⦄", 2),
        ("⦃(n,0)∣n∈ℤ⦄", 2),
        ("⦃(n,sin(n))∣n∈ℕ⦄", 2),
        ("⦃(sin(n),0)∣n∈ℕ⦄", 4),
        ("⦃(cos(n),sin(n))∣n∈ℕ⦄", 4),
        ("⦃(1/log(n),0)∣n∈ℕ,n>=2⦄", 4),
        ("⦃(sin(n),1/n)∣n∈ℕ⦄", 4),
        ("⦃((-1)^n,0)∣n∈ℕ⦄", 3),
        ("⦃(mod(n,3),0)∣n∈ℕ⦄", 3),
        ("⦃(1/n,1/n^2)∣n∈ℕ,n<=50⦄", 0),
    ] {
        let mut m = draw(src, "", true);
        let (_, status, _, pts) = accumulation(&m);
        assert_eq!(status, want, "{src}: {pts:?}");
        assert!(pts.is_empty(), "{src}: {pts:?}");
        assert!(m.take_holes().is_empty() && m.take_marks().is_empty(), "{src}");
    }
    // 有限集合は条件の範囲の点だけ
    let mut m = draw("⦃(1/n,1/n^2)∣n∈ℕ,n<=50⦄", "", true);
    assert_eq!(dots(&mut m), 50);
}

/// 項の数（⚙）: 上の端が無い列は設定の数。上の端のある範囲がそれより広ければ打ち切る
#[test]
fn number_of_terms_follows_the_setting() {
    graph_core::boundary_style(false, false, "", 100);
    let mut m = draw("⦃(1/n,0)∣n∈ℕ⦄", "", true);
    assert_eq!(dots(&mut m), 100);
    // 次の 1 回だけ効く
    let mut m = draw("⦃(1/n,0)∣n∈ℕ⦄", "", true);
    assert_eq!(dots(&mut m), 2000);
    graph_core::boundary_style(false, false, "", 100);
    let m = draw("⦃(1/n,0)∣n∈ℕ,n<=500⦄", "", true);
    let a = m.set_accumulation();
    assert!(a[1] == 0.0 && a[2] == 100.0 && a[3] == 1.0, "{a:?}");
    // 3D 表示でも同じ（集合に入る集積点は塗った丸）
    let mut m = draw("⦃(mod(n,2)/n,0,0)∣n∈ℕ⦄", "", false);
    let (_, status, _, pts) = accumulation(&m);
    assert!(status == 1 && pts.len() == 1 && pts[0].1);
    assert_eq!(m.take_marks().len(), 3);
}

/// 整数の座標の点の集合（x・y・z を添字にした行）・数列の行は今までどおり（表示範囲の中の点）
#[test]
fn integer_coordinates_and_sequence_rows_unchanged() {
    let m = draw("⦃(x,y)∣x∈ℤ,y=x^2⦄", "", true);
    assert!(m.set_accumulation().is_empty());
    let m = draw("a_(n) = 1/n", "a_(n) = 1/n", true);
    assert!(m.set_accumulation().is_empty());
}

/// 曲線の閉包（完了の条件）: sin(1/x) は線分 (0, −1)–(0, 1)、x sin(1/x) は点 (0, 0)、sin(1/x)/x は求められない
#[test]
fn closure_of_curves() {
    let end = |m: &MeshResult| -> Vec<[f64; 7]> {
        let a = m.set_accumulation();
        assert_eq!(a[0], 3.0, "{a:?}");
        (0..a[5] as usize).map(|i| std::array::from_fn(|k| a[6 + 7 * i + k])).collect()
    };
    let mut m = draw("@cl(⦃(x,sin(1/x))∣0<x<=1⦄)", "", true);
    let e = end(&m);
    assert_eq!(e.len(), 1, "{e:?}");
    let [what, x1, y1, _, x2, y2, _] = e[0];
    assert_eq!(what, 2.0);
    assert!(x1 == 0.0 && x2 == 0.0 && (y1 + 1.0).abs() < 1e-3 && (y2 - 1.0).abs() < 1e-3, "{e:?}");
    // 推定の誤差より細かい桁は丸める（文は {0} × [−1, 1]。−0.999999 と出さない）
    assert!(y1 == -1.0 && y2 == 1.0, "{e:?}");
    assert!(m.kind().contains("曲線の閉包"), "{}", m.kind());
    // 線分は曲線と同じ線で足す（x = 0 の上に y = ±1 の近くの点）
    let pos = m.take_positions();
    let on = |y: f32| pos.chunks_exact(3).any(|p| p[0].abs() < 1e-6 && (p[1] - y).abs() < 2e-3);
    assert!(on(-1.0) && on(1.0));
    // 点
    let mut m = draw("@cl(⦃(x,x*sin(1/x))∣0<x<=1⦄)", "", true);
    let e = end(&m);
    assert!(e.len() == 1 && e[0][0] == 1.0 && e[0][1] == 0.0 && e[0][2] == 0.0, "{e:?}");
    assert_eq!(m.take_marks(), vec![0.0, 0.0, 0.0]);
    // 求められない
    let mut m = draw("@cl(⦃(x,sin(1/x)/x)∣0<x<=1⦄)", "", true);
    let e = end(&m);
    assert!(e.len() == 1 && e[0][0] == 3.0, "{e:?}");
    assert!(m.take_marks().is_empty());
    // 端が全部集合に入る閉じた曲線: 何も足さない
    let m = draw("@cl(⦃(cos(t),sin(t))∣0<=t<=2*pi⦄)", "", true);
    assert!(end(&m).is_empty(), "{:?}", end(&m));
    // 途中に定義されない点・≠ で抜いた点: 途中に加わるものは求められない
    for src in ["@cl(⦃(x,sin(1/x))∣-1<=x<=1⦄)", "@cl(⦃(x,x^2)∣-1<=x<=1,x≠0⦄)"] {
        let e = end(&draw(src, "", true));
        assert!(e.iter().any(|e| e[0] == 5.0), "{src}: {e:?}");
    }
    // 遠くへ行く端（t → ∞）には何も足さない。もう一方の開いた端は点
    let e = end(&draw("@cl(⦃(t,1/t)∣t>0⦄)", "", true));
    assert!(e.iter().any(|e| e[0] == 4.0), "{e:?}");
    // 閉包を描けない像集合は誤り
    let err = graph_core::equation::compile("@cl(⦃(u,v,u*v)∣0<u<1,0<v<1⦄)").err().unwrap_or_default();
    assert!(err.contains("像集合の閉包は"), "{err}");
}

/// 時間（完了の条件）: 項 2,000 個の行が 30 ms 以内（集積点の推定を含めて。3 回の最小）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn sequence_rows_are_fast() {
    for src in ["⦃(1/n,0)∣n∈ℕ⦄", "⦃((-1)^n*(1+1/n),0)∣n∈ℕ⦄", "⦃(sin(n),0)∣n∈ℕ⦄", "⦃((-1)^floor(sqrt(n))+1/n,0)∣n∈ℕ⦄"] {
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                draw(src, "", true);
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        eprintln!("{src}: {best:.1} ms");
        assert!(best <= 30.0, "{src}: {best:.1} ms");
    }
}

// ---------------------------------------------------------------- PT4 のサンプル

/// PT4 の 8（カントール集合）: 深さ n の塗りの長さ（x 方向）が $(2/3)^n$（±1 %、n = 6 は ±5 %）。
/// サンプルと同じ書き方（帯 $[0, 1] \times \mathbb R$ と、`\bigcap_{k=0}^{n-1}` で k 段目の真ん中の帯を除いた集合の共通部分。n はパラメータ）で、
/// 2D 表示の領域の道（線の種類が付く道。閉集合の判定が出る）に乗ることも見る。長さは塗りのメッシュの面積 ÷ 縦の幅。
///
/// **計画との違い**: 指示書はサンプルの表示範囲（x は −0.1〜1.1）のまま測るが、陰関数の細かさ 80（画面の既定）では、升（幅 0.015）より
/// 細いすき間（n = 5 で $3^{-5} = 0.0041$、n = 6 で 0.0014）が升の中に隠れて塗られる（n = 5 で 0.150・n = 6 で 0.111。細かさを
/// 400・960 にしても n = 6 は 0.116 のまま。`docs/debug-log.md`）。そこで、すき間が升 3 個ほどより細くなる n ≥ 5 は、
/// 拡大した表示範囲 $[0, 3^{-m}]$（$m = n - 4$）で測り、$2^m$ 倍する（$C_n$ は深さ m の $2^m$ 個の区間に同じ形で入る）
#[test]
fn cantor_set_length() {
    definitions("");
    let src = "⦃(x,y)∣0<=x<=1⦄ ∩ @bigcap(k; 0<=k<=n-1) ⦃(x,y)∣abs(mod(3^(k+1)x,3)-3/2)>=1/2⦄";
    for n in 0..=6 {
        let m = (n as i32 - 4).max(0);
        let w = 3f64.powi(-m);
        // 横は区間の両側に 1 割の余白。縦は横と同じ幅（升が正方形になるように）
        let dom = [-0.1 * w, 1.1 * w, -0.6 * w, 0.6 * w, -0.6, 0.6];
        let mesh = plot(src, &dom, 150, 80, "t", &[0.0, 5.0], "n", &[n as f64, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("n = {n} が描けない"));
        assert_eq!(mesh.set_info().first().copied(), Some(2.0), "n = {n}: 閉集合の判定");
        let got = area(&mesh) / (dom[3] - dom[2]) * 2f64.powi(m);
        let want = (2.0f64 / 3.0).powi(n);
        let tol = if n == 6 { 0.05 } else { 0.01 };
        eprintln!("n = {n}: 長さ {got:.5}（正解 {want:.5}）");
        assert!((got - want).abs() <= tol * want, "n = {n}: 長さ {got}（正解 {want}）");
    }
}

// ---------------------------------------------------------------- PT5（PT4 の続き）

/// 表示範囲・細かさ・パラメータ n を決めて描く（2D 表示）
fn draw_view(src: &str, defs: &str, dom: &[f64; 6], res: u32, n: f64) -> MeshResult {
    definitions(defs);
    plot(src, dom, 150, res, "t", &[0.0, 5.0], "n", &[n, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// PT5 の 1: 集合の書き方の中の ⋀・⋁（`@bigcap`・`@bigcup` を条件に書いたもの。LaTeX の `\bigwedge_{k=0}^{n-1}`・`\bigvee`）も展開し、
/// 集合の外に出した書き方（$\{\dots\}\cap\bigcap_k\{\dots\}$・$\bigcup_k\{\dots\}$）と同じ 2D の領域の道に乗る。
/// 前は `expand_big` が集合の中を開かず、像集合の道（塗りだけ。線の種類・開閉の判定が無い）になっていた。
/// 1 つ目は LaTeX `\left\{(x,y)\mid0\le x\le1,\ \bigwedge_{k=0}^{n-1}\left|\operatorname{mod}(3^{k+1}x,3)-\frac32\right|\ge\frac12\right\}` を変換した式
#[test]
fn big_and_or_inside_set_builder() {
    let dom = [-0.1, 1.1, -0.6, 0.6, -0.6, 0.6];
    let pairs = [
        (
            "⦃(x,y)∣0<=x<=1, @bigcap(k; 0<=k<=n-1) abs( mod (3^(k+1)x,3)-((3)/(2)))>=((1)/(2))⦄",
            "⦃(x,y)∣0<=x<=1⦄ ∩ @bigcap(k; 0<=k<=n-1) ⦃(x,y)∣abs(mod(3^(k+1)x,3)-3/2)>=1/2⦄",
        ),
        ("⦃(x,y)∣@bigcup(k; 0<=k<=n-1) (x-k/4)^2+y^2<1/16⦄", "@bigcup(k; 0<=k<=n-1) ⦃(x,y)∣(x-k/4)^2+y^2<1/16⦄"),
        // 点 ∈ 集合 の集合の中も
        (
            "(x,y)∈⦃(x,y)∣0<=x<=1, @bigcap(k; 0<=k<=n-1) abs(mod(3^(k+1)x,3)-3/2)>=1/2⦄",
            "⦃(x,y)∣0<=x<=1⦄ ∩ @bigcap(k; 0<=k<=n-1) ⦃(x,y)∣abs(mod(3^(k+1)x,3)-3/2)>=1/2⦄",
        ),
    ];
    for n in [1.0, 3.0] {
        for (inside, outside) in pairs {
            let (mut a, mut b) = (draw_view(inside, "", &dom, 80, n), draw_view(outside, "", &dom, 80, n));
            assert!(a.kind().contains("不等式の領域"), "{inside}（n = {n}）: {}", a.kind());
            assert_eq!(a.set_info(), b.set_info(), "{inside}（n = {n}）: 開閉の判定・境界の長さ");
            assert_eq!(area(&a), area(&b), "{inside}（n = {n}）: 塗りの面積");
            assert_eq!(length(&a.take_outline()), length(&b.take_outline()), "{inside}（n = {n}）: 実線");
            assert_eq!(length(&a.take_outline_dashed()), length(&b.take_outline_dashed()), "{inside}（n = {n}）: 破線");
        }
    }
    // カントール集合 n = 3 は閉集合で、長さ (2/3)³。円板の和は開集合
    let m = draw_view(pairs[0].0, "", &dom, 80, 3.0);
    assert_eq!(m.set_info()[0], 2.0, "{:?}", m.set_info());
    let len = area(&m) / 1.2;
    assert!((len - 8.0 / 27.0).abs() < 1e-3, "長さ {len}（正解 8/27）");
    assert_eq!(draw_view(pairs[1].0, "", &dom, 80, 3.0).set_info()[0], 1.0);
}

/// PT5 の 2: 点どうしの ≠（`(x,y)≠(1,1)`・定義した点の名前）は、差の長さ ≠ 0 として点を除く。角・辺の途中・円の上・内部の点に
/// 白丸が 1 つ付き、開閉の判定は「どちらでもない」。前は組のままで原子の式にならず、「閉集合」・白丸なしだった。
/// 有限集合を引く書き方（LaTeX の `\setminus\left\{\left(1,1\right)\right\}` は `∖⦃(1,1)⦄` になった）も同じ。
/// 表示範囲は 3 通り（点が格子に乗らないものも。2 乗の和 $(x-1)^2+(y-1)^2 \ne 0$ は squared_sum_ne_zero_leaves_one_hole。#373）
#[test]
fn point_ne_removes_points() {
    let views = [DOM, [-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], [-1.37, 1.61, -1.29, 1.53, -1.5, 1.5]];
    let rows = [
        ("abs(x)<=1,abs(y)<=1,(x,y)≠(1,1)", "", [1.0, 1.0], 8.0),
        // LaTeX \left\{(x,y)\mid|x|\le1,\ |y|\le1,\ (x,y)\ne(1,1)\right\} を変換した形
        ("⦃(x,y)∣abs(x)<=1, abs(y)<=1, (x,y)≠(1,1)⦄", "", [1.0, 1.0], 8.0),
        ("abs(x)<=1,abs(y)<=1,(x,y)≠A", "A = (1,1)", [1.0, 1.0], 8.0),
        // 辺の途中・円の上の点（ほかの原子の線の上の孤立した零点。来ている線の種類で白丸にする）
        ("abs(x)<=1,abs(y)<=1,(x,y)≠(1,0.3)", "", [1.0, 0.3], 8.0),
        ("x^2+y^2<=1,(x,y)≠(0.6,0.8)", "", [0.6, 0.8], 2.0 * PI),
        ("x^2+y^2<=1,(x,y)≠(0,0)", "", [0.0, 0.0], 2.0 * PI),
        ("⦃(x,y)∣abs(x)<=1, abs(y)<=1⦄ ∖⦃(1,1)⦄", "", [1.0, 1.0], 8.0),
    ];
    for dom in &views {
        for (src, defs, p, solid) in rows {
            let mut m = draw_view(src, defs, dom, 80, 0.0);
            let info = m.set_info();
            assert_eq!(info[0], 3.0, "{src} {dom:?}: 開閉（3 = どちらでもない）{info:?}");
            let holes = m.take_holes();
            assert!(holes.len() == 3 && has_point(&holes, p), "{src} {dom:?}: 白丸 {holes:?}（正解 {p:?}）");
            let (s, d) = (length(&m.take_outline()), length(&m.take_outline_dashed()));
            assert!(near_len(s, solid) && d < 1e-3, "{src} {dom:?}: 実線 {s}（正解 {solid}）・破線 {d}");
        }
    }
    // 点を調べる（PT1）: 角は境界点で、集合に入らない
    probe_2d("abs(x)<=1,abs(y)<=1,(x,y)≠(1,1)", "", [1.0, 1.0], 2, BOUNDARY, false, 0.0, 1e-3);
    // 破線の上にある、集合に入る孤立した点は黒丸（開いた上半平面と原点）
    let mut m = draw("y>0∨x^2+y^2<=0", "", true);
    let marks = m.take_marks();
    assert!(marks.len() == 3 && has_point(&marks, [0.0, 0.0]), "黒丸 {marks:?}");
    // 3 成分の組: 点 ∈ 集合 の真偽
    let kind = |src: &str| draw(src, "", false).kind();
    assert!(kind("(0,0,1)∈⦃(x,y,z)∣x^2+y^2+z^2<=1,(x,y,z)≠(0,0,1)⦄").contains("偽"));
    assert!(kind("(0,0,0.5)∈⦃(x,y,z)∣x^2+y^2+z^2<=1,(x,y,z)≠(0,0,1)⦄").contains("真"));
}

/// PT5 の 3: 升より細いすき間・帯も塗らない（段差の飛ぶ所が詰まった列だけ、塗りの格子を細かくする。`mesh::Field::flat_region`）。
/// カントール集合を、サンプルの表示範囲（x は −0.1〜1.1）・細かさ 80 のまま測る（`cantor_set_length` は拡大した表示範囲）。
/// 前は n = 5 で 0.150（正解 0.132）・n = 6 で 0.111（正解 0.0878）。原子 1 つの $\{0 \le x \le 1,\ \lvert\operatorname{mod}(729x, 3) - \frac32\rvert \ge \frac12\}$
/// （長さ 2/3）は、前は細かさ 80・200・400 で 0.676・0.683・0.849（細かくすると悪くなった）
#[test]
fn thin_gaps_are_not_filled() {
    let dom = [-0.1, 1.1, -0.6, 0.6, -0.6, 0.6];
    let src = "⦃(x,y)∣0<=x<=1⦄ ∩ @bigcap(k; 0<=k<=n-1) ⦃(x,y)∣abs(mod(3^(k+1)x,3)-3/2)>=1/2⦄";
    for n in 0..=6 {
        let m = draw_view(src, "", &dom, 80, n as f64);
        assert_eq!(m.set_info().first().copied(), Some(2.0), "n = {n}: 閉集合の判定");
        let (got, want) = (area(&m) / 1.2, (2.0f64 / 3.0).powi(n));
        eprintln!("n = {n}: 長さ {got:.5}（正解 {want:.5}）");
        assert!((got - want).abs() <= 1e-3 * want, "n = {n}: 長さ {got}（正解 {want}）");
    }
    for res in [80, 200, 400] {
        let got = area(&draw_view("0<=x<=1,abs(mod(729x,3)-3/2)>=1/2", "", &dom, res, 0.0)) / 1.2;
        eprintln!("原子 1 つ・細かさ {res}: 長さ {got:.5}");
        assert!((got - 2.0 / 3.0).abs() <= 1e-3, "細かさ {res}: 長さ {got}（正解 2/3）");
    }
}

/// PT5 の 3: 段差の無い式（円板・円環）・飛ぶ所がまばらな式（`y ≤ floor(x)`・`floor(x) + floor(y) ≤ 0`・`y ≤ mod(x, 1)`）の塗りの格子は
/// 細かくしない（三角形まで今までの `cap` と同じ）。飛ぶ所が升ほどに詰まった式だけ細かくなる
#[test]
fn flat_region_refines_only_dense_jumps() {
    use graph_core::eval::Program;
    use graph_core::mesh::Field;
    let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
    let prog = |s: &str| Program::compile(&graph_core::parser::parse(s).unwrap(), &["x", "y", "z"]).unwrap();
    for cuts in [vec!["x^2+y^2-1"], vec!["1-x^2-y^2", "x^2+y^2-4"], vec!["y-floor(x)"], vec!["floor(x)+floor(y)"], vec!["y-mod(x,1)"], vec!["sin(x)sin(y)"]] {
        let cs: Vec<Program> = cuts.iter().map(|s| prog(s)).collect();
        let f = Field::region_strict(&cs, &vec![false; cs.len()]);
        let (a, b) = (f.cap(dom, 2, 0.0, true, 160), f.flat_region(dom, 160));
        assert!(a.positions == b.positions && a.indices == b.indices, "{cuts:?}: 塗りが変わった（三角形 {} → {}）", a.indices.len() / 3, b.indices.len() / 3);
    }
    // 1 升に 2 回ほど飛ぶ式は細かくなる（同じ塗りの面積 4 × 2/3 を、前は 4 × 0.68 ほどに塗った）
    let f = Field::region_strict(&[prog("1/2-abs(mod(30x,3)-3/2)"), prog("abs(y)-1")], &[false, false]);
    let tri_area = |m: &graph_core::mesh::Mesh| -> f64 {
        m.indices.chunks_exact(3).map(|t| {
            let p = |k: u32| [m.positions[3 * k as usize] as f64, m.positions[3 * k as usize + 1] as f64];
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
        }).sum()
    };
    let fine = tri_area(&f.flat_region(dom, 40));
    assert!((fine - 6.0 * 2.0 * 2.0 / 3.0).abs() < 1e-3, "面積 {fine}（正解 8）");
}

/// #270: 3D の z ≠ 0 は、z² > 0 と同じく抜いた面 z = 0 を切れ目として描く（BD4 にそろえる。2026-12-10 に利用者が決めた）
#[test]
fn neq_plane_in_3d_like_square_positive() {
    let want = area(&solid("z^2>0"));
    let got = area(&solid("z≠0"));
    assert!((got - want).abs() <= 0.01 * want, "z≠0 の面 {got}（z² > 0 は {want}）");
}

// ---------------------------------------------------------------- #371: 閉じた角の白丸

/// いくつかの表示範囲と細かさで描き、(開閉の判定, 白丸, 黒丸) を返す
fn corners_in(src: &str, dom: &[f64; 6], res: u32) -> (f64, Vec<f32>, Vec<f32>) {
    let mut m = draw_view(src, "", dom, res, 0.0);
    let kind = m.set_info().first().copied().unwrap_or(f64::NAN);
    (kind, m.take_holes(), m.take_marks())
}

const CORNER_VIEWS: [[f64; 6]; 4] = [
    [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
    [-0.3, 1.3, -0.4, 1.2, -1.0, 1.0],
    [-0.1, 1.1, -0.1, 1.1, -1.0, 1.0],
    [-2.3, 2.9, -1.7, 2.1, -1.0, 1.0],
];

/// #371: 閉じた円板・半平面の共通部分の角（2 本の線が交わる所）に白丸を付けず、閉集合と判定する。
/// 種類の変わり目は、側の点（± δ）がもう 1 本の線をまたぐ所で見つかるので、角から δ ほどずれる。前はそのずれた点のまま印を決め、
/// 角を作るもう 1 つの原子が許し ε の外で「ちょうど 0」にならずに白丸が付いた（ルーローの三角形の (0, 0)・(1, 0)、
/// シェルピンスキーの三角形の 1 段目の (1/2, 0)）。また、変わり目の原子が点の上で 0 の原子の並びにも入って 2 回並ぶと、
/// 交点へのニュートン法が退化して寄せなかった。√3 を含む円・直線の交点、3 つ・4 つの円の共通部分も見る
#[test]
fn closed_corners_have_no_holes() {
    let closed = [
        // ルーローの三角形（サンプル「凸と不等式」）
        "⦃(x,y)∣x^2+y^2<=1,(x-1)^2+y^2<=1,(x-1/2)^2+(y-sqrt(3)/2)^2<=1⦄",
        // シェルピンスキーの三角形の 1 段目（閉じた三角形から開いた三角形を抜く。角 (1/2, 0) などで 3 本の線が交わる）
        "⦃(x,y)∣x>=0,y>=0,x+y<=1⦄∖⦃(x,y)∣x<1/2,y<1/2,x+y>1/2⦄",
        // 円と √3 の傾きの直線（角は ±(1/2, √3/2)）
        "x^2+y^2<=1,y>=sqrt(3)x",
        // 中心が無理数の 4 つの円板の共通部分
        "(x-sqrt(2)/4)^2+y^2<=1,(x+sqrt(2)/4)^2+y^2<=1,x^2+(y-sqrt(2)/4)^2<=1,x^2+(y+sqrt(2)/4)^2<=1",
    ];
    for src in closed {
        for dom in &CORNER_VIEWS {
            for res in [40, 80, 150] {
                let (kind, holes, marks) = corners_in(src, dom, res);
                assert!(holes.is_empty() && marks.is_empty(), "{src} {dom:?} {res}: 白丸 {holes:?}・黒丸 {marks:?}");
                assert_eq!(kind, CLOSED, "{src} {dom:?} {res}: 判定");
            }
        }
    }
}

/// #371 の対照: 開いた円板の共通部分は角も入らないが、線が破線どうしなので印は付かず開集合。
/// 1 枚だけ開いた円板にすると、破線の弧の両端（実線との角）に白丸が付き、どちらでもない。閉じた角の点を ≠ で除くと白丸
/// （点どうしの ≠ は差の長さ ≠ 0。2 乗の和 $x^2+y^2 \ne 0$ は squared_sum_ne_zero_leaves_one_hole。#373）
#[test]
fn open_and_half_open_corners_keep_their_holes() {
    let open = "⦃(x,y)∣x^2+y^2<1,(x-1)^2+y^2<1,(x-1/2)^2+(y-sqrt(3)/2)^2<1⦄";
    let half = "⦃(x,y)∣x^2+y^2<1,(x-1)^2+y^2<=1,(x-1/2)^2+(y-sqrt(3)/2)^2<=1⦄";
    let punctured = "⦃(x,y)∣x^2+y^2<=1,(x-1)^2+y^2<=1,(x-1/2)^2+(y-sqrt(3)/2)^2<=1,(x,y)≠(0,0)⦄";
    let tri = "⦃(x,y)∣x>=0,y>=0,x+y<=1⦄∖⦃(x,y)∣x<=1/2,y<=1/2,x+y>=1/2⦄";
    let near = |pts: &[f32], q: [f64; 2]| pts.chunks_exact(3).any(|p| (p[0] as f64 - q[0]).abs() < 1e-3 && (p[1] as f64 - q[1]).abs() < 1e-3);
    let s3 = 3f64.sqrt() / 2.0;
    for dom in &CORNER_VIEWS {
        for res in [40, 80, 150] {
            let (kind, holes, marks) = corners_in(open, dom, res);
            assert!(holes.is_empty() && marks.is_empty(), "開 {dom:?} {res}: 白丸 {holes:?}・黒丸 {marks:?}");
            assert_eq!(kind, OPEN, "開 {dom:?} {res}");
            let (kind, holes, marks) = corners_in(half, dom, res);
            assert_eq!(kind, NEITHER, "半開 {dom:?} {res}");
            assert!(marks.is_empty(), "半開 {dom:?} {res}: 黒丸 {marks:?}");
            assert_eq!(holes.len(), 6, "半開 {dom:?} {res}: 白丸 {holes:?}");
            assert!(near(&holes, [1.0, 0.0]) && near(&holes, [0.5, s3]), "半開 {dom:?} {res}: 白丸 {holes:?}");
            let (kind, holes, _) = corners_in(punctured, dom, res);
            assert_eq!(kind, NEITHER, "角を除く {dom:?} {res}");
            assert!(holes.len() == 3 && near(&holes, [0.0, 0.0]), "角を除く {dom:?} {res}: 白丸 {holes:?}");
            // 閉じた三角形から閉じた三角形を抜くと、抜いた辺は入らない（破線）。角の白丸は touching_closed_triangle_leaves_three_holes（#373）
            let (kind, _, _) = corners_in(tri, dom, res);
            assert_eq!(kind, NEITHER, "閉じた三角形を抜く {dom:?} {res}");
        }
    }
}

/// #373 の表示範囲（[`CORNER_VIEWS`] に、点が格子の線分の中点・頂点に乗るもの・乗らないものを足す）
const PUNCTURE_VIEWS: [[f64; 6]; 6] = [
    CORNER_VIEWS[0],
    CORNER_VIEWS[1],
    CORNER_VIEWS[2],
    CORNER_VIEWS[3],
    [-1.0, 2.0, -1.0, 2.0, -1.0, 1.0],
    [-0.23, 1.37, -0.31, 1.13, -1.0, 1.0],
];

/// 開閉・白丸・黒丸・実線の長さ・破線の長さ（`set_info`）・破線の折れ線
fn punctured_in(src: &str, dom: &[f64; 6], res: u32) -> (f64, Vec<f32>, Vec<f32>, f64, f64, Vec<f32>) {
    let mut m = draw_view(src, "", dom, res, 0.0);
    let info = m.set_info();
    (info[0], m.take_holes(), m.take_marks(), info[2], info[1] - info[2], m.take_outline_dashed())
}

/// 破線の線分のうち、直線 $n \cdot p = c$（`n` は単位）の上に沿うもの（両端が 1e-5 より近く、長さ 1e-6 より長く、向きが直線に沿う）の数。
/// ほかの線の、この直線の上の端で切れた長さの無いかけら（向きが直線に沿わない）は数えない
fn dashed_along(dashed: &[f32], n: [f64; 2], c: f64) -> usize {
    let pts: Vec<[f64; 2]> = dashed.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect();
    let on = |p: &[f64; 2]| p[0].is_finite() && (n[0] * p[0] + n[1] * p[1] - c).abs() < 1e-5;
    pts.windows(2)
        .filter(|w| {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let len = d[0].hypot(d[1]);
            on(&w[0]) && on(&w[1]) && len > 1e-6 && (n[0] * d[0] + n[1] * d[1]).abs() < 0.01 * len
        })
        .count()
}

/// #373: 閉じた三角形から、各辺に角で触れる閉じた三角形を抜くと、触れる 3 点は集合に入らないので白丸。
/// 前は細かさ 150 で (0, 1/2) が白丸にならず、線 x = 0 の上の許し ε の帯（長さ 3 × 10⁻⁶ ほど）が「含まない縁」の短い破線になった
/// （線の上の見本の点で、横切る原子 y − 1/2・x + y − 1/2 を ε で「ちょうど 0」にして、交わる 1 点の所属を線分の種類にしていた。0a1f872 から同じ）。
/// 実線は外の三角形の周 2 + √2、破線は抜いた三角形の周 1 + √2/2 だけ
#[test]
fn touching_closed_triangle_leaves_three_holes() {
    let tri = "⦃(x,y)∣x>=0,y>=0,x+y<=1⦄∖⦃(x,y)∣x<=1/2,y<=1/2,x+y>=1/2⦄";
    let near = |pts: &[f32], q: [f64; 2]| pts.chunks_exact(3).any(|p| (p[0] as f64 - q[0]).abs() < 1e-3 && (p[1] as f64 - q[1]).abs() < 1e-3);
    let (solid, dashed) = (2.0 + 2f64.sqrt(), 1.0 + 2f64.sqrt() / 2.0);
    for dom in &PUNCTURE_VIEWS {
        for res in [40, 80, 150, 300] {
            let (kind, holes, marks, s, d, lines) = punctured_in(tri, dom, res);
            assert_eq!(kind, NEITHER, "{dom:?} {res}");
            assert!(marks.is_empty(), "{dom:?} {res}: 黒丸 {marks:?}");
            assert_eq!(holes.len(), 9, "{dom:?} {res}: 白丸 {holes:?}");
            for q in [[0.5, 0.0], [0.5, 0.5], [0.0, 0.5]] {
                assert!(near(&holes, q), "{dom:?} {res}: 白丸 {q:?} が無い {holes:?}");
            }
            // 外の三角形の辺の上に破線は無い（長さは、角で線が少し短くなる前からのずれがあるので 1% まで）
            let r = 0.5f64.sqrt();
            for (name, n, c) in [("x = 0", [1.0, 0.0], 0.0), ("y = 0", [0.0, 1.0], 0.0), ("x + y = 1", [r, r], r)] {
                assert_eq!(dashed_along(&lines, n, c), 0, "{dom:?} {res}: {name} の上の破線");
            }
            assert!(near_len(s, solid) && near_len(d, dashed), "{dom:?} {res}: 実線 {s}（正解 {solid}）・破線 {d}（正解 {dashed}）");
        }
    }
}

/// #373 の 2: 閉じた正方形の角・辺の途中の 1 点を、2 乗の和 ≠ 0 で除く。点のまわりの許し ε の帯は $\sqrt{\varepsilon}$ ほど
/// （表示範囲 ±3 で 4 × 10⁻³）と広く、前は細かさ 150・300 で角のまわりが短い破線になり白丸が付かなかった。
/// 白丸は除いた点の 1 つだけ、実線は周 4 の全部、破線は無い。辺の途中の点は、2 乗の和の原子の線が無く（符号を変えずに 0 に触れるだけ）、
/// 孤立した零点が格子の線から離れると見つからなかった（−0.3〜1.3 × −0.4〜1.2 の細かさ 150）ので、線の上で触れる点を探す（`touches_on_lines`）
#[test]
fn squared_sum_ne_zero_leaves_one_hole() {
    let rows = [
        ("0<=x<=1,0<=y<=1,x^2+y^2≠0", [0.0, 0.0]),
        ("0<=x<=1,0<=y<=1,(x-1)^2+(y-1)^2≠0", [1.0, 1.0]),
        ("0<=x<=1,0<=y<=1,(x-1)^2+(y-0.3)^2≠0", [1.0, 0.3]),
    ];
    let near = |pts: &[f32], q: [f64; 2]| pts.chunks_exact(3).any(|p| (p[0] as f64 - q[0]).abs() < 1e-3 && (p[1] as f64 - q[1]).abs() < 1e-3);
    for (src, p) in rows {
        for dom in &PUNCTURE_VIEWS {
            for res in [40, 80, 150, 300] {
                let (kind, holes, marks, s, d, _) = punctured_in(src, dom, res);
                assert_eq!(kind, NEITHER, "{src} {dom:?} {res}");
                assert!(marks.is_empty(), "{src} {dom:?} {res}: 黒丸 {marks:?}");
                assert!(holes.len() == 3 && near(&holes, p), "{src} {dom:?} {res}: 白丸 {holes:?}（正解 {p:?}）");
                assert!(near_len(s, 4.0) && d == 0.0, "{src} {dom:?} {res}: 実線 {s}・破線 {d}");
            }
        }
    }
}

/// #374・#375 の表示範囲（[`PUNCTURE_VIEWS`] に、接点・角が格子の頂点・線分の中点に乗るもの、拡大したもの、ずらしたものを足す）
const TOUCH_VIEWS: [[f64; 6]; 10] = [
    PUNCTURE_VIEWS[0],
    PUNCTURE_VIEWS[1],
    PUNCTURE_VIEWS[2],
    PUNCTURE_VIEWS[3],
    PUNCTURE_VIEWS[4],
    PUNCTURE_VIEWS[5],
    [-0.05, 0.05, -0.04, 0.06, -1.0, 1.0],
    [-0.37, 1.41, -0.29, 1.17, -1.0, 1.0],
    [-1.5, 1.5, -1.5, 1.5, -1.0, 1.0],
    [-10.0, 10.0, -10.0, 10.0, -1.0, 1.0],
];

/// #374: 線に接する円の外 $y \ge 0,\ x^2+(y-1)^2 > 1$ の接点 (0, 0) は集合に入らないので白丸 1 つ。
/// 前は細かさ 300 で、接する原子の許し ε の帯の両端（−0.3〜1.3 × −0.4〜1.2 で ±1.6 × 10⁻³、±3 で ±3 × 10⁻⁴）に 2 つ付いた
/// （接する原子を、同じ線を別の式で書いたものと区別せずに ε で「ちょうど 0」にしていた。[`SetScene::touches`]）。
/// 放物線が線に接する $0 \le y < x^2$ も同じ。対照: 円を閉じると接点は集合に入るので白丸なしで閉集合、線を開くと破線だけで開集合
#[test]
fn tangent_circle_leaves_one_hole_at_touch_point() {
    let at_origin = |h: &[f32]| h.len() == 3 && h[0].abs() < 1e-6 && h[1].abs() < 1e-6;
    for dom in &TOUCH_VIEWS {
        for res in [40, 80, 150, 300, 500] {
            for src in ["y>=0,x^2+(y-1)^2>1", "y>=0,y<x^2"] {
                let (kind, holes, marks, s, _, _) = punctured_in(src, dom, res);
                assert_eq!(kind, NEITHER, "{src} {dom:?} {res}");
                assert!(marks.is_empty(), "{src} {dom:?} {res}: 黒丸 {marks:?}");
                assert!(at_origin(&holes), "{src} {dom:?} {res}: 白丸 {holes:?}");
                // 線 y = 0 は途切れずに表示範囲の幅いっぱいの実線
                assert!((s - (dom[1] - dom[0])).abs() < 1e-6 * (dom[1] - dom[0]), "{src} {dom:?} {res}: 実線 {s}");
            }
            let (kind, holes, marks, _, d, _) = punctured_in("y>=0,x^2+(y-1)^2>=1", dom, res);
            assert!(kind == CLOSED && holes.is_empty() && marks.is_empty() && d == 0.0, "閉じた円 {dom:?} {res}: {kind} 白丸 {holes:?} 黒丸 {marks:?} 破線 {d}");
            let (kind, holes, marks, s, _, _) = punctured_in("y>0,x^2+(y-1)^2>1", dom, res);
            assert!(kind == OPEN && holes.is_empty() && marks.is_empty() && s == 0.0, "開いた線 {dom:?} {res}: {kind} 白丸 {holes:?} 黒丸 {marks:?} 実線 {s}");
        }
    }
}

/// #375: 辺の線は角まで届く（実線の長さが周の長さ）。−0.3〜1.3 × −0.4〜1.2 の細かさ 150 では、y = 0・y = 1 の線が x = 1 の手前
/// 1.33 × 10⁻³ で終わり、正方形の周が 3.99733 になった（線分の中点がちょうど先に引いた線 x = 1 の上に来ると、重なる線として丸ごと引かなかった）
#[test]
fn edges_reach_the_corners() {
    let rows = [
        ("0<=x<=1,0<=y<=1", 4.0),
        ("⦃(x,y)∣x>=0,y>=0,x+y<=1⦄", 2.0 + 2f64.sqrt()),
        ("1/7<=x<=6/7,1/9<=y<=5/7", 2.0 * (5.0 / 7.0 + (5.0 / 7.0 - 1.0 / 9.0))),
    ];
    for (src, want) in rows {
        // 拡大した表示範囲（角が外に出る）と ±10 は除く
        for dom in TOUCH_VIEWS.iter().filter(|d| d[0] < 0.0 && d[1] > 1.0 && d[1] < 5.0) {
            for res in [40, 80, 150, 300, 500] {
                let (kind, holes, marks, s, d, _) = punctured_in(src, dom, res);
                assert_eq!(kind, CLOSED, "{src} {dom:?} {res}");
                assert!(holes.is_empty() && marks.is_empty(), "{src} {dom:?} {res}: 白丸 {holes:?}・黒丸 {marks:?}");
                assert!((s - want).abs() < 1e-4 && d == 0.0, "{src} {dom:?} {res}: 実線 {s}（正解 {want}）・破線 {d}");
            }
        }
    }
}

/// 粗い格子（▶ の間の下書き）でも、縁は途切れない 1 本の線。弦のたわみが側の点の幅を超えると、両側とも集合の内と読まれて縁が消えていた
/// （x² + y² ≤ 0.2 の円を ±12・細かさ 10 で描くと、実線の長さが 0）
#[test]
fn coarse_grids_keep_curved_edges() {
    definitions("");
    // (式, 含む縁か, 縁の長さ)
    let rows = [
        ("(x-0.1)^2+(y-1.17)^2 <= 0.2", true, 2.0 * PI * 0.2f64.sqrt()),
        ("(x-0.1)^2+(y-1.17)^2 < 0.2", false, 2.0 * PI * 0.2f64.sqrt()),
        ("⦃(x,y)∣@exists(t∈[0,1.7]) (x-t)^2+y^2<=1⦄", true, 2.0 * PI + 3.4),
    ];
    for (src, closed, want) in rows {
        for half in [3.0, 12.0] {
            for res in [10u32, 14, 24, 40, 60] {
                let dom = [-half, half, -half, half, -half, half];
                let mut m = plot(src, &dom, 150, res, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
                    .unwrap_or_else(|_| panic!("{src} が描けない"));
                let (solid, dashed) = (m.take_outline(), m.take_outline_dashed());
                let (line, other) = if closed { (&solid, &dashed) } else { (&dashed, &solid) };
                // 粗い折れ線は弦の分だけ短い（いちばん粗いもので 11 %）
                let got = length(line);
                assert!(got > 0.88 * want && got < 1.001 * want, "{src} ±{half} 細かさ {res}: {got}（正しくは {want}）");
                assert_eq!(length(other), 0.0, "{src} ±{half} 細かさ {res}: 逆の縁がある");
                assert_eq!(line.chunks_exact(3).filter(|c| c[0].is_nan()).count(), 0, "{src} ±{half} 細かさ {res}: 縁が途切れている");
            }
        }
    }
}
