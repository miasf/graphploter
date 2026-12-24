//! 測度・劣微分・極限と積分・時間尺度の図（文書 41 の CG7）のテスト。
//!
//! 図の数（面積・柱の高さ・コマごとの合計）は、手計算の値と比べる。真の例（つかめる・支える）と同じ数だけ、偽の例を置く
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Part, Scene, Target, Write};
use view::{points, Sheet};

/// 1 行だけの図（前に置く行は `;;` で区切り、`$T=2` はスライダー）
fn sheet(text: &str) -> (Sheet, usize) {
    let rows: Vec<&str> = text.split(";;").map(str::trim).collect();
    let plain: Vec<&str> = rows.iter().copied().filter(|r| !r.starts_with('$')).collect();
    let mut s = rows.iter().filter_map(|r| r.strip_prefix('$')?.split_once('=')).fold(Sheet::new(&plain), |s, (n, v)| s.param(n, v.parse().unwrap()));
    s.view = [-1.0, 5.0, -2.0, 10.0, -2.0, 10.0];
    (s, plain.len() - 1)
}

fn over(text: &str, settings: &[(&str, &str)]) -> Scene {
    let (s, k) = sheet(text);
    settings.iter().fold(s, |s, (a, b)| s.set(a, b)).over(k)
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-4 * (1.0 + b.abs()), "{what}: {a} と {b}");
}

fn named<'a>(list: &'a [Layer], name: &str) -> Option<&'a Layer> {
    list.iter().find(|l| l.name.contains(name))
}

/// 三角形の、符号つきの面積の合計（正の塗り − 負の塗りにするのは呼ぶ側）
fn area(l: &Layer) -> f64 {
    points(l).chunks_exact(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum()
}

/// 柱の、場所と符号つきの高さ
fn columns(s: &Scene) -> Vec<(f64, f64)> {
    named(&s.fills, "柱").map_or(Vec::new(), |l| points(l).chunks_exact(6).map(|q| (0.5 * (q[0][0] + q[1][0]), q[2][1])).collect())
}

/// 調べるための一覧: `CP_PROBE=文のファイル`（1 行に 1 つ。`;;`・`$a=1` は上と同じ。`#key=value` は ⚙）
#[test]
#[ignore = "調べるための一覧"]
fn probe() {
    let Ok(path) = std::env::var("CP_PROBE") else { return };
    for line in std::fs::read_to_string(path).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let (rows, settings): (Vec<&str>, Vec<&str>) = line.split(";;").map(str::trim).partition(|r| !r.starts_with('#'));
        let (mut s, k) = sheet(&rows.join(";;"));
        for t in settings {
            let (a, b) = t[1..].split_once('=').unwrap();
            s = s.set(a, b);
        }
        let start = std::time::Instant::now();
        let r = s.read(k);
        println!("■ {line}  [{} ms]", start.elapsed().as_millis());
        match r {
            Err(e) => println!("  誤り: {e}"),
            Ok(l) => {
                println!("  {}", l.kind);
                let scene = match (&l.plot, l.over) {
                    (_, Some(o)) => Some(o),
                    (graph_core::equation::Plot::Scene(s), None) => Some((**s).clone()),
                    _ => None,
                };
                let Some(o) = scene else { continue };
                println!("  絵 {}: 線 {:?} 点 {} 塗り {:?} 札 {:?}", o.feature, o.lines.iter().map(|l| (&l.name, l.len())).collect::<Vec<_>>(), o.points.len(), o.fills.iter().map(|l| (&l.name, l.len())).collect::<Vec<_>>(), o.labels.iter().map(|l| (&l.text, l.at)).collect::<Vec<_>>());
                println!("  注 {:?}\n  つかむ {:?}\n  ボタン {:?}", o.notes, o.handles.iter().map(|h| (h.at, &h.write)).collect::<Vec<_>>(), o.actions.iter().map(|a| &a.label).collect::<Vec<_>>());
                if let Some(f) = o.frames {
                    println!("  コマ {} 個: {:?} … {:?}", f.times.len(), f.texts.first(), f.texts.last());
                }
            }
        }
    }
}

/// 面積と柱の高さの合計が、手計算の値になる
#[test]
fn areas_and_columns_add_up_to_the_integral() {
    let column = [("bars", "column")];
    // (行, 塗りの正の面積, 負の面積, 柱の (場所, 高さ))
    let cases: Vec<(&str, f64, f64, Vec<(f64, f64)>)> = vec![
        ("{mu}={lambda}+2{delta}_1;;@lebint([0,2];{mu};x)(x^(2))", 8.0 / 3.0, 0.0, vec![(1.0, 2.0)]),
        // 名前・重みの符号・点の場所を変える
        ("nu={lambda}-3{delta}_2;;@lebint([0,2];nu;x)(x)", 2.0, 0.0, vec![(2.0, -6.0)]),
        // 端を含まなければ、その点の柱は無い
        ("nu={lambda}-3{delta}_2;;@lebint([0,2);nu;x)(x)", 2.0, 0.0, vec![]),
        // 正と負の面積を分ける
        ("{mu}={lambda}+{delta}_3;;@lebint([0,4];{mu};x)(x-1)", 4.5, 0.5, vec![(3.0, 2.0)]),
        // 点だけの測度
        ("{mu}=2{delta}_1+5{delta}_3;;@lebint([0,4];{mu};x)(x)", 0.0, 0.0, vec![(1.0, 2.0), (3.0, 15.0)]),
        // 同じ点の重みは 1 本に足す
        ("{mu}=2{delta}_1+5{delta}_1;;@lebint([0,4];{mu};x)(x)", 0.0, 0.0, vec![(1.0, 7.0)]),
        // 増分で測る
        ("F(x)=x+floor(x);;@lebint([0,3];{dx};F)(x)", 4.5, 0.0, vec![(1.0, 1.0), (2.0, 2.0), (3.0, 3.0)]),
    ];
    for (text, plus, minus, want) in cases {
        let s = over(text, &column);
        let got = columns(&s);
        // 高さ 0 の柱（x = 0 の跳び × f(0) = 0）は数えない
        let got: Vec<_> = got.into_iter().filter(|c| c.1 != 0.0).collect();
        assert_eq!(got.len(), want.len(), "{text}: {got:?}");
        for (g, w) in got.iter().zip(&want) {
            close(g.0, w.0, text);
            close(g.1, w.1, text);
        }
        close(named(&s.fills, "面積を足す").map_or(0.0, area), plus, text);
        close(named(&s.fills, "面積を引く").map_or(0.0, area), minus, text);
    }
}

/// スティルチェス積分も、同じ図になる
#[test]
fn stieltjes_columns() {
    let column = [("plane", "column")];
    let total = |s: &Scene| named(&s.fills, "面積を足す").map_or(0.0, area) - named(&s.fills, "面積を引く").map_or(0.0, area) + columns(s).iter().map(|c| c.1).sum::<f64>();
    for (text, want) in [
        // ∫₀³ x d(x + ⌊x⌋) = 9/2 + 1 + 2 + 3
        ("F(x)=x+floor(x);;@int(F,0,3)(x)", 10.5),
        ("F(x)=x-floor(x);;@int(F,0,3)(x)", -1.5),
        // 向きを逆にすると符号が逆
        ("F(x)=x+floor(x);;@int(F,3,0)(x)", -10.5),
        ("G(x)=x^(2)+2floor(x);;@int(G,0,2)(x)", 16.0 / 3.0 + 6.0),
    ] {
        close(total(&over(text, &column)), want, text);
    }
}

/// コマは左から足していき、最後のコマで全部になる。文と絵の数が合う
#[test]
fn frames_add_from_the_left() {
    let s = over("F(x)=x+floor(x);;@int(F,0,3)(x)", &[("plane", "column")]);
    let f = s.frames.as_ref().expect("コマが無い");
    assert_eq!(f.at, f.times.len() - 1);
    assert_eq!(f.texts.len(), f.times.len());
    let ys = &s.graphs[0].series[0].ys;
    // x = 1 の跳びの直前と直後、終わり
    let at = |x: f64| f.times.iter().position(|t| (t - x).abs() < 1e-9).unwrap();
    close(ys[at(1.0)], 1.5, "1 まで");
    close(ys[at(2.0)], 5.0, "2 まで");
    close(ys[ys.len() - 1], 10.5, "3 まで");
    assert!(ys[at(1.0) - 1] < 0.5);
    for t in &f.tracks {
        let (layer, Part::Shown) = (match t.target { Target::Fills(k) => &s.fills[k], Target::Lines(k) => &s.lines[k], _ => panic!() }, t.part) else { panic!() };
        assert_eq!(t.data[t.data.len() - 1] as usize, layer.len(), "最後のコマは全部: {}", layer.name);
        assert!(t.data.chunks(2).zip(t.data.chunks(2).skip(1)).all(|(a, b)| a[1] <= b[1]));
    }
}

/// つかんだ点を動かしたときの、書き込む先と新しい値（`dy` だけ上・`dx` だけ右へ）
fn pulled(s: &Scene, at: (f64, f64), dx: f64, dy: f64) -> Vec<(String, f64)> {
    let h = s.handles.iter().find(|h| (h.at[0] - at.0).abs() < 1e-6 && (h.at[1] - at.1).abs() < 1e-4).unwrap_or_else(|| panic!("{at:?} につかめる点が無い: {:?}", s.handles));
    h.write.iter().filter_map(|w| if let Write::Slide { key, value, slope, range, .. } = w { Some((key.clone(), (value + slope[0] * dx + slope[1] * dy).clamp(range.0, range.1))) } else { None }).collect()
}

/// 段・柱をつかむと、段の高さを決めている数が変わる
#[test]
fn steps_can_be_held() {
    let one = |v: Vec<(String, f64)>, key: &str, value: f64| {
        assert_eq!(v.len(), 1, "{v:?}");
        assert_eq!(v[0].0, key);
        close(v[0].1, value, key);
    };
    let c = [("plane", "column")];
    // F = x + h⌊x⌋、h = 1/2: x = 2 の段の上は 2 + 2h = 3、柱は 2h = 1
    let s = over("$h=0.5;;F(x)=x+hfloor(x);;@int(F,0,3)(x)", &c);
    one(pulled(&s, (2.0, 3.0), 0.0, 1.0), "param:h", 1.0);
    one(pulled(&s, (2.0, 1.0), 0.0, 1.0), "param:h", 1.0);
    one(pulled(&s, (3.0, 1.5), 0.0, 3.0), "param:h", 1.5);
    // 数で書いた行: F の行の 0 番目の数
    let s = over("F(x)=x+2floor(x);;@int(F,0,3)(x)", &c);
    one(pulled(&s, (1.0, 2.0), 0.0, 1.0), "number:F:0", 3.0);
    // 段の場所もスライダーなら、横にも動く
    let s = over("$h=2;;$c=1;;F(x)=x+h heaviside(x-c);;@stieltjes(x,0,3)(x,F(x))", &c);
    let v = pulled(&s, (1.0, 3.0), 0.5, 1.0);
    assert_eq!(v.iter().map(|v| v.0.as_str()).collect::<Vec<_>>(), ["param:c", "param:h"]);
    close(v[0].1, 1.5, "c");
    // 点は (c, c + h): 右へ 0.5・上へ 1 なら h は 0.5 増える
    close(v[1].1, 2.5, "h");
    // 測度の点の重み
    let s = over("$k=3;;{mu}={lambda}+k{delta}_1;;@lebint([0,2];{mu};x)(2x)", &[("bars", "column")]);
    one(pulled(&s, (1.0, 6.0), 0.0, -2.0), "param:k", 2.0);
    let s = over("{mu}={lambda}+2{delta}_1;;@lebint([0,2];{mu};x)(x^(2))", &[("bars", "column")]);
    one(pulled(&s, (1.0, 2.0), 0.0, 1.0), "number:mu:0", 3.0);
    // 0 までは下げられない（段が消えると、つかみ直せない）
    assert!(pulled(&s, (1.0, 2.0), 0.0, -50.0)[0].1 > 0.0);
}

/// 段の高さを決めている数が無ければ、つかめない（曲線の形だけの数・決まった 1 倍の段）
#[test]
fn steps_that_cannot_be_held() {
    for text in ["F(x)=x+floor(x);;@int(F,0,3)(x)", "$a=2;;F(x)=a x+floor(x);;@int(F,0,3)(x)", "F(x)=x^(3)+floor(x);;@int(F,0,3)(x)"] {
        let s = over(text, &[("plane", "column")]);
        assert!(s.handles.is_empty(), "{text}: {:?}", s.handles);
        assert!(s.notes.iter().any(|n| n.contains("掛かっていれば")), "{:?}", s.notes);
    }
}

/// ⚙ を入れなければ、今までの絵のまま
#[test]
fn pictures_stay_until_asked() {
    let s = over("{mu}={lambda}+2{delta}_1;;@lebint([0,2];{mu};x)(x^(2))", &[]);
    assert!(columns(&s).is_empty() && s.frames.is_none());
    assert!(named(&s.points, "点の重み").is_some());
    let s = over("F(x)=x+floor(x);;@int(F,0,3)(x)", &[]);
    assert!(columns(&s).is_empty() && named(&s.fills, "g の跳び").is_some());
}

/// 1 変数の劣微分: 束の塗り・つかむ点・支えるかどうかの文
#[test]
fn lines_that_support_a_corner() {
    // (行, 支える傾き, 支えない傾き)。端はちょうど支える
    for (text, good, bad) in [
        ("f(x)=abs(x);;∂f(0)", vec!["-1", "0", "0.3", "1"], vec!["-1.001", "1.01", "3", "-7"]),
        ("f(x)=max(2x,-x);;∂f(0)", vec!["-1", "2", "1.5"], vec!["-1.2", "2.1", "9"]),
        ("g(x)=x^(2)+abs(x-1);;∂g(1)", vec!["1", "2", "3"], vec!["0.9", "3.1", "0"]),
        ("f(x)=x^(2);;∂f(1)", vec!["2"], vec!["1.9", "2.1", "0"]),
        // 上にとがった点では、どの傾きも支えない
        ("f(x)=-abs(x);;∂f(0)", vec![], vec!["-1", "0", "1"]),
    ] {
        for (list, sure) in [(good, true), (bad, false)] {
            for m in list {
                let s = over(text, &[("slope", m)]);
                assert_eq!(s.notes[0].contains(": 支える（"), sure, "{text} 傾き {m}: {}", s.notes[0]);
                let h = &s.handles[0];
                let Write::Slide { key, value, .. } = &h.write[1] else { panic!() };
                assert_eq!((key.as_str(), *value), ("slope", m.parse().unwrap()));
            }
        }
    }
    // つかむ点は直線の上: f(x) = |x − 1| の点 (1, 0) を通り、傾き 1/2
    let s = over("f(x)=abs(x-1);;∂f(1)", &[("slope", "0.5")]);
    let h = s.handles[0].at;
    close(h[1], 0.5 * (h[0] - 1.0), "直線の上");
    // 支えないときは、f が下になる点を挙げる: |x| と 1.5x、x = 4 なら 4 < 6
    let s = over("f(x)=abs(x);;∂f(0)", &[("slope", "1.5")]);
    assert!(s.notes[0].ends_with("支えない。f(5) = 5 < 7.5"), "{}", s.notes[0]);
    assert!(named(&s.fills, "支える直線").is_some());
    // 支えても支えなくても、文の行の数は同じ
    assert_eq!(s.notes.len(), over("f(x)=abs(x);;∂f(0)", &[]).notes.len());
    // 名前を付けた行・クラークの劣微分には重ねない
    let (s, k) = sheet("f(x)=abs(x);;S=∂f(0)");
    assert!(s.read(k).unwrap().over.is_none());
}

/// 2 変数の劣微分の集合。定義 f(v) ≥ f(p) + s·(v − p) の点ごとの確かめと、判定が合う
#[test]
fn planes_that_support_a_corner() {
    fn value(name: &str, x: f64, y: f64) -> f64 {
        match name {
            "abs(x)+abs(y)" => x.abs() + y.abs(),
            "2abs(x)+3abs(y)" => 2.0 * x.abs() + 3.0 * y.abs(),
            "max(x,y,0)" => x.max(y).max(0.0),
            "sqrt(x^(2)+y^(2))" => x.hypot(y),
            "sqrt(x^(2)+4y^(2))+x" => x.hypot(2.0 * y) + x,
            "abs(x)+abs(y)+abs(x-y)" => x.abs() + y.abs() + (x - y).abs(),
            "abs(x+y)+x^(2)" => (x + y).abs() + x * x,
            "x^(2)+y^(2)" => x * x + y * y,
            "max(abs(x),abs(y))" => x.abs().max(y.abs()),
            "x^(2)-y^(2)" => x * x - y * y,
            "-abs(x)-abs(y)" => -x.abs() - y.abs(),
            _ => panic!("{name}"),
        }
    }
    for (body, (a, b)) in [
        ("abs(x)+abs(y)", (0.0, 0.0)),
        ("abs(x)+abs(y)", (1.0, 0.0)),
        ("2abs(x)+3abs(y)", (0.0, 0.0)),
        ("max(x,y,0)", (0.0, 0.0)),
        ("max(x,y,0)", (2.0, 2.0)),
        ("sqrt(x^(2)+y^(2))", (0.0, 0.0)),
        ("sqrt(x^(2)+4y^(2))+x", (0.0, 0.0)),
        ("abs(x)+abs(y)+abs(x-y)", (0.0, 0.0)),
        ("abs(x+y)+x^(2)", (1.0, -1.0)),
        ("x^(2)+y^(2)", (1.0, 2.0)),
        ("max(abs(x),abs(y))", (0.0, 0.0)),
        ("x^(2)-y^(2)", (0.0, 0.0)),
        ("-abs(x)-abs(y)", (0.0, 0.0)),
    ] {
        let (mut yes, mut no) = (0, 0);
        for i in -8..=8 {
            for j in -8..=8 {
                let (s, t) = (f64::from(i) * 0.5, f64::from(j) * 0.5);
                // 定義のとおりに、たくさんの点で（近くも遠くも）
                let mut sure = true;
                for k in 0..720 {
                    let w = std::f64::consts::TAU * f64::from(k) / 720.0;
                    for r in [1e-3, 0.1, 1.0, 10.0] {
                        let (u, v) = (r * w.cos(), r * w.sin());
                        sure &= value(body, a + u, b + v) >= value(body, a, b) + s * u + t * v - 1e-9;
                    }
                }
                let k = kind(&format!("f(x,y)={body};;({s},{t})∈∂f({a},{b})"));
                assert_eq!(k.starts_with("成り立つ"), sure, "{body} ({s}, {t}): {k}");
                if sure { yes += 1 } else { no += 1 }
            }
        }
        assert!(no > 0 && (yes > 0 || body.contains('-')), "{body}: {yes} {no}");
    }
    // 凸だと示せない関数は断る。最後の 1 つは、値の無い所がある
    for body in ["abs(x y)", "sin(x)abs(y)", "1/y+x", "min(x,y)+x^(4)y"] {
        let (s, k) = sheet(&format!("f(x,y)={body};;∂f(0,1)"));
        let e = s.error(k);
        assert!(e.contains("決められませんでした") || e.contains("決まりません"), "{body}: {e}");
    }
    // 点の名前・スライダー
    assert!(kind("$c=1;;f(x,y)=abs(x-c)+abs(y);;p=(1,0);;∂f(p)").contains("[−1, 1] × [−1, 1]"));
}

fn kind(text: &str) -> String {
    let (s, k) = sheet(text);
    s.kind(k)
}

/// 2 変数の図: 3D は平面と 2 つの点、2D は傾きの点
#[test]
fn the_plane_can_be_tilted() {
    let (s, k) = sheet("f(x,y)=abs(x)+abs(y);;∂f(0,0)");
    let flat = s.over(k);
    assert_eq!(flat.handles.len(), 1);
    let solid = |a: &str, b: &str| s.clone().solid().set("slope", a).set("slope2", b).scene(k);
    let (good, bad) = (solid("1", "-1"), solid("1", "-1.5"));
    assert!(good.notes[0].contains(": 支える（") && bad.notes[0].contains(": 支えない。f("), "{:?} {:?}", good.notes, bad.notes);
    assert_eq!(good.handles.len(), 2);
    let Write::Slide { key, slope, .. } = &good.handles[1].write[2] else { panic!("{:?}", good.handles[1]) };
    // y の向きの縁の点: 高さ 1 だけ上げると、傾きは 1/隔たり
    assert_eq!(key, "slope2");
    close(slope[2] * good.handles[1].at[1], 1.0, "傾き");
    // f が平面より下にあるマスだけ、別の色
    assert!(good.fills.len() == 1 && bad.fills.len() == 2);
    assert_eq!(good.notes.len(), bad.notes.len());
}

/// 時間尺度の柱: 幅は次の点までの間、合計は手計算の値
#[test]
fn columns_on_a_time_scale() {
    let sum = |s: &Scene, k: usize| -> f64 {
        let f = s.frames.as_ref().unwrap();
        let mut out = 0.0;
        for t in &f.tracks {
            if let Target::Fills(j) = t.target {
                let (from, n) = (t.data[2 * k] as usize, t.data[2 * k + 1] as usize);
                let part = Layer { points: s.fills[j].points[3 * from..3 * (from + n)].to_vec(), ..s.fills[j].clone() };
                out += if part.name.contains("引く") { -area(&part) } else { area(&part) };
            }
        }
        out + named(&s.fills, "区間の所（ふつう").map_or(0.0, area) - named(&s.fills, "区間の所（引く").map_or(0.0, area)
    };
    for (text, want, usual) in [
        ("{vec_T}=⦃0,1/4,1/2,3/4,1⦄;;@tsint(t,0,1)(t^(2))", 7.0 / 32.0, 1.0 / 3.0),
        ("{vec_T}=⦃0,1,3⦄;;@tsint(t,0,3)(t-2)", -2.0 - 2.0, 4.5 - 6.0),
        ("{vec_T}=[0,1]∪⦃2,3⦄;;@tsint(t,\"{vec_T}\")(t)", 3.5, 4.5),
        ("@tsint(t,\"⟨1,2,4⟩\")(t^(2))", 1.0 + 8.0, 21.0),
        ("$h=0.5;;{vec_T}=h ℤ;;@tsint(s,0,2)(s)", 0.5 * (0.5 + 1.0 + 1.5), 2.0),
    ] {
        let s = over(text, &[]);
        close(sum(&s, 0), want, text);
        let f = s.frames.as_ref().unwrap();
        // 間を分けると、ふつうの積分に近づく（差は、分ける数に反比例して小さくなる）
        let last = f.times.len() - 1;
        let gap = |k: usize| (sum(&s, k) - usual).abs();
        assert!(gap(last) < gap(0) / 60.0, "{text}: {} → {}", gap(0), gap(last));
        assert_eq!(s.graphs[0].series.len(), 2);
        close(s.graphs[0].series[1].ys[0], usual, text);
        assert!(kind(text).starts_with("時間尺度の積分の値"));
    }
    // 向きを逆にすると、合計の符号が逆
    let s = over("{vec_T}=⦃0,1,3⦄;;@tsint(t,3,0)(t-2)", &[]);
    close(s.graphs[0].series[0].ys[0], 4.0, "逆");
    // ℝ なら柱は無い
    let s = over("{vec_T}=ℝ;;@tsint(t,0,2)(t)", &[]);
    assert!(s.frames.is_none() && s.notes[0].contains("ふつうの積分と同じ"), "{:?}", s.notes);
}

/// 𝕋 の点を横につかむと、𝕋 の行の数が変わる。積分の端は動かせない
#[test]
fn points_of_a_time_scale_can_be_held() {
    let s = over("{vec_T}=⦃0,1,3⦄;;@tsint(t,0,3)(t)", &[]);
    assert_eq!(s.handles.len(), 1);
    let v = pulled(&s, (1.0, 0.0), 0.5, 0.0);
    assert_eq!(v[0].0, "number:vec_T:1");
    close(v[0].1, 1.5, "真ん中の点");
    // スライダーの点
    let s = over("$c=2;;{vec_T}=⦃0,c,3⦄;;@tsint(t,0,3)(t)", &[]);
    let v = pulled(&s, (2.0, 0.0), -0.5, 0.0);
    assert_eq!(v[0].0, "param:c");
    close(v[0].1, 1.5, "c");
    // 全体の積分なら、端も
    assert_eq!(over("{vec_T}=⦃0,1,3⦄;;@tsint(t,\"{vec_T}\")(t)", &[]).handles.len(), 3);
}

/// 極限と積分の順番: 2 つの値を別々に求めて、違うときだけ「違う」と言う
#[test]
fn limits_and_integrals_side_by_side() {
    for (text, outer, inner, verdict) in [
        ("@lim(n,∞) @int(x,0,1)(n^(2)x e^(-n x))", "= 1、", "= 0", "違います"),
        ("@lim(n,∞) @int(x,0,1)(n x^(n))", "= 1、", "= 0", "違います"),
        ("@lim(m,∞) @int(t,0,1)(2m^(2)t e^(-m t))", "= 2、", "= 0", "違います"),
        ("@int(x,0,1)(@lim(n,∞) n^(2)x e^(-n x))", "= 1、", "= 0", "違います"),
        ("@lim(n,∞) @int(x,0,1)(x^(n))", "= 0、", "= 0", "同じ値です"),
        ("@lim(n,∞) @int(x,0,1)(n x e^(-n x))", "= 0、", "= 0", "同じ値です"),
        ("@lim(n,∞) @int(x,0,1)(x+x^(2)/n)", "= 1/2、", "= 1/2", "同じ値です"),
        ("@lim(n,∞) @int(x,0,1)(x+1/n)", "= 1/2、", "= 1/2", "同じ値です"),
        // 低く広がる山
        ("@lim(n,∞) @int(x,0,∞)(x/n^(2) e^(-x/n))", "= 1、", "= 0", "違います"),
        // 行き先を決められないもの
        ("@lim(n,∞) @int(x,0,1)(sin(n x))", "= 0、", "決められません", "決められません"),
    ] {
        let s = over(text, &[]);
        assert!(s.notes[0].contains(outer) && s.notes[0].ends_with(inner), "{text}: {:?}", s.notes);
        assert!(s.notes[1].contains(verdict), "{text}: {:?}", s.notes);
        let f = s.frames.as_ref().unwrap();
        assert_eq!(f.texts.len(), f.times.len());
        // コマの面積（塗り）は、その番号の積分の値
        let size = &s.graphs[0].series[0].ys;
        let Some(t) = f.tracks.iter().find(|t| t.target == Target::Fills(0)) else { panic!() };
        if s.fills.len() == 1 && !text.contains("∞)(x/") {
            for k in [0, 5, 12] {
                let (from, n) = (t.data[2 * k] as usize, t.data[2 * k + 1] as usize);
                let part = Layer { points: s.fills[0].points[3 * from..3 * (from + n)].to_vec(), ..Default::default() };
                assert!((area(&part) - size[k]).abs() < 2e-3, "{text} {k}: {} と {}", area(&part), size[k]);
            }
        }
    }
}

/// 終わりの無い範囲でも、どの番号の面積も出る（∫₀^∞ (x/n²)e^{−x/n} dx = 1）
#[test]
fn areas_of_spreading_hills() {
    let s = over("@lim(n,∞) @int(x,0,∞)(x/n^(2) e^(-x/n))", &[]);
    for v in &s.graphs[0].series[0].ys {
        close(*v, 1.0, "面積");
    }
}

/// 極限と積分の組でない行・2 つを比べる等式の行には、重ねない
#[test]
fn other_limits_stay() {
    for text in ["@lim(n,∞) @int(x,0,1)(n x^(n)) = @int(x,0,1)(@lim(n,∞) n x^(n))", "@lim(n,∞) @int(x,0,1)(n x^(n))=1","@lim(n,∞) (1+1/n)^(n)", "@int(x,0,1)(x^(2))", "@lim(n,∞) @int(x,0,1)(x^(2))", "@lim(n,∞) @sum(k,1,n)(1/2^(k))"] {
        let (s, k) = sheet(text);
        assert!(s.read(k).unwrap().over.is_none_or(|s| s.feature != "limit_steps"), "{text}");
    }
}
