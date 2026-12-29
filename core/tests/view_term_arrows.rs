//! 多項式の項の矢印（core/src/views/term_arrows.rs・amoebas.rs の chain）と、最大の項の線。
//! 答えは手計算（項の値・大きさ・ルーシェの定理の根の数・三角形の条件）。同じ図を、ボタン・短い命令・足し算のままの式の 3 通りで比べる

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene, Write};
use view::Sheet;

fn arrows(s: &Scene) -> Vec<[f64; 4]> {
    s.arrows.iter().filter(|a| a.role == Role::Main).map(|a| [a.from[0], a.from[1], a.to[0], a.to[1]]).collect()
}

fn near(a: &[[f64; 4]], b: &[[f64; 4]]) -> bool {
    a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-9)
}

fn last(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

/// ボタンを入れた行 f(z)=…（点 x+iy）
fn pressed(row: &str, x: f64, y: f64) -> Scene {
    match Sheet::new(&[row]).set("terms", true).set("termx", x).set("termy", y).read(0).expect("行").plot {
        graph_core::equation::Plot::Scene(s) => *s,
        _ => refused(row),
    }
}

/// 描けなかった行に重ねた文
fn refused(row: &str) -> Scene {
    Sheet::new(&[row]).set("terms", true).over(0)
}

#[track_caller]
fn has(s: &Scene, words: &[&str]) {
    let all = s.notes.join(" / ");
    for w in words {
        assert!(all.contains(w), "「{w}」が無い: {all}");
    }
}

#[track_caller]
fn lacks(s: &Scene, words: &[&str]) {
    let all = s.notes.join(" / ");
    for w in words {
        assert!(!all.contains(w), "「{w}」がある: {all}");
    }
}

/// 3 通り: ボタン・命令・足し算のまま（Σ も）が同じ矢印。名前と次数を変えた例も
#[test]
fn three_ways_give_the_same_arrows() {
    // z = 1+i: 2, −2z = −2−2i, z³ = −2+2i
    let want = [[0.0, 0.0, 2.0, 0.0], [2.0, 0.0, 0.0, -2.0], [0.0, -2.0, -2.0, 0.0]];
    for s in [
        pressed("f(z)=z^3-2z+2", 1.0, 1.0),
        last(&["{termpolygon}(z^3-2z+2,1+i)"]),
        last(&["f(z)=z^3-2z+2", "{termpolygon}(f,1+i)"]),
        last(&["f(z)=z^3-2z+2", "{termpolygon}(f(1+i))"]),
        last(&["{termpolygon}(2-2(1+i)+(1+i)^3)"]),
        last(&["g(w)=2-2w+w^3", "{termpolygon}(g,1+i)"]),
        last(&["g(w)=2-2w+w^3", "p=1+i", "{termpolygon}(g,p)"]),
    ] {
        assert!(near(&arrows(&s), &want), "{:?} {}", arrows(&s), s.kind);
        has(&s, &["和 −2"]);
    }
    // 複素関数の色の図の行（画面は z=f(x+iy) で渡す）にも重なる
    let s = Sheet::new(&["z=f(x+iy)", "f(z)=z^3-2z+2"]).set("terms", true).over(0);
    assert!(near(&arrows(&s), &want), "{:?}", s.notes);
    assert!(near(&arrows(&last(&["{termpolygon}(@sum(k,0,2) z^k,1+i)"])), &arrows(&last(&["{termpolygon}(1+z+z^2,1+i)"]))));
    // Σ のままの足し算
    let s = last(&["{termpolygon}(@sum(k,0,4) i^k)"]);
    assert_eq!(arrows(&s).len(), 5);
    assert!(near(&arrows(&s), &arrows(&last(&["f(z)=@sum(k,0,4) z^k", "{termpolygon}(f,i)"]))));
    // Σ で書いた幾何級数と、書き並べた式
    let a = pressed("f(z)=1+z+z^2+z^3+z^4", 0.5, 0.5);
    for row in ["f(z)=@sum(k,0,4) z^k", "p(z)=z^4+z^3+z^2+z+1", "f(z)=@sum(n,0,2) (z^(2n)+z^(2n+1))-z^5"] {
        assert!(near(&arrows(&pressed(row, 0.5, 0.5)), &arrows(&a)), "{row}");
    }
    assert_eq!(arrows(&a).len(), 5);
    // 係数を変えれば違う矢印
    assert!(!near(&arrows(&pressed("f(z)=z^3-2z+3", 1.0, 1.0)), &want));
}

/// 根では閉じ、根でない点では閉じない
#[test]
fn closed_exactly_at_the_roots() {
    let closed = |s: &Scene| s.notes.iter().any(|n| n.contains("多角形が閉じました"));
    // 1 + z + … + z⁴ は 1 の 5 乗根（1 のほか）で閉じる。z⁵ − 1 は 1 でも
    for (k, geometric, power) in [(0, false, true), (1, true, true), (2, true, true), (4, true, true)] {
        let t = 2.0 * std::f64::consts::PI * k as f64 / 5.0;
        assert_eq!(closed(&pressed("f(z)=1+z+z^2+z^3+z^4", t.cos(), t.sin())), geometric, "{k}");
        assert_eq!(closed(&pressed("f(z)=z^5-1", t.cos(), t.sin())), power, "{k}");
    }
    assert!(closed(&last(&["f(z)=z^2+1", "{termpolygon}(f,i)"])));
    assert!(!closed(&last(&["f(z)=z^2+1", "{termpolygon}(f,1)"])));
    assert!(closed(&last(&["f(z)=z^2+z-6", "{termpolygon}(f,2)"])));
    assert!(!closed(&last(&["f(z)=z^2+z-6", "{termpolygon}(f,3)"])));
}

/// 矢印ごとの大きさと偏角
#[test]
fn sizes_and_angles() {
    let s = pressed("f(z)=z^3-2z+2", 1.0, 1.0);
    has(&s, &["2: 大きさ 2, 偏角 0°", "−2z: 大きさ 2.828, 偏角 −135°", "z³: 大きさ 2.828, 偏角 135°"]);
    let s = pressed("f(z)=2iz^2-3", 0.0, 1.0);
    // 2i·i² = −2i
    has(&s, &["−3: 大きさ 3, 偏角 180°", "2iz²: 大きさ 2, 偏角 −90°"]);
}

/// 2 項の z⁵ − 32 は、|z| = 2 で長さがそろい、解がある。|z| = 1 では無い
#[test]
fn two_terms_of_equal_size() {
    has(&pressed("f(z)=z^5-32", 0.0, 2.0), &["2 本の長さが同じ 32", "|z| = 2 になる解があります"]);
    has(&pressed("f(z)=z^5-32", 0.0, 1.0), &["円の中の根は 0 個"]);
}

/// 絶対値が最大の項が残りの合計より大きければ、円の上に根は無く、中の根の数が決まる
#[test]
fn the_largest_term_counts_the_roots_inside() {
    // z³ − 2z + 2: |z| = 3 で 27 > 8 → 3 個。|z| = 1/2 で 2 > 1.125 → 0 個
    has(&pressed("f(z)=z^3-2z+2", 3.0, 0.0), &["円の中の根は 3 個"]);
    has(&pressed("f(z)=z^3-2z+2", 0.0, 0.5), &["円の中の根は 0 個"]);
    // z³ − 9z + 1: |z| = 1 で 9 > 2 → 1 個。|z| = 1/20 で 1 > 0.45 → 0 個
    has(&pressed("f(z)=z^3-9z+1", 0.6, 0.8), &["円の中の根は 1 個"]);
    // 決まらない大きさでは言わない: |z| = 1 で 2 と 3
    let s = pressed("f(z)=z^3-2z+2", 0.6, 0.8);
    lacks(&s, &["円の中の根は"]);
    has(&s, &["大きさだけからは"]);
}

/// 2 変数の 1 + z + w: 三角形になる条件は、対数の像に入る条件と同じ
#[test]
fn triangles_and_the_log_image() {
    let at = |z: &str, w: &str| last(&["f(z,w)=1+z+w", &format!("{{termpolygon}}(f,({z},{w}))")]);
    has(&at("1", "i"), &["三角形の 3 辺になる", "になる解があります"]);
    has(&at("3", "1"), &["閉じません", "この大きさの解は無い"]);
    has(&at("0.5i", "0.5"), &["退化した三角形"]);
    // 対数の像の側の答えと比べる
    for (r, s) in [(1.0f64, 1.0f64), (3.0, 1.0), (0.4, 0.3), (0.7, 0.6), (2.0, 3.5), (2.0, 2.5)] {
        let inside = at(&r.to_string(), &format!("{s}i")).notes.iter().any(|n| n.contains("になる解があります"));
        let k = Sheet::new(&["f(z,w)=1+z+w", "A={amoeba} (f)", &format!("({},{})∈A", r.ln(), s.ln())]).kind(2);
        assert_eq!(inside, k.starts_with("成り立つ（真）"), "{r} {s}: {k}");
        assert_eq!(inside, (r - s).abs() < 1.0 && r + s > 1.0);
    }
    // 指数が 1 直線に並ぶ 3 項 1 + zw + z²w² は、偏角を自由に選べない（三角形とは言わない）
    lacks(&last(&["f(z,w)=1+zw+z^2w^2", "{termpolygon}(f,(1,1))"]), &["三角形"]);
    // 4 項でも、三角形の条件とは言わない
    lacks(&last(&["f(z,w)=1+z+w+zw", "{termpolygon}(f,(1,1))"]), &["3 辺"]);
}

/// つかめる点: ボタンの行は ⚙ に、s+iq はスライダーに書き込む
#[test]
fn the_point_can_be_held() {
    let s = pressed("f(z)=z^5-1", 0.5, 0.25);
    assert_eq!(s.handles[0].write[..2], [Write::Setting("termx".into()), Write::Setting("termy".into())]);
    assert_eq!(s.handles[0].at[..2], [0.5, 0.25]);
    let rows = ["f(z)=z^5-1", "{termpolygon}(f,s+iq)"];
    let s = Sheet::new(&rows).param("s", 0.5).param("q", -1.0).scene(1);
    assert_eq!(s.handles[0].write[..2], [Write::Param("s".into()), Write::Param("q".into())]);
    let s = Sheet::new(&["f(z)=z^5-1", "{termpolygon}(f,2s+iq)"]).param("s", 0.5).param("q", -1.0).scene(1);
    assert!(s.handles.is_empty(), "2s は、点の座標そのものでない");
}

/// 多項式でない式は、理由を書いて断る。文の数は、点を動かしても同じ
#[test]
fn refusals_and_steady_notes() {
    for row in ["f(z)=e^z+1", "f(z)=1/(z-1)+z"] {
        let s = pressed(row, 1.0, 1.0);
        assert!(s.arrows.is_empty() && s.notes[0].starts_with("項の矢印を描けません"), "{row}: {:?}", s.notes);
    }
    let count = |x: f64, y: f64| pressed("f(z)=z^3-2z+2", x, y).notes.len();
    for (x, y) in [(0.0, 0.0), (0.5, 0.0), (3.0, 1.0), (-1.7692923542386314, 0.0)] {
        assert_eq!(count(x, y), count(1.0, 1.0), "{x} {y}");
    }
}

/// 1 変数の最大の項: z³ − 9z + 1 は、|z| = 1/9 と 3 でつり合う（根は ≈ 0.111, 2.94, −3.05）
#[test]
fn balances_of_one_variable() {
    let s = last(&["f(z)=z^3-9z+1", "{dominant}(f)"]);
    has(&s, &["|z| ≈ 0.1111 に 1 個、|z| ≈ 3 に 2 個", "近似"]);
    // 真ん中の項が一度も最大にならない z² + z + 4 は、|z| = 2 に 2 個
    has(&last(&["f(z)=z^2+z+4", "{dominant}(f)"]), &["|z| ≈ 2 に 2 個"]);
    lacks(&last(&["f(z)=z^2+z+4", "{dominant}(f)"]), &["に 1 個"]);
}

/// 対数の像に重ねる折れ線: 命令 dominant の折れ線と同じ場所。押さなければ、今までの図のまま
#[test]
fn bones_over_the_log_image() {
    let rows = ["f(z,w)=1+2z+w", "{amoeba} (f)", "{dominant}(f)"];
    let view = |mut s: Sheet| {
        s.view = [-4.0, 4.0, -4.0, 4.0, -4.0, 4.0];
        s
    };
    let plain = view(Sheet::new(&rows)).scene(1);
    let with = view(Sheet::new(&rows).set("amptrop", true)).scene(1);
    assert_eq!(plain.fills[0].points, with.fills[0].points);
    assert_eq!(plain.lines.len() + 1, with.lines.len());
    // 折れ線の点では、大きい 2 つの項が並ぶ: 0, ln 2 + x, y
    let check = |s: &Scene| {
        let bones = s.lines.iter().find(|l| l.role == Role::Result).or(s.lines.last()).expect("折れ線");
        for p in bones.points.chunks_exact(3).filter(|p| p[0].is_finite()) {
            let mut v = [0.0, 2f64.ln() + p[0], p[1]];
            v.sort_by(f64::total_cmp);
            assert!((v[2] - v[1]).abs() < 1e-9, "{p:?}");
        }
    };
    check(&with);
    check(&view(Sheet::new(&rows).set("ampfill", false)).scene(2));
    has(&with, &["像を近似する折れ線", "そのものではありません", "2 倍以下"]);
    // 目盛りを log_t にすると、係数 t の線は、t に依らない場所
    for t in [3.0, 50.0] {
        let s = view(Sheet::new(&["(z,w)∈ℂ^(2)", "1+tz+w=0", "( ln abs(z)/ ln t, ln abs(w)/ ln t)"]).param("t", t).set("amptrop", true)).scene(2);
        let bones = s.lines.iter().find(|l| l.role == Role::Result).expect("折れ線");
        for p in bones.points.chunks_exact(3).filter(|p| p[0].is_finite()) {
            let mut v = [0.0, 1.0 + p[0], p[1]];
            v.sort_by(f64::total_cmp);
            assert!((v[2] - v[1]).abs() < 1e-9, "{t}: {p:?}");
        }
    }
}
