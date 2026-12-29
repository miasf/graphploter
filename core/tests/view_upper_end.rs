//! 上端を動かす積分の図（`core/src/views/upper_end.rs`）。式は計算エンジンの文、答えは手計算

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Scene, Write};
use view::{points, Sheet};

fn on(rows: &[&str], x: f64) -> Sheet {
    Sheet::new(rows).set("upto", true).set("upx", x)
}

fn drawn(rows: &[&str], x: f64) -> Scene {
    on(rows, x).over(rows.len() - 1)
}

fn layer<'a>(s: &'a Scene, name: &str) -> Option<&'a Layer> {
    s.fills.iter().chain(&s.lines).chain(&s.points).find(|l| l.name.starts_with(name))
}

/// 塗った三角形の面積の合計（足す所・引く所）
fn areas(s: &Scene) -> [f64; 2] {
    ["足す面積", "引く面積"].map(|n| {
        layer(s, n).map_or(0.0, |l| points(l).chunks_exact(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum())
    })
}

/// 接線の傾き
fn slope(s: &Scene) -> Option<f64> {
    let p = points(layer(s, "接線")?);
    Some((p[1][1] - p[0][1]) / (p[1][0] - p[0][0]))
}

/// 値の点の高さ
fn value(s: &Scene) -> Option<f64> {
    s.points.iter().find(|l| l.name.ends_with("の点")).map(|l| points(l)[0][1])
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3 * (1.0 + b.abs())
}

/// 行・x・値・傾き・足す面積・引く面積
#[test]
fn values_slopes_and_areas() {
    let (c2, s2) = (2f64.cos(), 2f64.sin());
    for (rows, x, v, k, plus, minus) in [
        (vec!["y=@int(t,0,x)(sin t)"], 2.0, 1.0 - c2, s2, 1.0 - c2, 0.0),
        // x < 0: 右から左へ。軸の下の面積を足す
        (vec!["y=@int(t,0,x)(sin t)"], -2.0, 1.0 - c2, -s2, 1.0 - c2, 0.0),
        // 5: sin は 0〜π で正（面積 2）、π〜5 で負（1 + cos 5）
        (vec!["y=@int(t,0,x)(sin t)"], 5.0, 1.0 - 5f64.cos(), 5f64.sin(), 2.0, 1.0 + 5f64.cos()),
        // 定義の行・別の名前と文字
        (vec!["G(s)=@int(u,0,s)(u-1)"], 3.0, 1.5, 2.0, 2.0, 0.5),
        // 積分する文字と上端の文字が同じ書き方
        (vec!["y=@int(x,0,x)(x)"], 2.0, 2.0, 2.0, 2.0, 0.0),
        // 下端が動く
        (vec!["y=@int(t,x,1)(t)"], 3.0, -4.0, -3.0, 0.0, 4.0),
        // 積分の外の式（値は 3 − 2∫、面積は積分の分だけ）
        (vec!["y=3-2@int(t,0,x)(t)"], 2.0, -1.0, -4.0, 2.0, 0.0),
        // 中身にも x: ∫₀ˣ t(x − t) dt = x³/6
        (vec!["y=@int(t,0,x)(t*(x-t))"], 2.0, 4.0 / 3.0, 2.0, 4.0 / 3.0, 0.0),
        // 上端 x²: 傾きは 2x·f(x²)
        (vec!["y=@int(t,0,x^(2))(1/(1+t))"], 2.0, 5f64.ln(), 0.8, 5f64.ln(), 0.0),
        // 両端: ∫_x^{2x} t dt = 3x²/2
        (vec!["y=@int(t,x,2x)(t)"], 2.0, 6.0, 6.0, 6.0, 0.0),
        // ほかの行の関数で
        (vec!["F(x)=@int(t,0,x)(t^(2))", "y=F(x)"], 1.5, 1.125, 2.25, 1.125, 0.0),
    ] {
        let s = drawn(&rows, x);
        let got = (value(&s).expect("値の点"), slope(&s).expect("接線"), areas(&s));
        assert!(near(got.0, v) && near(got.1, k), "{rows:?}: {got:?} {:?}", s.notes);
        assert!((got.2[0] - plus).abs() < 0.01 && (got.2[1] - minus).abs() < 0.01, "{rows:?}: {got:?}");
        assert_eq!(s.notes.len(), 3, "{rows:?}: {:?}", s.notes);
    }
}

/// 値の無い所・傾きの無い所では、点・接線を出さず、わけを書く。文の数は変えない
#[test]
fn places_without_values() {
    let pole = "y=@int(t,0,x)(1/(t-1))";
    let s = drawn(&[pole], 0.5);
    assert!(near(value(&s).unwrap(), -(2f64.ln())) && near(slope(&s).unwrap(), -2.0));
    for x in [1.0, 2.0, 3.5] {
        let s = drawn(&[pole], x);
        assert!(value(&s).is_none() && slope(&s).is_none() && areas(&s) == [0.0; 2], "{x}: {:?}", s.notes);
        assert!(s.notes[0].contains("値なし") && s.notes.len() == 3, "{:?}", s.notes);
    }
    // 発散しない特異点は、越えて値がある: ∫₀ˣ |t − 1|^(−1/2) dt = 2 + 2√(x − 1)
    let s = drawn(&["y=@int(t,0,x)(1/sqrt(abs(t-1)))"], 2.0);
    assert!(near(value(&s).unwrap(), 4.0) && near(slope(&s).unwrap(), 1.0), "{:?}", s.notes);
    // 跳ぶ所では、値はあるが傾きは無い（|x − 1| の角）
    let s = drawn(&["y=@int(t,1,x)(sign(t-1))"], 1.0);
    assert!(near(value(&s).unwrap(), 0.0) && slope(&s).is_none() && s.notes[2].contains("ありません"), "{:?}", s.notes);
    let s = drawn(&["y=@int(t,1,x)(sign(t-1))"], 1.5);
    assert!(near(slope(&s).unwrap(), 1.0), "{:?}", s.notes);
}

/// 向きの文は、上端と下端の並びで変わる。同じ端なら 0
#[test]
fn the_direction_is_told() {
    let row = "y=@int(t,1,x)(t^(2))";
    for (x, word) in [(2.0, "左から右へ"), (0.0, "右から左へ"), (1.0, "積分は 0")] {
        let s = drawn(&[row], x);
        assert!(s.notes[1].contains(word), "{x}: {:?}", s.notes);
    }
    // 軸の上の矢印も、下端から上端へ
    let a = drawn(&[row], 0.0).arrows[0].clone();
    assert!(a.from[0] == 1.0 && a.to[0] == 0.0);
}

/// 端がスライダーの行: スライダーの値を使い、つかんだ点もスライダーに書き戻す。値のグラフも描く
#[test]
fn a_slider_moves_the_end() {
    for (b, v, k) in [(2.0, 1.0 - 2f64.cos(), 2f64.sin()), (-1.0, 1.0 - 1f64.cos(), -(1f64.sin()))] {
        let s = Sheet::new(&["@int(t,0,b)(sin t)"]).param("b", b).set("upto", true).over(0);
        assert!(near(value(&s).unwrap(), v) && near(slope(&s).unwrap(), k), "{:?}", s.notes);
        assert!(matches!(&s.handles[0].write[0], Write::Param(n) if n == "b"));
        assert!(layer(&s, "b を動かしたときの値").is_some());
    }
    // x の行では、⚙ の値に書き戻す。下端のスライダー a は、動かす文字ではない
    let s = Sheet::new(&["y=@int(t,a,x)(t)"]).param("a", 1.0).set("upto", true).set("upx", 3.0).over(0);
    assert!(near(value(&s).unwrap(), 4.0));
    assert!(matches!(&s.handles[0].write[0], Write::Setting(n) if n == "upx"));
}

/// 初めて入れたときの位置は、行に覚えさせる。使えない行には、わけを書く
#[test]
fn defaults_and_refusals() {
    let s = Sheet::new(&["y=@int(t,0,x)(sin t)"]).set("upto", true).over(0);
    assert!(s.keep.iter().any(|(k, v)| k == "upx" && v.parse::<f64>().is_ok_and(|v| v > 0.0 && v < 10.0)), "{:?}", s.keep);
    for row in ["y=x^2", "y=@int(t,0,1)(t)", "y=@int(t,-∞,x)(e^(-t^(2)))", "y=@int(t,0,x)(t)+@int(t,1,x)(t^(2))"] {
        let s = drawn(&[row], 1.0);
        assert!(s.notes.len() == 1 && s.notes[0].contains("描けません") && s.lines.is_empty(), "{row}: {:?}", s.notes);
    }
}

/// 入れても、行の図と種類の文は変わらない
#[test]
fn the_row_itself_stays() {
    for rows in [vec!["y=@int(t,0,x)(sin t)"], vec!["F(x)=@int(t,0,x)(cos t)"]] {
        let plain = Sheet::new(&rows);
        assert_eq!(plain.kind(0), on(&rows, 1.0).kind(0));
    }
}
