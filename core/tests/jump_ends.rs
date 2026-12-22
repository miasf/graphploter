//! 跳びの端の ○●（文書 25 の FV20）: 陽関数のグラフの跳びの両側の端に、値を含むほうに ●、含まないほうに ○。
//!
//! 答えは手で計算した点。○ は `take_holes`、● は `take_marks`（跳びの ● は行の色で塗る。数は `jump_marks`）

use graph_core::{definitions, plot, view_settings, MeshResult};

type Pts = Vec<[f64; 2]>;

struct Out {
    open: Pts,
    closed: Pts,
    /// 曲線の、NaN で区切った続きごとの点
    runs: Vec<Pts>,
}

struct Case<'a> {
    names: &'a str,
    values: &'a [f64],
    settings: &'a str,
    flat: bool,
    flags: u32,
    dims_box: [f64; 6],
}

fn boxed(x: [f64; 2], y: [f64; 2]) -> Case<'static> {
    Case { names: "", values: &[], settings: "", flat: true, flags: 0, dims_box: [x[0], x[1], y[0], y[1], -5.0, 5.0] }
}

fn window(h: f64) -> Case<'static> {
    boxed([-h, h], [-h, h])
}

fn pairs(v: &[f32]) -> Pts {
    v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect()
}

fn mesh(src: &str, c: &Case) -> MeshResult {
    definitions("");
    view_settings(c.settings);
    plot(src, &c.dims_box, 150, 80, "t", &[0.0, 1.0], c.names, c.values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, c.flat, 1, false, c.flags)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn draw(src: &str, c: &Case) -> Out {
    let mut m = mesh(src, c);
    let runs = pairs(&m.positions()).split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(<[_]>::to_vec).collect();
    Out { open: pairs(&m.take_holes()), closed: pairs(&m.take_marks()), runs }
}

/// 1 対 1 で同じ点の集まりか
fn same(got: &Pts, want: &[[f64; 2]]) -> bool {
    let near = |a: &[f64; 2], b: &[f64; 2]| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    got.len() == want.len() && want.iter().all(|w| got.iter().filter(|g| near(g, w)).count() == 1)
}

fn check(src: &str, c: &Case, closed: &[[f64; 2]], open: &[[f64; 2]]) {
    let o = draw(src, c);
    assert!(same(&o.closed, closed) && same(&o.open, open), "{src}\n  ● {:?}\n  正解 {closed:?}\n  ○ {:?}\n  正解 {open:?}", o.closed, o.open);
    ends_meet(src, c, &o);
}

/// 丸は、線の端とちょうど同じ所（f32 で 1 桁違わない）。○ の中を線が横切らない。
/// 窓の端にある跳びは、片側の線が窓の外なので見ない
fn ends_meet(src: &str, c: &Case, o: &Out) {
    let edge = |p: &&[f64; 2]| p[0] != c.dims_box[0] && p[0] != c.dims_box[1];
    let tips: Pts = o.runs.iter().flat_map(|r| [r[0], r[r.len() - 1]]).collect();
    for p in o.open.iter().chain(&o.closed).filter(edge) {
        assert!(tips.contains(p), "{src}: 丸 {p:?} が線の端に無い");
    }
    for p in &o.open {
        for r in o.runs.iter().filter(|r| r.len() > 2) {
            let inside = &r[1..r.len() - 1];
            assert!(!inside.iter().any(|q| (q[0] - p[0]).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9), "{src}: 線が ○ {p:?} を横切る");
        }
    }
}

const IND: &str = "y=@cases(1, 0<=x<1; 0)";

#[test]
fn indicator_of_a_half_open_interval() {
    check(IND, &window(5.0), &[[0.0, 1.0], [1.0, 0.0]], &[[0.0, 0.0], [1.0, 1.0]]);
    // 引数のある 𝟏_{[0,1)}(x) の読み方
    check("y=@indicator(@cases(1, 0<=x<1; 0))", &window(5.0), &[[0.0, 1.0], [1.0, 0.0]], &[[0.0, 0.0], [1.0, 1.0]]);
}

#[test]
fn floor_and_ceil_have_one_pair_at_each_integer() {
    let ns = || (-10..=10).map(f64::from);
    let inside = |v: Pts| v.into_iter().filter(|p| p[1].abs() <= 10.0).collect::<Pts>();
    let at = |d: f64| inside(ns().map(|n| [n, n + d]).collect());
    check("y=floor(x)", &window(10.0), &at(0.0), &at(-1.0));
    // 天井は逆: 左の線が (n, n) で終わり、右の線が (n, n + 1) から始まる
    check("y=ceil(x)", &window(10.0), &at(0.0), &at(1.0));
}

#[test]
fn values_different_from_both_limits() {
    check("y=sign(x)", &window(5.0), &[[0.0, 0.0]], &[[0.0, 1.0], [0.0, -1.0]]);
    check("y=@cases(5, x=0; 1, x>0; -1)", &window(6.0), &[[0.0, 5.0]], &[[0.0, 1.0], [0.0, -1.0]]);
    // 左右の極限が同じで、そこだけ別の値
    check("y=@cases(5, x=0; x+1)", &window(6.0), &[[0.0, 5.0]], &[[0.0, 1.0]]);
}

#[test]
fn value_missing_at_the_jump_leaves_both_open() {
    check("y=x/abs(x)", &window(5.0), &[], &[[0.0, 1.0], [0.0, -1.0]]);
    check("y=@cases(-1, x<0; 1, x>0)", &window(5.0), &[], &[[0.0, 1.0], [0.0, -1.0]]);
}

#[test]
fn no_marks_without_a_jump() {
    for src in ["y=1/x", "y=tan(x)", "y=abs(x)", "y=sqrt(x)", "y=x^2", "y=@cases(x^2, x<0; x^3)", "y=max(x,0)", "y=x*sign(x)", "y=0*floor(x)"] {
        check(src, &window(5.0), &[], &[]);
    }
    check("y=sin(x)/x", &window(5.0), &[], &[[0.0, 1.0]]);
}

#[test]
fn swapped_axes() {
    check("x=@cases(1, 0<=y<1; 0)", &window(5.0), &[[1.0, 0.0], [0.0, 1.0]], &[[0.0, 0.0], [1.0, 1.0]]);
    check("x=sign(y)", &window(5.0), &[[0.0, 0.0]], &[[1.0, 0.0], [-1.0, 0.0]]);
}

#[test]
fn slider_moves_the_marks_with_the_line() {
    // 2 進でちょうど表せない a も。細かくしない（ドラッグ中の）図でも同じ所
    for a in [0.3, 0.7, 1.1, std::f64::consts::SQRT_2, 2.6180339887, 4.9] {
        for flags in [0, 1] {
            let c = Case { names: "a", values: &[a, 0.0], flags, ..window(5.0) };
            check("y=@cases(1, 0<=x<a; 0)", &c, &[[0.0, 1.0], [a, 0.0]], &[[0.0, 0.0], [a, 1.0]]);
        }
    }
}

/// 床の中が 1 次式なら、割り切れない位置（n/3 など）でも値を取り違えない
#[test]
fn linear_arguments_are_exact() {
    for k in [3.0, 7.0, 10.0, 0.1, 1.7] {
        let half = 6.3 / k;
        let c = boxed([-half, half], [-8.0, 8.0]);
        let ns = || (-6..=6).map(f64::from);
        let closed: Pts = ns().map(|n| [n / k, n]).collect();
        let open: Pts = ns().map(|n| [n / k, n - 1.0]).collect();
        check(&format!("y=floor({k}*x)"), &c, &closed, &open);
        check(&format!("y=floor(x/(1/{k}))"), &c, &closed, &open);
    }
    // 四捨五入は 0 から遠いほうへ: round(±0.5) = ±1
    let c = boxed([-2.0, 2.0], [-3.0, 3.0]);
    check("y=round(x)", &c, &[[0.5, 1.0], [1.5, 2.0], [-0.5, -1.0], [-1.5, -2.0]], &[[0.5, 0.0], [1.5, 1.0], [-0.5, 0.0], [-1.5, -1.0]]);
    // 余り: 倍数の所で 0 に戻る
    check("y=mod(x,2)", &boxed([-3.0, 3.0], [-1.0, 3.0]), &[[-2.0, 0.0], [0.0, 0.0], [2.0, 0.0]], &[[-2.0, 2.0], [0.0, 2.0], [2.0, 2.0]]);
    check("y=heaviside(x)", &window(3.0), &[[0.0, 0.5]], &[[0.0, 0.0], [0.0, 1.0]]);
}

/// 中が 1 次式でなければ、詰めて求める: ⌊x²⌋ は x = ±√n。x = 0 は 0 に触れるだけで跳ばない
#[test]
fn curved_arguments() {
    let c = boxed([-2.1, 2.1], [-1.0, 6.0]);
    let r = |n: f64| n.sqrt();
    let closed: Pts = (1..=4).map(f64::from).flat_map(|n| [[r(n), n], [-r(n), n]]).collect();
    let open: Pts = closed.iter().map(|p| [p[0], p[1] - 1.0]).collect();
    check("y=floor(x^2)", &c, &closed, &open);
    // √2 の境（条件の x² < 2）
    check("y=@cases(1, x^2<=2; 0)", &boxed([-3.0, 3.0], [-1.0, 2.0]), &[[r(2.0), 1.0], [-r(2.0), 1.0]], &[[r(2.0), 0.0], [-r(2.0), 0.0]]);
    // 山の頂上だけで 1 になる ⌊sin x⌋: 頂上に ●、その下に ○。x = kπ では 0 と −1 の間で跳ぶ
    let pi = std::f64::consts::PI;
    check("y=floor(sin(x))", &boxed([-2.0, 4.0], [-2.0, 2.0]), &[[0.0, 0.0], [pi / 2.0, 1.0], [pi, 0.0]], &[[0.0, -1.0], [pi / 2.0, 0.0], [pi, -1.0]]);
}

/// 2 つの床の和: ⌊x⌋ + ⌊2x⌋ は、整数で 2、半整数で 1 跳ぶ
#[test]
fn sum_of_two_floors() {
    let c = boxed([-1.2, 1.7], [-6.0, 6.0]);
    let closed = [[-1.0, -3.0], [-0.5, -2.0], [0.0, 0.0], [0.5, 1.0], [1.0, 3.0], [1.5, 4.0]];
    let open = [[-1.0, -5.0], [-0.5, -3.0], [0.0, -2.0], [0.5, 0.0], [1.0, 1.0], [1.5, 3.0]];
    check("y=floor(x)+floor(2*x)", &c, &closed, &open);
    // 打ち消し合う和 ⌊x⌋ + ⌈−x⌉ = 0 には付かない
    check("y=floor(x)+ceil(-x)", &c, &[], &[]);
    // 床の中の床: ⌊⌊x⌋/2⌋ は偶数だけで跳ぶ
    check("y=floor(floor(x)/2)", &boxed([-2.5, 3.5], [-3.0, 3.0]), &[[-2.0, -1.0], [0.0, 0.0], [2.0, 1.0]], &[[-2.0, -2.0], [0.0, -1.0], [2.0, 0.0]]);
}

/// 高さが変わる段: x⌊x⌋ は (n, n²) が ●、(n, n(n − 1)) が ○。x = 0 ではつながる
#[test]
fn sloped_steps() {
    let c = boxed([-2.5, 2.5], [-1.0, 7.0]);
    check("y=x*floor(x)", &c, &[[-2.0, 4.0], [-1.0, 1.0], [1.0, 1.0], [2.0, 4.0]], &[[-2.0, 6.0], [-1.0, 2.0], [1.0, 0.0], [2.0, 2.0]]);
}

/// 隣の跳びとの間が狭い所には描かない（窓の幅の 1 %）。動かしても点いたり消えたりしない
#[test]
fn crowded_jumps_have_no_marks() {
    // 幅 0.04 の山は、窓 10 では狭く、窓 1 では十分に広い
    let narrow = "y=@cases(1, 0<=x<0.04; 0)";
    check(narrow, &window(5.0), &[], &[]);
    check(narrow, &window(1.0), &[[0.0, 1.0], [0.04, 0.0]], &[[0.0, 0.0], [0.04, 1.0]]);
    check("y=floor(x)", &boxed([-80.0, 80.0], [-5.0, 5.0]), &[], &[]);
    // 間がちょうど境い目の幅（窓 100 で間 1）でも、窓をずらして丸の有無が変わらない
    for (width, some) in [(99.0, true), (100.0, true), (101.0, false)] {
        for k in 0..60 {
            let lo = -50.0 + 0.0377 * f64::from(k);
            let o = draw("y=floor(x)", &boxed([lo, lo + width], [-200.0, 200.0]));
            let want = if some { (lo.ceil() as i64..=(lo + width).floor() as i64).count() } else { 0 };
            assert_eq!((o.open.len(), o.closed.len()), (want, want), "幅 {width}、左端 {lo}");
        }
    }
    // 窓の外の隣も数える: 跳び 0 と 0.04 のうち、窓の中が 0 だけでも描かない
    check(narrow, &boxed([-9.98, 0.02], [-2.0, 2.0]), &[], &[]);
    // 狭い所と広い所が混ざる: 1/x の床は、0 の近くは描かず、x = 1/2・1 には描く
    let o = draw("y=floor(1/x)", &boxed([0.0, 1.5], [0.0, 60.0]));
    assert!(o.closed.iter().any(|p| (p[0] - 1.0).abs() < 1e-9 && p[1] == 1.0) && o.closed.len() < 12, "{:?}", o.closed);
    assert!(o.closed.iter().all(|p| p[0] > 0.09), "{:?}", o.closed);
}

#[test]
fn jump_at_the_edge_of_the_window() {
    let c = boxed([0.0, 3.0], [-2.0, 2.0]);
    check(IND, &c, &[[0.0, 1.0], [1.0, 0.0]], &[[0.0, 0.0], [1.0, 1.0]]);
    check(IND, &boxed([-3.0, 1.0], [-2.0, 2.0]), &[[0.0, 1.0], [1.0, 0.0]], &[[0.0, 0.0], [1.0, 1.0]]);
    // 高さが窓の外の丸は出さない
    let o = draw("y=@cases(1, 0<=x<1; 0)", &boxed([-3.0, 3.0], [0.5, 2.0]));
    assert!(same(&o.closed, &[[0.0, 1.0]]) && same(&o.open, &[[1.0, 1.0]]), "{:?} {:?}", o.closed, o.open);
}

/// 定義域つきの式: 定義域の中の跳びと、閉じた端で値だけが離れて残る点
#[test]
fn restricted_domain() {
    for src in ["y=floor(x), -1.5<x<1.5", "y=floor(x), -1.5<=x<=1.5"] {
        let o = draw(src, &window(5.0));
        assert!(same(&o.closed, &[[-1.0, -1.0], [0.0, 0.0], [1.0, 1.0]]), "{src} ● {:?}", o.closed);
        assert!(same(&o.open, &[[-1.0, -2.0], [0.0, -1.0], [1.0, 0.0]]), "{src} ○ {:?}", o.open);
        ends_meet(src, &window(5.0), &o);
        // 定義域の外に線は無い
        assert!(o.runs.iter().flatten().all(|p| p[0].abs() <= 1.5 + 1e-3), "{src}");
    }
    // 傾いた段でも、線は丸まで届く
    let c = boxed([-0.4, 1.6], [-0.4, 1.4]);
    check("y=mod(2*x,1), 0<=x<1", &c, &[[0.5, 0.0]], &[[0.5, 1.0]]);
    // x = 1 の値は 0: 線は (1, 1) の手前で終わり、点 (1, 0) だけが離れて残る
    let rows: [(&str, &[[f64; 2]], &[[f64; 2]]); 4] = [
        ("y=mod(2*x,1), 0<=x<=1", &[[0.5, 0.0], [1.0, 0.0]], &[[0.5, 1.0], [1.0, 1.0]]),
        ("y=floor(2*x)/2, 0<=x<=1", &[[0.5, 0.5], [1.0, 1.0]], &[[0.5, 0.0], [1.0, 0.5]]),
        ("y=ceil(x), 0<=x<=1", &[[0.0, 0.0]], &[[0.0, 1.0]]),
        ("y=1-heaviside(x), 0<=x<=1/2", &[[0.0, 0.5]], &[[0.0, 0.0]]),
    ];
    for (src, closed, open) in rows {
        let o = draw(src, &c);
        assert!(same(&o.closed, closed) && same(&o.open, open), "{src} ● {:?} ○ {:?}", o.closed, o.open);
    }
    check("x=y*sign(y), -1<y<2", &c, &[], &[]);
    check("y=sign(x-1/2)/2, 0<=x<=1", &c, &[[0.5, 0.0]], &[[0.5, 0.5]]);
    let o = draw("y=floor(x), 0<=x<1.5", &window(5.0));
    assert!(same(&o.closed, &[[1.0, 1.0]]) && same(&o.open, &[[1.0, 0.0]]), "● {:?} ○ {:?}", o.closed, o.open);
}

/// リストの行（曲線が 2 本）にも、本ごとに付く
#[test]
fn list_rows() {
    let o = draw("y=sign(x)+[0,3]", &window(6.0));
    assert!(same(&o.closed, &[[0.0, 0.0], [0.0, 3.0]]), "{:?}", o.closed);
    assert!(same(&o.open, &[[0.0, 1.0], [0.0, -1.0], [0.0, 4.0], [0.0, 2.0]]), "{:?}", o.open);
}

/// 深く拡大しても、丸は線の端とちょうど同じ所
#[test]
fn deep_zoom() {
    for h in [1e-2, 1e-4, 1e-6] {
        let c = boxed([1.0 / 3.0 - h, 1.0 / 3.0 + h], [-0.5, 1.5]);
        let o = draw("y=floor(3*x)", &c);
        assert_eq!((o.open.len(), o.closed.len()), (1, 1), "幅 {h}");
        ends_meet("y=floor(3*x)", &c, &o);
    }
}

/// ⚙ で消せる。消した図は、跳びの丸が無いだけの今までの図（値の無い所の ○ は残る）
#[test]
fn setting_turns_them_off() {
    let off = |src: &str| draw(src, &Case { settings: "jumps=false", ..window(5.0) });
    let on = |src: &str| draw(src, &Case { settings: "jumps=true", ..window(5.0) });
    for src in [IND, "y=floor(x)", "y=sign(x)"] {
        let o = off(src);
        assert!(o.open.is_empty() && o.closed.is_empty(), "{src}");
        assert!(!on(src).open.is_empty() && !on(src).closed.is_empty(), "{src}");
    }
    assert_eq!(off("y=sin(x)/x").open, [[0.0, 1.0]]);
    assert_eq!(off("y=x/abs(x)").open.len(), 2);
}

/// 跳びの ● は行の色で塗る（`jump_marks` 個）。3D 表示の曲線・面には付けない
#[test]
fn marks_are_counted_and_only_flat() {
    let m = mesh("y=floor(x)", &window(3.0));
    assert_eq!(m.jump_marks(), 7);
    for src in ["y=floor(x)", "z=floor(x)", "z=floor(x)+floor(y)", IND] {
        let c = Case { flat: false, ..window(5.0) };
        let mut m = mesh(src, &c);
        assert!(m.take_holes().is_empty() && m.take_marks().is_empty() && m.jump_marks() == 0, "3D の {src}");
    }
    let mut m = mesh("z=floor(x)+floor(y)", &window(5.0));
    assert!(m.take_holes().is_empty() && m.take_marks().is_empty());
}

#[test]
fn a_single_value_is_not_joined_to_the_curve() {
    // x = 1/2 だけ 3/2、ほかは 4x(1 − x)（頂点 (1/2, 1)）。細い山を拾う処理が頂点で 3/2 を拾い、曲線とその点が縦線でつながっていた
    for h in [10.0, 3.0, 11.3, 1.7] {
        let o = draw("y=@cases(3/2, x=1/2; 4x(1-x), x≠1/2)", &window(h));
        assert_eq!(o.runs.len(), 3, "幅 {h}");
        for run in &o.runs[..2] {
            assert!(run.iter().all(|p| p[1] <= 1.0), "幅 {h}: 曲線が点 (1/2, 3/2) を通る");
        }
    }
}
