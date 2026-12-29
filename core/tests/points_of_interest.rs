//! 注目する点の物差し（文書 15 の PI0）。「この式を選ぶと、この点がこの種類で出る」という答えの表。
//! 今通る行は普通のテスト。通らない行は `#[ignore = "PI3"]` のように、通すステップの名前を付ける。
//! 通らない行の一覧: `cargo test --release --test points_of_interest -- --ignored`
//! 時間の行（名前が `time_`）は、通すステップが済んだら普通のテスト（PI3 の 4 行）。まだのものは `#[ignore]` で、同じ引数で流す。
//!
//! 表の 1 行 = 選んだ行の式・相手の行の式・画面 V・正解の点（x, y, z・種類・● か ○・相手）・許し。
//! 計算する範囲 R は V を中心から 1.5 倍にしたもの。結果の点は V の中のものだけを比べる（文書 15 の D8）。
//! 点の比べ: 正解の点ごとに、許し以内の結果の点が 1 つあり、正解に書いた種類を全部含み、塗りが同じ。
//! 行に個数（`exactly`・`kind_count`）があれば、結果の点の数も比べる（余計な点が無い）。`none_of` の種類は 1 つも出ない。

use graph_core::{coord_system, definitions, flat_position, last_poi, last_poi_info, last_uses_vertical, plot, poi_spec};
use std::time::Instant;

/// 1 点の長さ: [x, y, z, 種類, 塗り(1 = ●, 0 = ○), 相手の行の id（無ければ -1)]（PI3 で 4 から 6 に）
const STRIDE: usize = 6;

// 種類の番号（文書 15 の 2.6。0〜5 は今のまま）
const MAX: u8 = 0;
const MIN: u8 = 1;
const ZERO: u8 = 3;
const YINT: u8 = 4;
const XINT: u8 = 6;
const XMAX: u8 = 7;
const XMIN: u8 = 8;
const YMAX: u8 = 9;
const YMIN: u8 = 10;
const RMAX: u8 = 11;
const RMIN: u8 = 12;
const CROSS: u8 = 13;
const END: u8 = 14;
const CORNER: u8 = 15;
const SELF: u8 = 16;
const STATIONARY: u8 = 5;

#[derive(Clone)]
struct P {
    x: f64,
    y: f64,
    z: f64,
    kinds: Vec<u8>,
    filled: bool,
    /// 相手の行（`partners` の番号）。結果の相手の id が -1 でないことだけを比べる
    partner: Option<usize>,
}

/// ● の点
fn p(x: f64, y: f64, kinds: &[u8]) -> P {
    P { x, y, z: 0.0, kinds: kinds.to_vec(), filled: true, partner: None }
}
/// ○ の点
fn open(x: f64, y: f64, kinds: &[u8]) -> P {
    P { filled: false, ..p(x, y, kinds) }
}
/// 縦の座標つきの点
fn p3(x: f64, y: f64, z: f64, kinds: &[u8]) -> P {
    P { z, ..p(x, y, kinds) }
}
/// 交点（相手は `partners` の j 番目）
fn cross(x: f64, y: f64, j: usize, kinds: &[u8]) -> P {
    P { partner: Some(j), ..p(x, y, kinds) }
}

struct Row {
    src: &'static str,
    partners: Vec<&'static str>,
    /// 画面 V: [x0, x1, y0, y1]
    view: [f64; 4],
    pts: Vec<P>,
    /// 結果の点（V の中。同じ場所は 1 つ）の数
    count: Option<usize>,
    /// 種類ごとの点の数（その種類を含む点）
    kind_count: Vec<(u8, usize)>,
    /// 1 つも出てはいけない種類（V の外も含め、R の全部で見る）
    none_of: Vec<u8>,
    tol: f64,
    /// 自分の点を上限（100 個）で切った印（`last_poi_info`。PI3 で足す）
    cut: Option<bool>,
    /// 相手 j との重なり（0 なし・1 一部・2 全体。`last_poi_info`。PI4 で足す）
    overlap: Option<(usize, u8)>,
    /// 断面（軸の番号 0 = yz・1 = zx・2 = xy と位置 c。PI6 で足す）
    slice: Option<(usize, f64)>,
    /// 媒介変数 t の範囲（`plot` の `ranges`。媒介変数の行だけ使う）
    t: [f64; 2],
    /// 座標系の行（2D の極座標）。画面と同じく、座標系 `(x cos(y), x sin(y), z)`・名前 `r,theta,z` を渡し、
    /// 範囲は座標の値の範囲（r は R の角までの距離の ±、θ は `t` の範囲。既定の 0〜5 なら 0〜2π）
    polar: bool,
}

fn row(src: &'static str, view: [f64; 4], pts: Vec<P>) -> Row {
    Row { src, partners: vec![], view, pts, count: None, kind_count: vec![], none_of: vec![], tol: 1e-9, cut: None, overlap: None, slice: None, t: [0.0, 5.0], polar: false }
}

impl Row {
    /// 結果の点の数が、正解の点の数と同じ（余計な点が無い）
    fn exactly(mut self) -> Row {
        self.count = Some(self.pts.len());
        self
    }
    fn count(mut self, n: usize) -> Row {
        self.count = Some(n);
        self
    }
    fn with(mut self, partners: &[&'static str]) -> Row {
        self.partners = partners.to_vec();
        self
    }
    fn kind_count(mut self, k: u8, n: usize) -> Row {
        self.kind_count.push((k, n));
        self
    }
    fn none_of(mut self, kinds: &[u8]) -> Row {
        self.none_of = kinds.to_vec();
        self
    }
    fn tol(mut self, t: f64) -> Row {
        self.tol = t;
        self
    }
    fn cut(mut self, c: bool) -> Row {
        self.cut = Some(c);
        self
    }
    fn overlap(mut self, j: usize, o: u8) -> Row {
        self.overlap = Some((j, o));
        self
    }
    fn t(mut self, a: f64, b: f64) -> Row {
        self.t = [a, b];
        self
    }
    fn polar(mut self) -> Row {
        self.polar = true;
        self
    }
    fn slice(mut self, axis: usize, c: f64) -> Row {
        self.slice = Some((axis, c));
        self
    }
}

/// 結果の 1 点（同じ場所にまとめた後）
struct Found {
    x: f64,
    y: f64,
    z: f64,
    kinds: Vec<u8>,
    filled: bool,
    has_partner: bool,
}

/// 画面と同じ入口（`sets_and_slices.rs` の `draw` と同じ引数、flags = 16）で、選んだ行の注目する点を求める。
/// R = V を中心から 1.5 倍。画面 V は `poi_spec` で渡す（画面の 2D の頼みと同じ。計算エンジンは V の中の点だけを返す）。
/// 相手の行は `poi_spec` の `partners`（id は `partners` の番号）。断面（PI6）は画面と同じく、軸を平面に合わせて巡回させ
/// （`web/src/lib/flatSlice.ts` の `cycle`）、`flat_position(c)` と切り口（`flat_slice`）で頼む。V・R は画面の（横, 縦）のまま。
/// 結果の点は、計算エンジンの 2D の点（縦 = 0）の縦に c を入れ、巡回を戻した (x, y, z)（札と同じ。D24）
fn poi(r: &Row) -> Vec<Found> {
    poi_in(r, true)
}

/// 極座標の行か（`r=…`。画面の 2D の自動の極座標と同じく、座標系の行として頼む）
fn is_polar(src: &str) -> bool {
    src.trim_start().starts_with("r=")
}

/// 画面の 2D の自動の極座標の作る範囲（web/src/lib/coords.ts の autoCoord・autoRadius）: r は R の角までの距離の ±、θ は `t`（既定の 0〜5 なら 0〜2π）
fn polar_domain(dom: &[f64; 6], t: [f64; 2]) -> [f64; 6] {
    let reach = dom[0].abs().max(dom[1].abs()).hypot(dom[2].abs().max(dom[3].abs())).ceil();
    let t = if t == [0.0, 5.0] { [0.0, std::f64::consts::TAU] } else { t };
    [-reach, reach, t[0], t[1], -3.0, 3.0]
}

/// `poi_spec` の `partners` の文字列（画面の plot.worker.ts と同じ形。id は `partners` の番号、媒介変数 t の範囲は選んだ行と同じ）
fn partners_text(r: &Row, dom: &[f64; 6]) -> String {
    let nums = |v: &[f64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    r.partners
        .iter()
        .enumerate()
        .map(|(j, src)| {
            let (map, names, d) = if is_polar(src) { ("(x cos(y), x sin(y), z)", "r,theta,z", polar_domain(dom, r.t)) } else { ("", "", *dom) };
            [j.to_string(), map.into(), names.into(), src.to_string(), nums(&d), "t".into(), nums(&r.t)].join("\u{1f}")
        })
        .collect::<Vec<_>>()
        .join("\u{1e}")
}

/// `only_view` が偽なら、V を渡さずに計算する範囲 R のすべての点（`none_of` は R の中のどこにも出ないことを見る。
/// 相手の行は only の頼みでだけ読むので、相手のある行は V に R そのものを渡す）
fn poi_in(r: &Row, only_view: bool) -> Vec<Found> {
    let [x0, x1, y0, y1] = r.view;
    let (cx, cy, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) * 0.75, (y1 - y0) * 0.75);
    let mut dom = [cx - hx, cx + hx, cy - hy, cy + hy, -3.0, 3.0];
    definitions("");
    let partners = partners_text(r, &dom);
    if r.polar {
        // 画面の 2D の自動の極座標と同じ（web/src/lib/coords.ts の autoCoord・autoRadius）
        coord_system("(x cos(y), x sin(y), z)", "r,theta,z");
        dom = polar_domain(&dom, r.t);
    }
    // 画面の 2D の頼み（requestPoiOnly）と同じく、注目する点だけを求めて図形は作らない（時間の行も注目する点だけの時間）
    if only_view {
        poi_spec(&partners, &r.view, true);
    } else if !r.partners.is_empty() {
        poi_spec(&partners, &[cx - hx, cx + hx, cy - hy, cy + hy], true);
    }
    // 断面: 平面 0 = yz（軸 (y, z, x)）・1 = zx（(z, x, y)）・2 = xy
    let (axes, flat_slice) = match r.slice {
        Some((plane, c)) => {
            flat_position(c);
            ([[1, 2, 0], [2, 0, 1], [0, 1, 2]][plane], true)
        }
        None => ([0, 1, 2], false),
    };
    plot(r.src, &dom, 150, 80, "t", &r.t, "", &[], "", 3, &axes, &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, flat_slice, 16)
        .unwrap_or_else(|_| panic!("{} が描けない", r.src));
    let raw = last_poi();
    assert_eq!(raw.len() % STRIDE, 0, "{}: last_poi の長さ {} が 1 点 {STRIDE} 個の倍数でない", r.src, raw.len());
    let merge = 1e-7 * (2.0 * hx).max(2.0 * hy);
    let mut out: Vec<Found> = vec![];
    for c in raw.chunks_exact(STRIDE) {
        let (x, y, z, kind) = (c[0], c[1], c[2], c[3] as u8);
        let (filled, has_partner) = if STRIDE >= 6 { (c[4] != 0.0, c[5] >= 0.0) } else { (true, false) };
        // 画面 V の中の点だけ
        let m = 1e-9 * (1.0 + x.abs().max(y.abs()));
        if only_view && (x < x0 - m || x > x1 + m || y < y0 - m || y > y1 + m) {
            continue;
        }
        // 断面: 縦に c を入れて巡回を戻す（flatSlice.ts の uncycle）
        let (x, y, z) = match r.slice {
            Some((plane, c)) => {
                assert_eq!(z, 0.0, "{}: 2D の点の縦の座標は 0（画面の平面の上）", r.src);
                [(c, x, y), (y, c, x), (x, y, c)][plane]
            }
            None => (x, y, z),
        };
        match out.iter_mut().find(|f| (f.x - x).abs() <= merge && (f.y - y).abs() <= merge && (f.z - z).abs() <= merge) {
            Some(f) => {
                if !f.kinds.contains(&kind) {
                    f.kinds.push(kind);
                }
                f.has_partner |= has_partner;
            }
            None => out.push(Found { x, y, z, kinds: vec![kind], filled, has_partner }),
        }
    }
    out
}

fn show(found: &[Found]) -> String {
    found.iter().map(|f| format!("({}, {}, {}) {:?}{}", f.x, f.y, f.z, f.kinds, if f.filled { "" } else { " ○" })).collect::<Vec<_>>().join("\n  ")
}

fn check(r: &Row) {
    let found = poi(r);
    let info = last_poi_info();
    for e in &r.pts {
        let near: Vec<&Found> = found.iter().filter(|f| (f.x - e.x).abs() <= r.tol && (f.y - e.y).abs() <= r.tol && (f.z - e.z).abs() <= r.tol).collect();
        assert_eq!(near.len(), 1, "{}: 正解の点 ({}, {}, {}) の近くの結果が {} 個。結果:\n  {}", r.src, e.x, e.y, e.z, near.len(), show(&found));
        let f = near[0];
        for k in &e.kinds {
            assert!(f.kinds.contains(k), "{}: ({}, {}) に種類 {k} が無い: {:?}", r.src, e.x, e.y, f.kinds);
        }
        assert_eq!(f.filled, e.filled, "{}: ({}, {}) の塗り（● = true）", r.src, e.x, e.y);
        if e.partner.is_some() {
            assert!(f.has_partner, "{}: ({}, {}) に相手の行が付いていない", r.src, e.x, e.y);
        }
    }
    if let Some(n) = r.count {
        assert_eq!(found.len(), n, "{}: 結果の点が {} 個（正解 {n} 個）:\n  {}", r.src, found.len(), show(&found));
    }
    for (k, n) in &r.kind_count {
        let got = found.iter().filter(|f| f.kinds.contains(k)).count();
        assert_eq!(got, *n, "{}: 種類 {k} の点が {got} 個（正解 {n} 個）:\n  {}", r.src, show(&found));
    }
    for f in &poi_in(r, false) {
        for k in &r.none_of {
            assert!(!f.kinds.contains(k), "{}: 出てはいけない種類 {k} が ({}, {}) に出ている", r.src, f.x, f.y);
        }
    }
    if let Some(c) = r.cut {
        assert_eq!(info.first().copied(), Some(if c { 1.0 } else { 0.0 }), "{}: last_poi_info の切った印: {info:?}", r.src);
    }
    if let Some((j, o)) = r.overlap {
        // [切った, 相手の数 m, (相手の id, 切った, 重なり) × m]
        let row = info.get(2..).unwrap_or(&[]).chunks_exact(3).find(|c| c[0] == j as f64);
        let row = row.unwrap_or_else(|| panic!("{}: last_poi_info に相手 {j} が無い: {info:?}", r.src));
        assert_eq!(row[2], o as f64, "{}: 相手 {j} との重なり（0 なし・1 一部・2 全体）: {info:?}", r.src);
    }
}

/// 時間の行: まず正解を比べ（空の結果で通らないように）、温まった後の 3 回のうち一番短い時間を測る
/// （ほかのビルドで PC が忙しいと、1 回だけでは Windows の切り替え（約 15 ms）が入って 20 ms を超えることがあった。PI3）
fn timed(r: &Row, ms: f64) {
    check(r);
    let got = (0..3)
        .map(|_| {
            let t = Instant::now();
            let _ = poi(r);
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min);
    assert!(got <= ms, "{}: {got:.1} ms（上限 {ms} ms）", r.src);
}

macro_rules! rows {
    ($($(#[$a:meta])* $name:ident => $row:expr;)*) => {
        $( $(#[$a])* #[test] fn $name() { check(&$row) } )*
    };
}

const S2: f64 = std::f64::consts::SQRT_2;
const S3: f64 = 1.7320508075688772;
const PI: f64 = std::f64::consts::PI;

/// y = sin x の V = ±10 の点（零点 kπ・極値 π/2 + kπ）
fn sin_points() -> Vec<P> {
    let mut v = vec![];
    for k in -10..=10 {
        let x = k as f64 * PI;
        if x.abs() <= 10.0 {
            v.push(p(x, 0.0, &[ZERO]));
        }
        let x = PI / 2.0 + k as f64 * PI;
        if x.abs() <= 10.0 {
            let up = k % 2 == 0;
            v.push(p(x, if up { 1.0 } else { -1.0 }, &[if up { MAX } else { MIN }]));
        }
    }
    v
}

/// y = besselJ(0, x) の V = ±10 の点（零点 6 個・極値 5 個。値は mpmath の besseljzero(0, k)・besseljzero(1, k)）
fn bessel_points() -> Vec<P> {
    let zeros = [2.4048255576957729, 5.5200781102863106, 8.6537279129110125];
    let (m1, m2) = (3.8317059702075125, 7.0155866698156188);
    let (v1, v2) = (-0.40275939570255297, 0.30011575252613256);
    let mut v = vec![p(0.0, 1.0, &[MAX, YINT])];
    for s in [1.0, -1.0] {
        for z in zeros {
            v.push(p(s * z, 0.0, &[ZERO]));
        }
        v.push(p(s * m1, v1, &[MIN]));
        v.push(p(s * m2, v2, &[MAX]));
    }
    v
}

const V3: [f64; 4] = [-3.0, 3.0, -3.0, 3.0];

/// r = 1 + 0.5 cos θ の y の極大: y′ = cos θ + 0.5 cos 2θ = 0 から cos θ = (√3 − 1)/2（指示書の 8 桁の数 (0.43301270, 1.10091737) は
/// 許し 1e-9 より粗いので、ここで計算する）
const LIMACON_TOP: (f64, f64) = {
    let c = (S3 - 1.0) / 2.0;
    let r = 1.0 + 0.5 * c;
    // sin θ = √(1 − c²) = √(√3/2)（1 − c² = (2√3)/4）
    (r * c, r * 0.9306048591020997)
};

// ---------------------------------------------------------------- 1. 今通る行（文書 15 の 1.2。陽関数）

rows! {
    cubic => row("y=x^3-3x", [-2.5, 2.5, -2.5, 2.5], vec![p(-1.0, 2.0, &[MAX]), p(1.0, -2.0, &[MIN]), p(0.0, 0.0, &[ZERO, YINT]), p(S3, 0.0, &[ZERO]), p(-S3, 0.0, &[ZERO])]).exactly();
    parabola_merges_kinds => row("y=x^2", [-2.0, 2.0, -1.0, 3.0], vec![p(0.0, 0.0, &[MIN, ZERO, YINT])]).exactly();
    sine => row("y=sin x", [-10.0, 10.0, -2.0, 2.0], sin_points()).exactly();
    bessel_j0 => row("y=besselJ(0,x)", [-10.0, 10.0, -2.0, 2.0], bessel_points()).exactly().tol(1e-8);
    constant_has_no_points => row("y=1", V3, vec![]).exactly();
    sideways_parabola => row("x=y^2", [-1.0, 3.0, -2.0, 2.0], vec![p(0.0, 0.0, &[MIN, ZERO, YINT])]).exactly();
    // 今は y 切片だけ（文書 15 の 1.2 は零点も、とあったが出ない）。PI5 で零点・端点（種類 14）が付く。種類は「含む」で比べるのでこの行は通り続ける
    sqrt_intercept => row("y=sqrt(x)", [-1.0, 3.0, -1.0, 3.0], vec![p(0.0, 0.0, &[YINT])]).exactly();
    // 2D の塗り分け z = f(x, y): 極小は縦の座標 -1（札は D23）
    fill_minimum => row("z=x^2+y^2-1", V3, vec![p3(0.0, 0.0, -1.0, &[MIN])]).exactly();
}

// ---------------------------------------------------------------- 2. PI3: 陰関数・媒介変数・極座標・平らな区間・縦の座標を使う行

rows! {
    circle => row("x^2+y^2=4", V3, vec![
        p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN]),
    ]).exactly();
    ellipse => row("x^2/4+y^2=1", V3, vec![
        p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 1.0, &[YINT, YMAX]), p(0.0, -1.0, &[YINT, YMIN]),
    ]).exactly();
    lemniscate => row("(x^2+y^2)^2=2(x^2-y^2)", [-2.0, 2.0, -2.0, 2.0], vec![
        p(0.0, 0.0, &[SELF, XINT, YINT]), p(S2, 0.0, &[XINT, XMAX]), p(-S2, 0.0, &[XINT, XMIN]),
        p(S3 / 2.0, 0.5, &[YMAX]), p(-S3 / 2.0, 0.5, &[YMAX]), p(S3 / 2.0, -0.5, &[YMIN]), p(-S3 / 2.0, -0.5, &[YMIN]),
    ]).exactly();
    // 媒介変数の曲線は「(式, 式)」で、t の範囲は `plot` の `ranges`（`.t(a, b)`）。閉じた曲線なので端点は出ない。相手の媒介変数も同じ範囲で頼む
    lissajous => row("(cos(t), sin(2t))", [-2.0, 2.0, -2.0, 2.0], vec![
        p(S2 / 2.0, 1.0, &[YMAX]), p(-S2 / 2.0, 1.0, &[YMAX]), p(S2 / 2.0, -1.0, &[YMIN]), p(-S2 / 2.0, -1.0, &[YMIN]),
        p(1.0, 0.0, &[XMAX, XINT]), p(-1.0, 0.0, &[XMIN, XINT]), p(0.0, 0.0, &[SELF]),
    ]).exactly().t(0.0, 2.0 * PI);
    parametric_parabola => row("(t, t^2)", [-5.0, 5.0, -5.0, 5.0], vec![
        p(-2.0, 4.0, &[END]), p(2.0, 4.0, &[END]), p(0.0, 0.0, &[YMIN, XINT, YINT]),
    ]).exactly().t(-2.0, 2.0);
    // (−0.5, 0) の x の極小は 2 階の導関数が 0 の平らな極値（$x + 0.5 \propto (	heta - \pi)^4$。PI3 で、符号の変わる向きで決めるようにした）
    polar_limacon => row("r=1+0.5cos(theta)", [-2.0, 2.0, -2.0, 2.0], vec![
        p(1.5, 0.0, &[RMAX, XMAX, XINT]), p(-0.5, 0.0, &[RMIN, XMIN, XINT]), p(0.0, 1.0, &[YINT]), p(0.0, -1.0, &[YINT]),
        p(LIMACON_TOP.0, LIMACON_TOP.1, &[YMAX]), p(LIMACON_TOP.0, -LIMACON_TOP.1, &[YMIN]),
    ]).exactly().polar();
    vertical_coordinate_used => row("y=x^2+z", [-2.0, 2.0, -1.0, 3.0], vec![p3(0.0, 0.0, 0.0, &[MIN, ZERO, YINT])]).exactly();
    // 平らな区間の上に停留点（種類 5）が並ばない
    floor_has_no_stationary_points => row("y=floor(x)", V3, vec![]).none_of(&[STATIONARY]);
    // 値が 0 で一定の区間（[0, 1)）に零点が並ばない（PI3 で見つけた。前は標本の点ごとに零点が出ていた）
    floor_has_no_zero_run => row("y=floor(x)", V3, vec![]).kind_count(ZERO, 0);
    sqrt_over_sqrt_has_no_stationary_points => row("y=sqrt(x)/sqrt(x)", V3, vec![]).none_of(&[STATIONARY]);
    // V = ±30（R = ±45）の中の点を 100 個で切り、切った印が立つ。零点は 191 個ある
    too_many_points_are_cut => row("y=sin(10x)", [-30.0, 30.0, -2.0, 2.0], vec![]).count(100).cut(true);
}

// ---------------------------------------------------------------- 3. PI4: 別の行との交点

const V_PARABOLA: [f64; 4] = [-3.0, 3.0, -1.0, 7.0];

rows! {
    parabola_and_line => row("y=x^2", V_PARABOLA, vec![
        cross(1.0 - S2, 3.0 - 2.0 * S2, 0, &[CROSS]), cross(1.0 + S2, 3.0 + 2.0 * S2, 0, &[CROSS]), p(0.0, 0.0, &[MIN, ZERO, YINT]),
    ]).with(&["y=2x+1"]).exactly();
    circle_and_diagonal => row("x^2+y^2=4", V3, vec![
        cross(S2, S2, 0, &[CROSS]), cross(-S2, -S2, 0, &[CROSS]),
        p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN]),
    ]).with(&["y=x"]).exactly();
    circle_and_x_axis => row("x^2+y^2=4", V3, vec![
        cross(2.0, 0.0, 0, &[CROSS, XINT, XMAX]), cross(-2.0, 0.0, 0, &[CROSS, XINT, XMIN]),
        p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN]),
    ]).with(&["y=0"]).exactly();
    circle_and_parabola => row("x^2+y^2=4", V3, vec![
        cross(1.51748991, 1.30277564, 0, &[CROSS]), cross(-1.51748991, 1.30277564, 0, &[CROSS]),
        p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN]),
    ]).with(&["y=x^2-1"]).exactly().tol(1e-8);
    // 接点（符号が変わらない 0）。許しは V の幅の 1e-6
    tangent_point => row("y=cos(x)", [-3.0, 3.0, -2.0, 2.0], vec![
        cross(0.0, 1.0, 0, &[CROSS, MAX, YINT]), p(PI / 2.0, 0.0, &[ZERO]), p(-PI / 2.0, 0.0, &[ZERO]),
    ]).with(&["y=1"]).exactly().tol(1e-6);
    // 6 重根の接点。2 つとも多項式なので厳密な点で置き換わり、1 点になる
    sixfold_tangent => row("y=(x-1)^6", [-1.0, 3.0, -1.0, 2.0], vec![cross(1.0, 0.0, 0, &[CROSS, MIN, ZERO])]).with(&["y=0"]).kind_count(CROSS, 1).tol(1e-6);
    // 重なり: 重なりの中の符号の変わり目は捨て、重なりの端も点にしない。重なりは last_poi_info（0 なし・1 一部・2 全体）
    abs_and_line_overlap_partly => row("y=abs(x)", V3, vec![]).with(&["y=x"]).none_of(&[CROSS]).overlap(0, 1);
    line_and_same_line_overlap_fully => row("y=x", V3, vec![]).with(&["2y=2x"]).none_of(&[CROSS]).overlap(0, 2);
    circle_and_polar_circle_overlap_fully => row("x^2+y^2=4", V3, vec![]).with(&["r=2"]).none_of(&[CROSS]).overlap(0, 2);
    parametric_parabola_and_line => row("(t, t^2)", [-5.0, 5.0, -5.0, 5.0], vec![
        cross(1.0 - S2, 3.0 - 2.0 * S2, 0, &[CROSS]), p(-2.0, 4.0, &[END]), p(2.0, 4.0, &[END]), p(0.0, 0.0, &[YMIN, XINT, YINT]),
    ]).with(&["(t, 2t+1)"]).exactly().t(-2.0, 2.0);
    // 相手ごとに 100 個で切る（191 個ある）。自分の点（極値）も 100 個で切られるので、交点だけ数える
    too_many_crossings_are_cut => row("y=sin(10x)", [-30.0, 30.0, -2.0, 2.0], vec![]).with(&["y=0"]).kind_count(CROSS, 100).cut(true);
    // 陰関数どうし（多項式でないので厳密な点を使わない道。折れ線の上の符号の変わり目 → (F_A, F_B) のニュートン法）
    implicit_pair_numeric => row("x^2+y^2=4", V3, vec![cross(S2, S2, 0, &[CROSS]), cross(-S2, -S2, 0, &[CROSS])]).with(&["exp(x-y)=1"]).kind_count(CROSS, 2);
    // 陰関数どうしの全体の重なり（多項式でも、重なれば厳密な点を使わない）
    circle_and_scaled_circle_overlap_fully => row("x^2+y^2=4", V3, vec![]).with(&["2x^2+2y^2=8"]).none_of(&[CROSS]).overlap(0, 2);
    // 媒介変数どうしの全体の重なり（相手の曲線までの距離）
    parametric_circles_overlap_fully => row("(2cos(t), 2sin(t))", V3, vec![]).with(&["(2cos(-t), 2sin(-t))"]).none_of(&[CROSS]).overlap(0, 2).t(0.0, 2.0 * PI);
    // 極（y = 1/x と y = 0 の符号の変わり目）・跳び（floor）は交点にしない
    pole_is_not_a_crossing => row("y=1/x", V3, vec![]).with(&["y=0"]).none_of(&[CROSS]);
    jump_is_not_a_crossing => row("y=floor(x)", V3, vec![]).with(&["y=0.5"]).none_of(&[CROSS]);
    // 2 つの相手が同じ点を通る: 1 つの点に相手が 2 つ（札は「交点（式 2・式 3）」）
    two_partners_same_point => row("y=x^2", V_PARABOLA, vec![cross(1.0, 1.0, 0, &[CROSS])]).with(&["y=1", "x=1"]).kind_count(CROSS, 2);
}

/// 点の行・2D の塗り分けは相手にならない（D12。last_poi_info の相手の数 m に入らない）
#[test]
fn non_curve_rows_are_not_partners() {
    let r = row("y=x", V3, vec![]).with(&["(1, 1)", "z=x^2+y^2"]).none_of(&[CROSS]);
    check(&r);
    assert_eq!(last_poi_info().get(1).copied(), Some(0.0), "相手の数: {:?}", last_poi_info());
}

/// 同じ点に相手が 2 つあれば、last_poi に交点が相手ごとに 1 つずつ並ぶ（画面の札が「交点（式 2・式 3）」にする）
#[test]
fn crossing_lists_every_partner() {
    let r = row("y=x^2", V_PARABOLA, vec![]).with(&["y=1", "x=1"]);
    poi(&r);
    let raw = last_poi();
    let ids: Vec<f64> = raw.chunks_exact(STRIDE).filter(|c| c[3] as u8 == CROSS && (c[0] - 1.0).abs() < 1e-9 && (c[1] - 1.0).abs() < 1e-9).map(|c| c[5]).collect();
    assert_eq!(ids, vec![0.0, 1.0], "{raw:?}");
}

// ---------------------------------------------------------------- 4. PI5: 範囲と ● ・○
// Desmos の波括弧 `y=x^2\{0<x\le1\}` は latex.ts が `y=x^2, 0<x<=1` にする（web/src/lib/latex.test.ts の PI5 の行）。ここでは読み替えた後の式

const V_UNIT: [f64; 4] = [-1.0, 2.0, -1.0, 2.0];

rows! {
    range_open_closed => row("y=x^2, 0<x<=1", V_UNIT, vec![open(0.0, 0.0, &[END]), p(1.0, 1.0, &[END])]).exactly().none_of(&[MIN, ZERO, YINT]);
    range_closed_both => row("y=x^2, -1<=x<=1", V_UNIT, vec![p(-1.0, 1.0, &[END]), p(1.0, 1.0, &[END]), p(0.0, 0.0, &[MIN, ZERO, YINT])]).exactly();
    corners_closed => row("y<=x, y>=x^2", V_UNIT, vec![p(0.0, 0.0, &[CORNER]), p(1.0, 1.0, &[CORNER])]).kind_count(CORNER, 2);
    corners_open => row("y<x, y>x^2", V_UNIT, vec![open(0.0, 0.0, &[CORNER]), open(1.0, 1.0, &[CORNER])]).kind_count(CORNER, 2);
    corners_half_open => row("y<=x, y>x^2", V_UNIT, vec![open(0.0, 0.0, &[CORNER]), open(1.0, 1.0, &[CORNER])]).kind_count(CORNER, 2);
    open_region_boundary_point => row("y<x^2", V_UNIT, vec![open(0.0, 0.0, &[MIN, ZERO, YINT])]).exactly();
    disk_and_axis => row("x^2+y^2<=4", V3, vec![cross(2.0, 0.0, 0, &[CROSS]), cross(-2.0, 0.0, 0, &[CROSS])]).with(&["y=0"]).kind_count(CROSS, 2);
    upper_half_circle_closed => row("x^2+y^2=4, y>=0", V3, vec![
        p(2.0, 0.0, &[END, XINT]), p(-2.0, 0.0, &[END, XINT]), p(0.0, 2.0, &[YINT, YMAX]),
    ]).exactly();
    // y > 0 では (±2, 0) は ○ の端点だけで、x 切片は付かない
    upper_half_circle_open => row("x^2+y^2=4, y>0", V3, vec![
        open(2.0, 0.0, &[END]), open(-2.0, 0.0, &[END]), p(0.0, 2.0, &[YINT, YMAX]),
    ]).exactly().none_of(&[XINT]);
    sqrt_end_is_filled => row("y=sqrt(x)", [-1.0, 3.0, -1.0, 3.0], vec![p(0.0, 0.0, &[END, ZERO, YINT])]).exactly();
    removable_singularity_end_is_open => row("y=sqrt(x)/sqrt(x)", [-1.0, 3.0, -1.0, 3.0], vec![open(0.0, 1.0, &[END])]).exactly();
    // 跳び: x = 1 の左の極限 (1, 0) は ○、右の値 (1, 1) は ●（V に整数は 1 つだけ）
    floor_jump => row("y=floor(x)", [0.5, 1.5, -1.0, 2.0], vec![open(1.0, 0.0, &[END]), p(1.0, 1.0, &[END])]).exactly();
    // 値が発散する切れ目は端点にしない（今は端点が無いので通る。PI5 で端点を足すときに壊さない見張り）
    reciprocal_has_no_end => row("y=1/x", V3, vec![]).none_of(&[END]);
    // 範囲の外の交点（1 ± √2 のうち、範囲の外のもの）は出ない
    crossing_outside_range_is_dropped => row("y=x^2, 0<x<=1", V_PARABOLA, vec![]).with(&["y=2x+1"]).none_of(&[CROSS]);
    // 相手の行が範囲つき・領域（PI5 で相手にした）: 相手の範囲の外・領域の境界でない所の交点は出ない
    ranged_partner_drops_outside => row("y=2x+1", V_PARABOLA, vec![]).with(&["y=x^2, 0<x<=1"]).none_of(&[CROSS]);
    region_partner_boundary => row("y=0", V3, vec![cross(2.0, 0.0, 0, &[CROSS]), cross(-2.0, 0.0, 0, &[CROSS])]).with(&["x^2+y^2<4"]).kind_count(CROSS, 2);
    // 範囲の境目に接するだけ（y = x² と y ≥ 0）: 原点は範囲の中の点で、端点ではない
    range_touching_is_not_an_end => row("y=x^2, y>=0", V_UNIT, vec![p(0.0, 0.0, &[MIN, ZERO, YINT])]).exactly().none_of(&[END]);
    // 媒介変数の曲線を切り取る: 端点は範囲の境目と t の範囲の端
    ranged_parametric => row("(t, t^2), x>=0", [-3.0, 3.0, -1.0, 5.0], vec![p(0.0, 0.0, &[END]), p(2.0, 4.0, &[END])]).exactly().t(-2.0, 2.0);
}

/// BD2 の白丸・黒丸（文書 11）と、注目する点の塗りが同じ（同じ BD1 の所属の中心で決める。文書 15 の PI5 の完了の条件）。
/// 白丸の所の点は ○、黒丸の所の点は ●。正解の角は、○ なら BD2 の白丸、● なら黒丸の所にある（`y<=x, y>x^2` の角は白丸・`x^2+y^2≠0` で抜いた角も白丸・
/// 開いた円板と閉じた円板の和の交わりは黒丸）
#[test]
fn region_fill_matches_bd2_marks() {
    // 抜いた角の行は V3（V_UNIT（R = [−1.75, 2.75]）では BD2 の白丸が出ない。docs/debug-log.md の PI5）
    let rows: [(&str, [f64; 4], Vec<P>); 3] = [
        ("y<=x, y>x^2", V_UNIT, vec![open(0.0, 0.0, &[CORNER]), open(1.0, 1.0, &[CORNER])]),
        ("0<=x<=1,0<=y<=1,x^2+y^2≠0", V3, vec![open(0.0, 0.0, &[CORNER])]),
        ("x^2+y^2<1∨(x-1)^2+y^2<=1", V_UNIT, vec![p(0.5, S3 / 2.0, &[CORNER]), p(0.5, -S3 / 2.0, &[CORNER])]),
    ];
    for (src, view, want) in rows {
        let r = row(src, view, want.clone());
        check(&r);
        let found = poi(&r);
        let [x0, x1, y0, y1] = r.view;
        let (cx, cy, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) * 0.75, (y1 - y0) * 0.75);
        let dom = [cx - hx, cx + hx, cy - hy, cy + hy, -3.0, 3.0];
        definitions("");
        let mut m = plot(src, &dom, 150, 80, "t", &r.t, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"));
        let (holes, marks) = (m.take_holes(), m.take_marks());
        let near = |pts: &[f32], f: &Found| pts.chunks_exact(3).any(|q| (q[0] as f64 - f.x).abs() < 1e-3 && (q[1] as f64 - f.y).abs() < 1e-3);
        for e in &want {
            let at = |pts: &[f32]| pts.chunks_exact(3).any(|q| (q[0] as f64 - e.x).abs() < 1e-3 && (q[1] as f64 - e.y).abs() < 1e-3);
            let (mark, name) = if e.filled { (&marks, "黒丸") } else { (&holes, "白丸") };
            assert!(at(mark), "{src}: ({}, {}) に BD2 の{name}が無い: 白丸 {holes:?} 黒丸 {marks:?}", e.x, e.y);
        }
        for f in &found {
            if near(&holes, f) {
                assert!(!f.filled, "{src}: BD2 の白丸 ({}, {}) の点が ●", f.x, f.y);
            }
            if near(&marks, f) {
                assert!(f.filled, "{src}: BD2 の黒丸 ({}, {}) の点が ○", f.x, f.y);
            }
        }
        // 白丸・黒丸の所には、点がある（角・境界の線の点）
        for q in holes.chunks_exact(3).chain(marks.chunks_exact(3)) {
            let (x, y) = (q[0] as f64, q[1] as f64);
            if x < x0 || x > x1 || y < y0 || y > y1 {
                continue;
            }
            assert!(found.iter().any(|f| (x - f.x).abs() < 1e-3 && (y - f.y).abs() < 1e-3), "{src}: BD2 の印 ({x}, {y}) に点が無い:\n  {}", show(&found));
        }
    }
}

// ---------------------------------------------------------------- 5. PI6: 断面

rows! {
    // x^2+y^2+z^2=4 の xy 平面 c = 1: 切り口は半径 √3 の円。札の 3 つ目の座標が c
    sphere_xy_slice => row("x^2+y^2+z^2=4", V3, vec![
        p3(S3, 0.0, 1.0, &[XINT, XMAX]), p3(-S3, 0.0, 1.0, &[XINT, XMIN]), p3(0.0, S3, 1.0, &[YINT, YMAX]), p3(0.0, -S3, 1.0, &[YINT, YMIN]),
    ]).slice(2, 1.0).exactly();
    // c = 0 の切り口は、x^2+y^2=4 の行（PI3）と同じ点
    sphere_xy_slice_at_zero => row("x^2+y^2+z^2=4", V3, vec![
        p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN]),
    ]).slice(2, 0.0).exactly();
    // yz 平面 c = 0.5（画面の横 = y・縦 = z）: 半径 √3.75 の円。1 つ目の座標が c
    sphere_yz_slice => row("x^2+y^2+z^2=4", V3, vec![
        p3(0.5, R375, 0.0, &[XINT, XMAX]), p3(0.5, -R375, 0.0, &[XINT, XMIN]), p3(0.5, 0.0, R375, &[YINT, YMAX]), p3(0.5, 0.0, -R375, &[YINT, YMIN]),
    ]).slice(0, 0.5).exactly();
    // zx 平面 c = −1（画面の横 = z・縦 = x）: 2 つ目の座標が c
    sphere_zx_slice => row("x^2+y^2+z^2=4", V3, vec![
        p3(0.0, -1.0, S3, &[XINT, XMAX]), p3(0.0, -1.0, -S3, &[XINT, XMIN]), p3(S3, -1.0, 0.0, &[YINT, YMAX]), p3(-S3, -1.0, 0.0, &[YINT, YMIN]),
    ]).slice(1, -1.0).exactly();
    // 縦の座標を使う陽関数: c = 1 で y = x^2 + 1
    explicit_uses_vertical_slice => row("y=x^2+z", V3, vec![p3(0.0, 1.0, 1.0, &[MIN, YINT])]).slice(2, 1.0).exactly();
    // 切り口の z = f(x, y) は塗り分けでなく等高線 f = c（c = 1 で半径 1 の円。2D の塗り分けの極小は出ない）
    paraboloid_slice_contour => row("z=x^2+y^2", V3, vec![
        p3(1.0, 0.0, 1.0, &[XINT, XMAX]), p3(-1.0, 0.0, 1.0, &[XINT, XMIN]), p3(0.0, 1.0, 1.0, &[YINT, YMAX]), p3(0.0, -1.0, 1.0, &[YINT, YMIN]),
    ]).slice(2, 1.0).exactly();
    // 範囲つきの等高線（x ≥ 0 の半円。端点 (0, ±1, 1) は ●）
    paraboloid_slice_contour_range => row("z=x^2+y^2, x>=0", V3, vec![
        p3(1.0, 0.0, 1.0, &[XINT, XMAX]), p3(0.0, 1.0, 1.0, &[END]), p3(0.0, -1.0, 1.0, &[END]),
    ]).slice(2, 1.0).exactly();
    // 縦の座標を使わない行も、切り口では 3 つ目が c（形は c によらない）
    explicit_flat_slice => row("y=x^2-1", V3, vec![p3(-1.0, 0.0, 2.0, &[ZERO]), p3(1.0, 0.0, 2.0, &[ZERO]), p3(0.0, -1.0, 2.0, &[MIN, YINT])]).slice(2, 2.0).exactly();
    // 相手の行も同じ断面（c = 1 で y = z は y = 1）
    sphere_slice_partner => row("x^2+y^2+z^2=4", V3, vec![
        P { z: 1.0, ..cross(S2, 1.0, 0, &[CROSS]) }, P { z: 1.0, ..cross(-S2, 1.0, 0, &[CROSS]) },
    ]).with(&["y=z"]).slice(2, 1.0).kind_count(CROSS, 2);
    // 範囲つきの行も同じ断面（c = 1 で y ≥ 1。端点 (±√2, 1, 1) は ●）
    sphere_slice_range => row("x^2+y^2+z^2=4, y>=z", V3, vec![
        p3(S2, 1.0, 1.0, &[END]), p3(-S2, 1.0, 1.0, &[END]), p3(0.0, S3, 1.0, &[YINT, YMAX]),
    ]).slice(2, 1.0).exactly();
    // 不等式の領域の境界も同じ断面（c = 1 で半径 √3 の円板）
    ball_slice_region => row("x^2+y^2+z^2<=4", V3, vec![
        p3(S3, 0.0, 1.0, &[XINT, XMAX]), p3(-S3, 0.0, 1.0, &[XINT, XMIN]), p3(0.0, S3, 1.0, &[YINT, YMAX]), p3(0.0, -S3, 1.0, &[YINT, YMIN]),
    ]).slice(2, 1.0).exactly();
}

/// √3.75（球 x^2+y^2+z^2=4 の x = 0.5 の切り口の半径）
const R375: f64 = 1.9364916731037085;

// ---------------------------------------------------------------- 6. 時間の行（上限はネイティブの --release。PI4 の行は `-- --ignored` で流す）

/// 多項式の相手 10 行（傾き 0.2〜2 の直線）
const TEN_LINES: [&str; 10] = ["y=0.2x", "y=0.4x", "y=0.6x", "y=0.8x", "y=x", "y=1.2x", "y=1.4x", "y=1.6x", "y=1.8x", "y=2x"];

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_bessel_j0() {
    timed(&row("y=besselJ(0,x)", [-10.0, 10.0, -2.0, 2.0], bessel_points()).exactly().tol(1e-8), 30.0);
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_circle() {
    timed(&row("x^2+y^2=4", V3, vec![p(2.0, 0.0, &[XINT, XMAX]), p(-2.0, 0.0, &[XINT, XMIN]), p(0.0, 2.0, &[YINT, YMAX]), p(0.0, -2.0, &[YINT, YMIN])]).exactly(), 10.0);
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_lissajous() {
    timed(&row("(cos(t), sin(2t))", [-2.0, 2.0, -2.0, 2.0], vec![p(1.0, 0.0, &[XMAX, XINT]), p(-1.0, 0.0, &[XMIN, XINT]), p(0.0, 0.0, &[SELF])]).count(7).t(0.0, 2.0 * PI), 5.0);
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_sqrt_over_sqrt() {
    timed(&row("y=sqrt(x)/sqrt(x)", V3, vec![]).none_of(&[STATIONARY]), 5.0);
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_many_crossings() {
    timed(&row("y=sin(10x)", [-30.0, 30.0, -2.0, 2.0], vec![]).with(&["y=0"]).kind_count(CROSS, 100), 100.0);
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_ten_polynomial_partners() {
    timed(&row("x^2+y^2=4", V3, vec![]).with(&TEN_LINES).kind_count(CROSS, 20), 100.0);
}

// ---- PI2: 注目する点だけの頼み（poi_spec の only）・縦の座標を使う行 ----

/// 2D の plot（`poi` と同じ引数。flags = 16）。結果の三角形・点の数
fn draw_2d(src: &str, dom: &[f64; 6]) -> (usize, usize) {
    definitions("");
    let r = plot(src, dom, 150, 80, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, true, 16)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    (r.indices().len(), r.positions().len())
}

#[test]
fn poi_only_returns_points_without_mesh() {
    let dom = [-15.0, 15.0, -15.0, 15.0, -3.0, 3.0];
    // ふつうの頼み: 曲線と注目する点
    let (_, n) = draw_2d("y=x^3-3x", &dom);
    assert!(n > 0, "曲線が無い");
    let full = last_poi();
    assert_eq!(full.len(), 6 * STRIDE, "y=x^3-3x の注目する点 6 個: {full:?}");
    // 注目する点だけの頼み: 同じ点で、図形は空
    poi_spec("", &[-10.0, 10.0, -10.0, 10.0], true);
    let (tri, n) = draw_2d("y=x^3-3x", &dom);
    assert_eq!((tri, n), (0, 0), "only の頼みで図形を作った");
    assert_eq!(last_poi(), full);
    // 頼み方は次の 1 回だけ（その次はふつうに図形を作る）
    let (_, n) = draw_2d("y=x^3-3x", &dom);
    assert!(n > 0, "only が次の呼び出しに残った");
    // 陽関数でない行の only の頼みも、空の結果を返す（誤りにしない）
    poi_spec("", &[-10.0, 10.0, -10.0, 10.0], true);
    assert_eq!(draw_2d("x^2+y^2=4", &dom), (0, 0));
}

#[test]
fn uses_vertical_in_2d() {
    let dom = [-15.0, 15.0, -15.0, 15.0, -3.0, 3.0];
    for (src, want) in [("y=x^2", false), ("y=x^2+z", true), ("x^2+y^2=4", false), ("x^2+y^2+z=4", true), ("z=x^2+y^2-1", true)] {
        draw_2d(src, &dom);
        assert_eq!(last_uses_vertical(), want, "{src}");
    }
}
