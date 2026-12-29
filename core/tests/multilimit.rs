//! 多変数の極限（文書 2 `docs/plan-analysis.md` の X0）: 存在しない極限に値を出さないこと（経路で値が違う・放物線でだけ違う）と、
//! 本当に近づく式で「近づいて見える」こと。画面と同じ入口（`graph_core::plot`）で描いて、結果の並び（`multi_limit`）・経路の式・値（V0）を確かめる

use graph_core::{plot, MeshResult};

/// 表示範囲 [−3, 3]³ で描く。`flat` は 2D 表示
fn run_with(src: &str, params: &[(&str, f64)], flat: bool) -> Result<MeshResult, String> {
    graph_core::definitions("");
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    std::panic::catch_unwind(|| {
        plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
        .ok()
    })
    .ok()
    .flatten()
    .ok_or_else(|| format!("{src} が描けない"))
}

fn run(src: &str) -> MeshResult {
    run_with(src, &[], false).unwrap_or_else(|e| panic!("{e}"))
}

/// 結果の並び（`MultiReport::flatten`）を読んだもの
struct Read {
    verdict: u8,
    value: f64,
    a: i64,
    b: i64,
    /// 経路ごとの (形 6 個, 状態, 値)
    paths: Vec<([f64; 6], u8, f64)>,
    texts: Vec<String>,
}

fn read(m: &MeshResult) -> Read {
    let f = m.multi_limit();
    assert!(!f.is_empty(), "多変数の極限の結果が無い（{}）", m.kind());
    let n = f[0] as usize;
    let at = 1 + n;
    let count = f[at + 4] as usize;
    let paths = (0..count)
        .map(|i| {
            let p = &f[at + 5 + 8 * i..at + 13 + 8 * i];
            (p[..6].try_into().unwrap(), p[6] as u8, p[7])
        })
        .collect();
    let texts = m.multi_limit_paths().split('\n').map(String::from).collect();
    Read { verdict: f[at] as u8, value: f[at + 1], a: f[at + 2] as i64, b: f[at + 3] as i64, paths, texts }
}

const UNKNOWN: u8 = 0;
const LOOKS: u8 = 1;
const DIFFER: u8 = 2;
const INFINITE: u8 = 4;

/// 定数の式の値の欄（V0）に値があるか
fn has_value(m: &MeshResult) -> bool {
    !m.values().is_empty() && m.values()[0] != 0.0
}

/// 値の欄の実数（`[形, 個数, 長さ, numeric, 全部の個数, re, im]`）
fn shown_value(m: &MeshResult) -> f64 {
    let v = m.values();
    assert!(v.len() >= 7 && v[0] == 1.0, "値の欄が無い: {v:?}");
    v[5]
}

#[test]
fn different_values_along_lines() {
    // xy/(x² + y²): y = 0 に沿うと 0、y = x に沿うと 0.5。存在しないので値を出さない
    let m = run("@mlim((x,y),(0,0)) (x y)/(x^2+y^2)");
    assert_eq!(m.kind(), "多変数の極限");
    let r = read(&m);
    assert_eq!(r.verdict, DIFFER);
    let (a, b) = (r.a as usize, r.b as usize);
    assert_eq!((r.paths[a].1, r.paths[a].2), (1, 0.0), "{}", r.texts[a]);
    assert_eq!(r.texts[a], "y = 0（x > 0）");
    assert!((r.paths[b].2 - 0.5).abs() < 1e-12, "{}: {}", r.texts[b], r.paths[b].2);
    assert_eq!(r.texts[b], "y = x（x > 0）");
    assert!(!has_value(&m), "存在しない極限に値を出した: {:?}", m.values());

    // 近づく点をずらしても同じ（(x − 1)(y − 2)/((x − 1)² + (y − 2)²) の (1, 2)）
    let r = read(&run("@mlim((x,y),(1,2)) ((x-1)(y-2))/((x-1)^2+(y-2)^2)"));
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(r.texts[r.b as usize], "y − 2 = x − 1（x > 1）");
    assert!((r.paths[r.b as usize].2 - 0.5).abs() < 1e-9);
}

#[test]
fn different_only_along_a_parabola() {
    // x²y/(x⁴ + y²): 直線はすべて 0 なのに、y = x² に沿うと 0.5。直線だけで「0 に近づいて見える」と言わない
    let m = run("@mlim((x,y),(0,0)) (x^2 y)/(x^4+y^2)");
    let r = read(&m);
    for (p, t) in r.paths.iter().zip(&r.texts).filter(|(p, _)| p.0[0] == 1.0) {
        assert_eq!(p.1, 1, "{t}");
        assert!(p.2.abs() < 1e-9, "{t}: {}", p.2);
    }
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(r.texts[r.b as usize], "y = x²（x > 0）");
    assert!((r.paths[r.b as usize].2 - 0.5).abs() < 1e-12);
    assert!(!has_value(&m));
    // x = y² の向き（x y²/(x² + y⁴)）も見落とさない
    let r = read(&run("@mlim((x,y),(0,0)) (x y^2)/(x^2+y^4)"));
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(r.texts[r.b as usize], "x = y²（y > 0）");
}

#[test]
fn limits_that_look_like_values() {
    // x²y²/(x² + y²) → 0、sin(x² + y²)/(x² + y²) → 1: どの経路でも近づいて見える（値は ≈）
    let m = run("@mlim((x,y),(0,0)) (x^2 y^2)/(x^2+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, LOOKS, "{:?}", r.paths.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
    assert!(r.value.abs() < 1e-9);
    assert!(r.paths.iter().all(|p| p.1 == 1));
    assert!(shown_value(&m).abs() < 1e-9);
    assert_eq!(m.values()[3], 1.0, "数値の手続きを通った値（≈）");

    let m = run("@mlim((x,y),(0,0)) sin(x^2+y^2)/(x^2+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, LOOKS);
    assert!((r.value - 1.0).abs() < 1e-9);
    assert!((shown_value(&m) - 1.0).abs() < 1e-9);

    // 原点でない点の連続な式（経路の点を丸めなしに表せない所は使わない）: x² + y² → 5
    // 中身は直後の項（1 変数の極限と同じ）なので、和は括弧で囲む
    let m = run("@mlim((x,y),(1,2)) (x^2+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, LOOKS, "{:?}", r.paths.iter().zip(&r.texts).filter(|p| p.0 .1 != 1).collect::<Vec<_>>());
    assert!((r.value - 5.0).abs() < 1e-9);

    // 極限が 0 に近く、中身に桁落ちのある式（e^(x+y) − 1 − x − y)/√(x² + y²) → 0: 雑音を「振動」と言わない
    let r = read(&run("@mlim((x,y),(0,0)) (e^(x+y)-1-x-y)/sqrt(x^2+y^2)"));
    assert_eq!(r.verdict, LOOKS);
    assert!(r.value.abs() < 1e-6);

    // 全微分の定義の式（極限 0）。中身の桁落ちで、経路の値が 10⁻⁶ ほどずれたり（(−0.75, −3)）、近づく先のすぐそばの偽の値
    // ±1.76 × 10⁻⁵ に経路の両側がそろったり（(−1.8, −0.6)）、許す幅の 1.5 倍で判定できなかったり（(3, −2.7)）して、
    // 「存在しない」「判定できない」と出ていた点（3D の曲面の最初の格子の点。`limit_forms.rs` の点ごとの極限）
    for (x, y) in [(-0.7499996699999998, -2.99999922), (-1.7999994599999998, -0.5999996999999997), (2.9999995800000003, -2.6999992799999997)] {
        let src = format!(
            "@mlim((h,k),(0,0)) ((sin({x:?}+h) cos({y:?}+k) - sin({x:?}) cos({y:?}) - h cos({x:?}) cos({y:?}) + k sin({x:?}) sin({y:?}))/sqrt(h^2+k^2))"
        );
        let r = read(&run(&src));
        assert_eq!(r.verdict, LOOKS, "({x}, {y}): {:?}", r.paths.iter().zip(&r.texts).filter(|p| p.0 .1 != 1 || p.0 .2.abs() > 1e-6).collect::<Vec<_>>());
        assert!(r.value.abs() < 1e-6);
    }
}

#[test]
fn diverging_and_oscillating() {
    // 1/(x² + y²): どの経路でも +∞
    let m = run("@mlim((x,y),(0,0)) 1/(x^2+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, INFINITE);
    assert_eq!(r.value, f64::INFINITY);
    assert!(!has_value(&m));
    // x/(x² + y²): 右から +∞、左から −∞（違う値）
    let r = read(&run("@mlim((x,y),(0,0)) x/(x^2+y^2)"));
    assert_eq!(r.verdict, DIFFER);
    // sin(1/(x² + y²)): どの経路でも振動
    let r = read(&run("@mlim((x,y),(0,0)) sin(1/(x^2+y^2))"));
    assert_eq!(r.verdict, 3);
    // (x² + y²) sin(1/(x² + y²)) → 0（はさみうち）
    let r = read(&run("@mlim((x,y),(0,0)) (x^2+y^2) sin(1/(x^2+y^2))"));
    assert_eq!(r.verdict, LOOKS);
    assert!(r.value.abs() < 1e-9);
}

#[test]
fn three_variables() {
    // (xy + yz + zx)/(x² + y² + z²): 軸で 0、x = y = z で 1
    let m = run("@mlim((x,y,z),(0,0,0)) (x y+y z+z x)/(x^2+y^2+z^2)");
    let r = read(&m);
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(r.paths[r.a as usize].2, 0.0);
    assert_eq!(r.texts[r.a as usize], "y = 0, z = 0（x > 0）");
    assert!((r.paths[r.b as usize].2 - 1.0).abs() < 1e-12);
    assert_eq!(r.texts[r.b as usize], "y = x, z = x（x > 0）");
    // sin(x² + y² + z²)/(x² + y² + z²) → 1
    let r = read(&run("@mlim((x,y,z),(0,0,0)) sin(x^2+y^2+z^2)/(x^2+y^2+z^2)"));
    assert_eq!(r.verdict, LOOKS);
    assert!((r.value - 1.0).abs() < 1e-9);
}

#[test]
fn undefined_paths_are_not_counted() {
    // √x · y: x < 0 の経路は定義されない（数えない）。数えた経路はすべて 0
    let r = read(&run("@mlim((x,y),(0,0)) sqrt(x) y"));
    assert_eq!(r.verdict, LOOKS);
    assert!(r.paths.iter().any(|p| p.1 == 5), "定義されない経路がある");
    // 全部の経路で定義されない
    let r = read(&run("@mlim((x,y),(0,0)) sqrt(-1-x^2-y^2)"));
    assert_eq!(r.verdict, UNKNOWN);
}

#[test]
fn drawing() {
    // 3D: 元の関数の曲面（面がある）と、経路の線・経路の行き先の白丸（0 と 0.5 を含む）
    let mut m = run("@mlim((x,y),(0,0)) (x y)/(x^2+y^2)");
    assert!(!m.curve() && !m.positions().is_empty(), "曲面を描く");
    let paths = m.take_multi_paths();
    let values = m.take_multi_path_values();
    assert_eq!(paths.len(), 3 * values.len());
    assert!(paths.iter().filter(|v| v.is_finite()).count() > 100);
    let holes = m.take_holes();
    let heights: Vec<f32> = holes.chunks_exact(3).map(|p| p[2]).collect();
    assert!(heights.iter().any(|h| h.abs() < 1e-6) && heights.iter().any(|h| (h - 0.5).abs() < 1e-6), "{heights:?}");
    // 2D: 経路の線（平面の上）と、近づく点の白丸
    let mut m = run_with("@mlim((x,y),(1,2)) ((x-1)(y-2))/((x-1)^2+(y-2)^2)", &[], true).unwrap();
    assert!(read(&m).verdict == DIFFER);
    let paths = m.take_multi_paths();
    assert!(paths.chunks_exact(3).filter(|p| p[0].is_finite()).all(|p| p[2] == 0.0));
    assert_eq!(m.take_holes(), vec![1.0, 2.0, 0.0]);
}

#[test]
fn notation_and_binding() {
    // 近づく先にスライダー: 結果はスライダーの値で変わる（使ったパラメータに数える）
    let m = run_with("@mlim((x,y),(a,0)) (x-a)^2 y^2/((x-a)^2+y^2)", &[("a", 1.5)], false).unwrap();
    assert_eq!(read(&m).verdict, LOOKS);
    assert_eq!(m.used_params(), "a");
    // 式の中に組み込む: 近づいて見えるならその値（z = 1 + 1 の平面）
    let m = run("z = 1 + @mlim((h,k),(0,0)) sin(h^2+k^2)/(h^2+k^2)");
    assert!(m.positions().chunks_exact(3).all(|p| (p[2] - 2.0).abs() < 1e-6));
    // 存在しない極限を式の中に組み込むと、理由の誤り
    assert!(run_with("z = 1 + @mlim((h,k),(0,0)) (h k)/(h^2+k^2)", &[], false).is_err());
    // 変数の数と近づく先の成分の数が違う・同じ変数が 2 回・近づく先に極限の変数を使う
    for src in ["@mlim((x,y),(0,0,0)) x", "@mlim((x,x),(0,0)) x", "@mlim((x,y),(y,0)) x", "@mlim((x,y),(0,0),1) x"] {
        assert!(run_with(src, &[], false).is_err(), "{src}");
    }
    // 中身の変数は、外の同じ名前（座標）を隠す: 極限の変数を (x, y) と書いても、座標の関数にならない
    let m = run("@mlim((x,y),(0,0)) (x^2 y^2)/(x^2+y^2)");
    assert!(m.pointwise().is_empty());
}

/// 時間: 初等関数の式で 2 変数 150 ms・3 変数 300 ms 以内（文書 2 の X0 の完了の条件。曲面を描く時間も含む。3 回の最短）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn multivariable_limits_are_fast() {
    let cases = [
        ("@mlim((x,y),(0,0)) (x y)/(x^2+y^2)", 150.0),
        ("@mlim((x,y),(0,0)) (x^2 y)/(x^4+y^2)", 150.0),
        ("@mlim((x,y),(0,0)) sin(x^2+y^2)/(x^2+y^2)", 150.0),
        ("@mlim((x,y),(1,2)) ((x-1)(y-2))/((x-1)^2+(y-2)^2)", 150.0),
        ("@mlim((x,y,z),(0,0,0)) (x y+y z+z x)/(x^2+y^2+z^2)", 300.0),
    ];
    for (src, limit) in cases {
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let m = run(src);
                assert!(!m.multi_limit().is_empty());
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        println!("{src}: {best:.1} ms");
        assert!(best <= limit, "{src}: {best:.1} ms（上限 {limit} ms）");
    }
}

// ---- 文書 2 の X1: 極座標の円の上の最大 M(r) と、山の頂上の追跡 ----

/// 円の上の最大の並び（`MultiReport::radial` の `Radial::flatten`）を読んだもの
struct Radial {
    /// 0 調べていない・1 縮む・2 縮まない・3 はっきりしない
    state: u8,
    limit: f64,
    /// M(r) ≈ C r^p の p・C（縮むと言えないときは NaN）
    p: f64,
    /// 追った経路の番号（無ければ −1）
    traced: i64,
    /// 使えた段の数（初めから続く段。丸めの雑音・精度の下限で切る）
    usable: usize,
    /// 段ごとの (r, M(r), 頂上の θ)
    levels: Vec<[f64; 3]>,
}

fn radial(m: &MeshResult) -> Radial {
    let f = m.multi_limit_radial();
    assert!(f.len() >= 8, "円の上の最大の結果が無い: {f:?}");
    let count = f[5] as usize;
    let levels = (0..count).map(|j| [f[8 + 3 * j], f[9 + 3 * j], f[10 + 3 * j]]).collect();
    Radial { state: f[0] as u8, limit: f[1], p: f[2], traced: f[4] as i64, usable: f[6] as usize, levels }
}

const SHRINKS: u8 = 1;
const STAYS: u8 = 2;

impl Radial {
    /// 使えた段の最後の M(r)
    fn last_sup(&self) -> f64 {
        self.levels[self.usable - 1][1]
    }
}

/// 追った経路の (形 [3, 軸, 符号, c, m, 0], 状態, 値, 式)
fn traced(r: &Read, rad: &Radial) -> ([f64; 6], u8, f64, String) {
    assert!(rad.traced >= 0, "追った経路が無い");
    let i = rad.traced as usize;
    (r.paths[i].0, r.paths[i].1, r.paths[i].2, r.texts[i].clone())
}

#[test]
fn ridge_along_a_cubic() {
    // x³y/(x⁶ + y²): y = x³ の上だけ 0.5（X0 のべき m = 3 の経路でも見つかる）。円の上の最大は 0.5 のまま縮まず、
    // 山の頂上を追うと y ≈ x³ に沿って 0.5
    let m = run("@mlim((x,y),(0,0)) (x^3 y)/(x^6+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, DIFFER);
    let rad = radial(&m);
    assert_eq!(rad.state, STAYS, "{:?}", rad.levels);
    assert_eq!(rad.limit, 0.0);
    assert!(rad.usable >= 30, "使えた段 {}", rad.usable);
    assert!((rad.last_sup() - 0.5).abs() < 0.01, "M(r) = {}", rad.last_sup());
    let (kind, state, value, text) = traced(&r, &rad);
    assert_eq!(kind[0], 3.0);
    assert_eq!(state, 1, "{text}");
    assert!((value - 0.5).abs() < 1e-3, "{text}: {value}");
    assert!((kind[4] - 3.0).abs() < 0.05, "{text}: m = {}", kind[4]);
    assert!((kind[3] - 1.0).abs() < 0.05, "{text}: c = {}", kind[3]);
    assert!(text.starts_with("y ≈ "), "{text}");
}

#[test]
fn ridge_narrower_than_any_path() {
    // x⁵y/(x¹⁰ + y²): X0 の経路（直線・m = 2, 3 のべき）ではすべて 0。山の幅は r⁴ で細くなるが、見失わずに追い、
    // y ≈ x⁵ に沿うと 0.5 なので「存在しない」
    let m = run("@mlim((x,y),(0,0)) (x^5 y)/(x^10+y^2)");
    let r = read(&m);
    let rad = radial(&m);
    assert!(r.paths[..72].iter().all(|p| p.1 == 1 && p.2.abs() < 1e-9), "X0 の経路はすべて 0");
    assert_eq!(rad.state, STAYS, "{:?}", rad.levels);
    assert!((rad.last_sup() - 0.5).abs() < 0.01, "M(r) = {}", rad.last_sup());
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(r.b, rad.traced, "根拠は追った経路");
    assert_eq!(r.paths[r.a as usize].2, 0.0);
    let (kind, state, value, text) = traced(&r, &rad);
    assert_eq!(state, 1, "{text}");
    assert!((value - 0.5).abs() < 1e-3, "{text}: {value}");
    assert!((kind[4] - 5.0).abs() < 0.1, "{text}: m = {}", kind[4]);
    assert!(!has_value(&m), "存在しない極限に値を出した");
    // 理由の文（式の中に組み込んだとき）にも、追った経路が出る
    assert!(run_with("z = @mlim((h,k),(0,0)) (h^5 k)/(h^10+k^2)", &[], false).is_err());
}

#[test]
fn circle_maximum_shrinks() {
    // 円の上の差の最大 M(r) ≈ C r^p の p（X1 の完了の条件）
    for (src, limit, p, tol) in [
        ("@mlim((x,y),(0,0)) (x^2 y^2)/(x^2+y^2)", 0.0, 2.0, 0.05),
        ("@mlim((x,y),(0,0)) (x y)/sqrt(x^2+y^2)", 0.0, 1.0, 0.05),
        ("@mlim((x,y),(0,0)) sin(x^2+y^2)/(x^2+y^2)", 1.0, 4.0, 0.1),
        // ゆっくり縮む（比 2^(−0.1) ≈ 0.93 が続くが、追った経路も 0 に近づく）
        ("@mlim((x,y),(0,0)) abs(x)^0.1 sign(y)", 0.0, 0.1, 0.01),
        // 半径の向きにだけ速く振動する（雑音と見誤らない）
        ("@mlim((x,y),(0,0)) (x^2+y^2) sin(1/(x^2+y^2))", 0.0, 2.0, 0.2),
    ] {
        let m = run(src);
        let r = read(&m);
        let rad = radial(&m);
        assert_eq!(r.verdict, LOOKS, "{src}");
        assert_eq!(rad.state, SHRINKS, "{src}: {:?}", rad.levels);
        assert!((rad.limit - limit).abs() < 1e-9, "{src}: L = {}", rad.limit);
        assert!((rad.p - p).abs() < tol, "{src}: p = {}", rad.p);
        assert!(rad.traced < 0, "{src}: 縮むなら追わない");
        assert!(has_value(&m), "{src}");
    }
}

#[test]
fn rounding_noise_is_not_a_ridge() {
    // 桁落ちのある式（(e^(x+y) − 1 − x − y)/√(x² + y²) → 0）: 点の近くでは丸めの雑音が 1/r で大きくなる。
    // 雑音の段は使わず、M(r) ≈ C r で縮んで見える（雑音を「縮まない」「山」と言わない）
    let m = run("@mlim((x,y),(0,0)) (e^(x+y)-1-x-y)/sqrt(x^2+y^2)");
    let r = read(&m);
    let rad = radial(&m);
    assert_eq!(r.verdict, LOOKS);
    assert_eq!(rad.state, SHRINKS, "{:?}", rad.levels);
    assert!((rad.p - 1.0).abs() < 0.05, "p = {}", rad.p);
    assert!(rad.usable < rad.levels.len(), "雑音の段を使っていない");
    // 全微分の定義の式（X0 の 3 つの点）も、円の上の最大で縮んで見える
    let (x, y) = (-0.7499996699999998, -2.99999922);
    let src = format!(
        "@mlim((h,k),(0,0)) ((sin({x:?}+h) cos({y:?}+k) - sin({x:?}) cos({y:?}) - h cos({x:?}) cos({y:?}) + k sin({x:?}) sin({y:?}))/sqrt(h^2+k^2))"
    );
    let m = run(&src);
    assert_eq!(read(&m).verdict, LOOKS);
    let rad = radial(&m);
    assert_eq!(rad.state, SHRINKS, "{:?}", rad.levels);
    assert!((rad.p - 1.0).abs() < 0.05, "p = {}", rad.p);
}

#[test]
fn radial_only_for_two_variables_with_a_finite_value() {
    // 3 変数・どの経路でも ∞ の極限は、円の上の最大を調べない
    let m = run("@mlim((x,y,z),(0,0,0)) sin(x^2+y^2+z^2)/(x^2+y^2+z^2)");
    assert_eq!(radial(&m).state, 0);
    let m = run("@mlim((x,y),(0,0)) 1/(x^2+y^2)");
    assert_eq!(radial(&m).state, 0);
    // 原点でない点: 丸めなしに表せる深さまでで調べる（x² + y² → 5 は縮む。(x − 1)³(y − 2)/((x − 1)⁶ + (y − 2)²) は縮まない）
    let m = run("@mlim((x,y),(1,2)) (x^2+y^2)");
    let rad = radial(&m);
    assert_eq!(read(&m).verdict, LOOKS);
    assert_eq!(rad.state, SHRINKS, "{:?}", rad.levels);
    assert!((rad.p - 1.0).abs() < 0.05, "p = {}", rad.p);
    let m = run("@mlim((x,y),(1,2)) ((x-1)^3 (y-2))/((x-1)^6+(y-2)^2)");
    let r = read(&m);
    let rad = radial(&m);
    assert_eq!(r.verdict, DIFFER);
    assert_eq!(rad.state, STAYS, "{:?}", rad.levels);
    let (kind, _, value, text) = traced(&r, &rad);
    assert!((value - 0.5).abs() < 1e-3, "{text}: {value}");
    assert!((kind[4] - 3.0).abs() < 0.05, "{text}");
    assert!(text.starts_with("y − 2 ≈ "), "{text}");
}

#[test]
fn radial_picture() {
    // 極座標の図の格子（段 × 720 の g − L）と、3D の追った経路の線
    let mut m = run("@mlim((x,y),(0,0)) (x^5 y)/(x^10+y^2)");
    let rad = radial(&m);
    let grid = m.take_multi_radial_grid();
    assert_eq!(grid.len(), rad.levels.len() * 720);
    // 頂上の θ は 0 に近づく（y ≈ x⁵ の山）
    let last = rad.levels[rad.usable - 1][2];
    assert!(last.abs() < 1e-6 || (last - 2.0 * std::f64::consts::PI).abs() < 1e-6, "{last}");
    let paths = m.take_multi_paths();
    let values = m.take_multi_path_values();
    assert_eq!(paths.len(), 3 * values.len());
    assert!(values.iter().any(|v| (v - 0.5).abs() < 1e-3), "追った経路の線（値 0.5）がある");
}

/// 時間: 2 変数で 400 ms 以内（X0 と合わせて。X1 の完了の条件。3 回の最短）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn radial_is_fast() {
    for src in [
        "@mlim((x,y),(0,0)) (x^3 y)/(x^6+y^2)",
        "@mlim((x,y),(0,0)) (x^5 y)/(x^10+y^2)",
        "@mlim((x,y),(0,0)) (x^2 y^2)/(x^2+y^2)",
        "@mlim((x,y),(0,0)) (x y)/sqrt(x^2+y^2)",
        "@mlim((x,y),(0,0)) sin(x^2+y^2)/(x^2+y^2)",
        "@mlim((x,y),(0,0)) (x y)/(x^2+y^2)",
    ] {
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let m = run(src);
                assert!(!m.multi_limit_radial().is_empty());
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        println!("{src}: {best:.1} ms");
        assert!(best <= 400.0, "{src}: {best:.1} ms（上限 400 ms）");
    }
}

// ---- 文書 2 の X4: 極限の中の積分・級数（中身を命令列にできず、標本ごとに積分・Σ を計算する）----

/// 結果の並びの最後の数（0 ふつう、1 標本ごとに計算した、2 標本ごとに計算して計算量の上限で打ち切った）
fn sampling(m: &MeshResult) -> u8 {
    let f = m.multi_limit();
    let n = f[0] as usize;
    let count = f[1 + n + 4] as usize;
    let end = 1 + n + 5 + 8 * count;
    assert_eq!(f.len(), end + 1, "最後に標本の数え方の数がある");
    f[end] as u8
}

#[test]
fn integral_inside_multivariable_limit() {
    // (1/(xy)) ∫₀^{xy} cos t dt = sin(xy)/(xy) → 1。中身は標本ごとに積分する。経路は直線 8 本・べき 4 本
    let m = run("@mlim((x,y),(0,0)) (1/(x y)) @int(t,0,x y) cos(t)");
    assert_eq!(m.kind(), "多変数の極限");
    let r = read(&m);
    assert_eq!(r.verdict, LOOKS, "{:?}", r.paths.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
    assert!((r.value - 1.0).abs() < 1e-8, "{}", r.value);
    assert!((shown_value(&m) - 1.0).abs() < 1e-8);
    assert_eq!(r.paths.len(), 12);
    assert_eq!(r.paths.iter().filter(|p| p.0[0] == 1.0).count(), 8, "直線 8 本");
    assert_eq!(r.paths.iter().filter(|p| p.0[0] == 2.0).count(), 4, "べき 4 本");
    assert_eq!(sampling(&m), 1);
    // 円の上の差の最大（X1 の 720 点 × 48 段）は重すぎるので、間引いて（48 点 × 48 段まで）調べる。M(r) ≈ r⁴/24 で縮み、
    // 精度の下限（10⁻¹³|L|）に届く 9 段で打ち切る（#321 の前は、速く縮むと 4 段でやめていた）
    let rad = radial(&m);
    assert_eq!(rad.state, SHRINKS);
    assert!((rad.p - 4.0).abs() < 0.05, "{}", rad.p);
    assert_eq!(m.multi_limit_radial()[7], 48.0, "格子の点の数");
    assert!(rad.levels.len() <= 12);

    // (∫₀^x e^{−t²} dt) y/(x² + y²) ≈ xy/(x² + y²): y = 0 に沿うと 0、y = x に沿うと 0.5（存在しない）
    let m = run("@mlim((x,y),(0,0)) ((@int(t,0,x) exp(-t^2)) y)/(x^2+y^2)");
    let r = read(&m);
    assert_eq!(r.verdict, DIFFER);
    let (a, b) = (r.a as usize, r.b as usize);
    assert_eq!((r.texts[a].as_str(), r.paths[a].2), ("y = 0（x > 0）", 0.0));
    assert_eq!(r.texts[b], "y = x（x > 0）");
    assert!((r.paths[b].2 - 0.5).abs() < 1e-8, "{}", r.paths[b].2);
    assert!(!has_value(&m), "存在しない極限に値を出した: {:?}", m.values());

    // 中身が組（ベクトルの極限 X6）の成分にあっても、成分ごとに標本で調べる
    let m = run("@mlim((x,y),(0,0)) ((1/(x y)) @int(t,0,x y) cos(t), x+y)");
    assert_eq!(m.kind(), "ベクトルの極限");
    let v = m.values();
    assert!(v.len() >= 9 && v[0] == 2.0, "値の欄の組: {v:?}");
    assert!((v[5] - 1.0).abs() < 1e-8 && v[7].abs() < 1e-12, "{v:?}");
}

#[test]
fn series_and_nested_limits_in_one_variable() {
    // (1/x) Σ_{k≥1} x^k/k = −ln(1 − x)/x → 1（1 変数。Σ は標本ごとに計算する）
    let m = run("@lim(x,0) (1/x) @sum(k,1,∞) x^k/k");
    assert!((shown_value(&m) - 1.0).abs() < 1e-8, "{:?}", m.values());
    assert!(!m.kind().contains("打ち切り"), "Σ を 400 項で打ち切った式にしない: {}", m.kind());
    // 入れ子の極限: 内側の極限が外側の変数を使い、中身に積分がある（今まで「計算量の上限」・点ごとの極限の誤り）
    let m = run("@lim(x,0) @lim(y,0) (1/(x y)) @int(t,0,x y) cos(t)");
    assert!((shown_value(&m) - 1.0).abs() < 1e-8, "{:?}", m.values());
}

#[test]
fn sampled_limits_stop_at_the_budget() {
    // 標本 1 つが内側の極限（標本ごとの積分）になる多変数の極限: 計算量の上限で打ち切り、「判定できません」と調べた経路だけの結果
    let m = run("@mlim((x,y),(0,0)) @lim(h,0) ((@int(t,0,x y+h) cos(t)) - (@int(t,0,x y) cos(t)))/h");
    assert_eq!(m.kind(), "多変数の極限");
    let r = read(&m);
    assert_eq!(sampling(&m), 2, "打ち切った");
    assert_eq!(r.verdict, UNKNOWN);
    assert!(!has_value(&m));
}

#[test]
fn sampled_ridge_along_a_cubic() {
    // 中身が積分の x³y/(x⁶ + y²) の形: 経路 12 本（直線 8 本・y = ±x² など）ではどれも 0 で、y = ±x³ の上だけ ±0.5。
    // 間引いた円の上の確かめ（2026-12-09）の前は「どの経路でも 0 に近づいて見えます」だった
    for src in [
        "@mlim((x,y),(0,0)) ((@int(t,0,x^3) exp(-t^2)) y)/(x^6+y^2)",
        "@mlim((x,y),(0,0)) (1/(x^6+y^2)) @int(t,0,x^3 y) cos(t)",
        "@mlim((x,y),(0,0)) (x^3 y/(x^6+y^2)) @sum(k,0,∞) (x y)^k",
    ] {
        // 並べて流す機械の混み具合で、最後の経路を追う前に時間の守りが働かないように、時計はテストのもの
        let m = graph_core::timing::with_test_clock(0.01, || run(src));
        let r = read(&m);
        assert_eq!(sampling(&m), 1, "{src}");
        assert_eq!(r.verdict, DIFFER, "{src}: {:?}", r.paths.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
        assert!(!has_value(&m), "{src}: 存在しない極限に値を出した: {:?}", m.values());
        // 経路 12 本はどれも 0。違う値は、円の上の山の頂上を追った経路だけ
        assert_eq!(r.paths.len(), 13, "{src}");
        assert!(r.paths[..12].iter().all(|p| p.1 == 1 && p.2.abs() < 1e-6), "{src}: {:?}", r.paths);
        let rad = radial(&m);
        assert_eq!(rad.state, STAYS, "{src}");
        assert_eq!(m.multi_limit_radial()[7], 48.0, "{src}: 格子の点の数");
        assert_eq!(rad.traced, 12, "{src}");
        assert_eq!(r.b, 12, "{src}");
        let (kind, state, value, text) = traced(&r, &rad);
        assert_eq!(state, 1, "{src}");
        assert!((value.abs() - 0.5).abs() < 1e-6, "{src}: {value}");
        assert!((kind[4] - 3.0).abs() < 0.05, "{src}: m = {}", kind[4]);
        assert!(text.contains("x^3.00（x > 0）"), "{src}: {text}");
        assert!((rad.last_sup() - 0.5).abs() < 0.01, "{src}: {}", rad.last_sup());
    }
    // 点が原点でなくても
    let m = run("@mlim((x,y),(1,2)) (1/((x-1)^6+(y-2)^2)) @int(t,0,(x-1)^3 (y-2)) cos(t)");
    let r = read(&m);
    assert_eq!(r.verdict, DIFFER);
    let (_, _, value, text) = traced(&r, &radial(&m));
    assert!((value.abs() - 0.5).abs() < 1e-6, "{value}");
    assert!(text.contains("^3.00"), "{text}");
    // 本当に近づく式は「近づいて見える」のまま（円の上の差の最大は p = 2・1 で縮む）
    for (src, p) in [("@mlim((x,y),(0,0)) (x^2+y^2) @int(t,0,1) cos(x t)", 2.0), ("@mlim((x,y),(0,0)) ((@int(t,0,x) exp(-t^2)) y^2)/(x^2+y^2)", 1.0)] {
        let m = run(src);
        let r = read(&m);
        assert_eq!((r.verdict, r.value), (LOOKS, 0.0), "{src}");
        let rad = radial(&m);
        assert_eq!(rad.state, SHRINKS, "{src}");
        assert!((rad.p - p).abs() < 0.05, "{src}: {}", rad.p);
    }
    // 経路で違う値が見つかった・打ち切った行は、円の上を調べない（計算を足さない）
    let m = run("@mlim((x,y),(0,0)) ((@int(t,0,x) exp(-t^2)) y)/(x^2+y^2)");
    assert_eq!(read(&m).verdict, DIFFER);
    assert_eq!(radial(&m).state, 0);
}

/// 時間（X4 の完了の条件。3 回の最短）: 多変数 2 秒、1 変数の Σ 1 秒、入れ子 2 秒
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn sampled_limits_are_fast() {
    for (src, limit) in [
        ("@mlim((x,y),(0,0)) (1/(x y)) @int(t,0,x y) cos(t)", 2000.0),
        ("@lim(x,0) (1/x) @sum(k,1,∞) x^k/k", 1000.0),
        ("@mlim((x,y),(0,0)) ((@int(t,0,x) exp(-t^2)) y)/(x^2+y^2)", 2000.0),
        ("@lim(x,0) @lim(y,0) (1/(x y)) @int(t,0,x y) cos(t)", 2000.0),
        ("@mlim((x,y),(0,0)) ((1/(x y)) @int(t,0,x y) cos(t), x+y)", 2000.0),
        ("@mlim((x,y),(0,0)) @lim(h,0) ((@int(t,0,x y+h) cos(t)) - (@int(t,0,x y) cos(t)))/h", 2500.0),
        // 間引いた円の上の確かめで、y = x³ の上の山を追う（2026-12-09）
        ("@mlim((x,y),(0,0)) ((@int(t,0,x^3) exp(-t^2)) y)/(x^6+y^2)", 2000.0),
        ("@mlim((x,y),(0,0)) (1/(x^6+y^2)) @int(t,0,x^3 y) cos(t)", 2000.0),
        ("@mlim((x,y),(0,0)) (x^3 y/(x^6+y^2)) @sum(k,0,∞) (x y)^k", 2000.0),
    ] {
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                run(src);
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        println!("{src}: {best:.1} ms");
        assert!(best <= limit, "{src}: {best:.1} ms（上限 {limit} ms）");
    }
}


#[test]
fn radial_shrinks_for_one_variable_body_off_origin() {
    // x² の (2, 1): 中身が y を使わず、点が原点でない。M(r) ≈ 4r で縮むはず（(2, 0) では縮むと言える）
    // x・y² の (2, 1)、x² の (0, 1) も同じ（LM3 の作業者が確かめた形）
    for src in ["@mlim((x,y),(2,0)) x^2", "@mlim((x,y),(2,1)) x^2", "@mlim((x,y),(2,1)) x", "@mlim((x,y),(2,1)) y^2", "@mlim((x,y),(0,1)) x^2"] {
        let m = run(src);
        let rad = radial(&m);
        assert_eq!(rad.state, SHRINKS, "{src}: {:?}", rad.levels);
    }
}

// ---- BF0 の不具合予想の確かめで再現したもの（GitHub の issue の番号つき。2026-12-16） ----

/// 3 変数では円の上の確かめが無いので、経路の値の差が `same` の幅（相対・絶対 10⁻⁶）の中だと、違う値を「同じ値」にまとめる。
/// y = x, z = 0 に沿うと 10⁶ + 1/2、x 軸に沿うと 10⁶（中身に ∫ を入れて、厳密値の道（LM3）に乗らないようにした。#317。
/// 経路の値を、それぞれの誤差の見積もりと比べる）
#[test]
fn three_variables_small_differences_are_not_merged() {
    for src in [
        "@mlim((x,y,z),(0,0,0)) (10^6 + x y/(x^2+y^2+z^2) @int(t,0,1) e^(x t^2))",
        "@mlim((x,y,z),(0,0,0)) 10^(-7) x y/(x^2+y^2+z^2) @int(t,0,1) e^(x t^2)",
        // 経路の値の s の項が大きいと（浅い所で止めた標本の離れ方が大きい）、差と誤差の見積もりの比が小さくなる
        "@mlim((x,y,z),(0,0,0)) (10^6 + x y/(x^2+y^2+z^2) @int(t,0,1) e^(1000 x t^2))",
    ] {
        let m = run(src);
        let r = read(&m);
        assert_ne!(r.verdict, LOOKS, "{src}: どの経路でも {} に近づいて見えると言った", r.value);
        assert!(!has_value(&m), "{src}: 存在しない極限に値を出した: {:?}", m.values());
    }
}

/// 半径 0.25 の標本で f64 があふれる発散（e^{1/(x²+y²)}）は、どの経路でも +∞（有限の標本が 6 個に足りず判定できないにしない。#319）
#[test]
fn overflowing_divergence_in_two_variables() {
    let r = read(&run("@mlim((x,y),(0,0)) e^(1/(x^2+y^2))"));
    assert_eq!((r.verdict, r.value), (INFINITE, f64::INFINITY));
}

/// ゆっくりしたべきの発散（(x² + y²)^{−1/6}）は、どの経路でも +∞（#320）
#[test]
fn slow_power_divergence_in_two_variables() {
    let r = read(&run("@mlim((x,y),(0,0)) (x^2+y^2)^(-1/6)"));
    assert_eq!((r.verdict, r.value), (INFINITE, f64::INFINITY));
}

/// 標本ごとに計算する道（中身に ∫）でも、細い山（y = x⁴ に沿うと 10⁻³ sin(1/2)）を、なめらかな 10(x² + y²) の縮みで見落とさない
/// （同じ式で ∫ が無ければ、命令列の道が「存在しません」と言える。#321: 間引いた円の上の確かめが 4 段で早止めしていた）
#[test]
fn sampled_narrow_ridge_under_a_smooth_bowl() {
    let src = "@mlim((x,y),(0,0)) @int(t,0,1) (10(x^2+y^2) + 10^(-3) sin(x^4 y/(x^8+y^2)))";
    let m = run(src);
    let r = read(&m);
    assert_ne!(r.verdict, LOOKS, "どの経路でも {} に近づいて見えると言った", r.value);
    assert!(!has_value(&m), "存在しない極限に値を出した: {:?}", m.values());
}

/// 経路の値を誤差の見積もりと比べても（#317）、丸めの揺れだけで少し違う経路の値は今までどおり同じとみなし「近づいて見えます」。
/// 3 変数は、同じとみなした値どうしの差が見積もりの和の 4 倍を超えると「判定できません」に落とすので、その幅に入ること
#[test]
fn rounding_differences_still_look_like_values() {
    for (src, want) in [
        ("@mlim((x,y),(2,1)) x^2", 4.0),
        ("@mlim((x,y),(0,0)) x^2 y/(x^2+y^2)", 0.0),
        ("@mlim((x,y),(0,0)) (e^(x+y)-1-x-y)/sqrt(x^2+y^2)", 0.0),
        ("@mlim((x,y),(1,2)) e^(x y)", 2.0_f64.exp()),
        ("@mlim((x,y,z),(0,0,0)) sin(x^2+y^2+z^2)/(x^2+y^2+z^2)", 1.0),
        ("@mlim((x,y,z),(0,0,0)) (e^(x+y+z)-1-x-y-z)/sqrt(x^2+y^2+z^2)", 0.0),
        ("@mlim((x,y,z),(1,2,3)) sin(x y z)/(x y z)", 6.0_f64.sin() / 6.0),
        ("@mlim((x,y,z),(0.5,0.5,0.5)) (e^(x+y+z)-e^(1.5))/(x+y+z-1.5)", 1.5_f64.exp()),
        ("@mlim((x,y,z),(0,0,0)) (1/(x y z)) @int(t,0,x y z) cos(t)", 1.0),
        ("@mlim((x,y,z),(1,2,3)) (x y z) @int(t,0,1) cos(x t)", 6.0 * 1.0_f64.sin()),
    ] {
        let r = read(&run(src));
        assert_eq!(r.verdict, LOOKS, "{src}: {:?}", r.paths.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
        assert!((r.value - want).abs() <= 1e-8 * want.abs().max(1.0), "{src}: {} ≠ {want}", r.value);
    }
}
