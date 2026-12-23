//! 時間で変わる流れと、運ばれる領域（文書 30 の DF7。`core/src/views/transport.rs`）と、足した解き方（`states.rs`）のテスト。
//! 正解は手で解いたもの。流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_transport)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Part, Role, Scene, Target, Write, P3};
use graph_core::timing;
use std::f64::consts::{PI, TAU};
use view::Sheet;

const PATH: &str = "1 つの粒子の道（実線）";
const STREAK: &str = "出し続けた粒子の線（点つき）";
const STREAM: &str = "今の時刻の流線（破線）";
const EDGE: &str = "運ばれた領域";

fn sheet(rows: &[&str], set: &[(&str, &str)]) -> Sheet {
    let mut s = set.iter().fold(Sheet::new(rows), |s, (k, v)| s.set(k, v));
    s.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    s
}

/// 流れの線を、点 (x, y) から T まで
fn flow(row: &str, p: [&str; 2], to: &str) -> Sheet {
    sheet(&[row], &[("flow", "true"), ("flowx", p[0]), ("flowy", p[1]), ("flowto", to)])
}

/// 丸い領域（中心・半径）を T まで
fn carry(row: &str, c: [&str; 3], to: &str) -> Sheet {
    sheet(&[row], &[("flowset", "@"), ("flowcx", c[0]), ("flowcy", c[1]), ("flowr", c[2]), ("flowto", to)])
}

/// 自分の絵か、重ねた絵
fn draw(s: &Sheet, k: usize) -> Scene {
    let l = s.read(k).unwrap_or_else(|e| panic!("誤り: {e}"));
    let s = match l.plot {
        Plot::Scene(s) => *s,
        _ => l.over.expect("重ねた絵が無い"),
    };
    s.check().unwrap();
    s
}

fn times(s: &Scene) -> &[f64] {
    &s.frames.as_ref().expect("▶ が無い").times
}

/// 時刻 t に、いちばん近いコマの番号
fn frame(s: &Scene, t: f64) -> usize {
    let ts = times(s);
    (0..ts.len()).min_by(|a, b| (ts[*a] - t).abs().total_cmp(&(ts[*b] - t).abs())).unwrap()
}

/// 線の層の、コマ k の点（切れ目は除く）
fn line(s: &Scene, name: &str, k: usize) -> Vec<P3> {
    let id = s.lines.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い"));
    let f = s.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Lines(id)).expect("動かない線");
    let all = s.lines[id].points.clone();
    let n = t.data.len() / f.times.len();
    let now = &t.data[k * n..(k + 1) * n];
    let data = if t.part == Part::Shown { all[..3 * now[1] as usize].to_vec() } else { now.to_vec() };
    data.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect()
}

#[track_caller]
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} のはず {b}");
}

fn has(s: &Scene, text: &str) -> bool {
    s.notes.iter().any(|n| n.contains(text))
}

#[track_caller]
fn says(s: &Scene, text: &str) {
    assert!(has(s, text), "{text} が無い: {:#?}", s.notes);
}

fn areas(s: &Scene) -> Vec<f64> {
    s.graphs.iter().find(|g| g.title.contains("面積")).expect("面積のグラフが無い").series[0].ys.clone()
}

/// 面積が、初めの値の `want(t)` 倍か
#[track_caller]
fn grows(s: &Scene, first: f64, want: impl Fn(f64) -> f64, tol: f64) {
    for (t, a) in times(s).iter().zip(areas(s)) {
        assert!((a / (first * want(*t)) - 1.0).abs() <= tol, "t = {t}: 面積 {a}、手計算 {}", first * want(*t));
    }
}

// ---- 行の読み分け ----

#[test]
fn a_tuple_with_coordinates_and_time_is_a_moving_field() {
    // 今までは誤りの行。⚙ が無くても、矢印が ▶ で変わる
    let s = sheet(&["(y,-x+ cos t)"], &[]);
    assert!(s.kind(0).contains("時間で変わる流れ（0 ≤ t ≤ 10）"), "{}", s.kind(0));
    let scene = s.scene(0);
    let f = scene.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Arrows).unwrap();
    let n = 6 * scene.arrows.len();
    assert!(n > 600);
    for k in [0, 37, f.times.len() - 1] {
        for a in t.data[k * n..(k + 1) * n].chunks_exact(6) {
            let (c, d) = ([(a[0] + a[3]) / 2.0, (a[1] + a[4]) / 2.0], [a[3] - a[0], a[4] - a[1]]);
            let want = [c[1], -c[0] + f.times[k].cos()];
            near(d[0] * want[1] - d[1] * want[0], 0.0, 1e-9);
            assert!(d[0] * want[0] + d[1] * want[1] > 0.0);
        }
    }
    // ▶ を押す前の矢印は、棒の位置（終わり）のもの
    assert_eq!(scene.arrows[0].to[..], t.data[t.data.len() - n + 3..t.data.len() - n + 6]);
}

#[test]
fn old_rows_keep_their_pictures() {
    for (row, kind) in [
        ("(1, cos t)", "媒介変数表示の曲線"),
        ("(t,t^(2))", "媒介変数表示の曲線"),
        ("(-y,x)", "ベクトル場"),
        ("F(x,y,t)=(1, cos t)", "F の定義（立体"),
        ("F(x,y)=(y,-x)", "F の定義（ベクトル場）"),
        ("x'=1,y'= cos t", "常微分方程式の解曲線"),
    ] {
        let l = sheet(&[row], &[]).read(0).unwrap();
        assert!(l.kind.starts_with(kind) && l.over.is_none(), "{row}: {}", l.kind);
        assert!(!matches!(l.plot, Plot::Scene(_)), "{row}");
    }
    // 媒介変数 u と座標の混ざった組は、今までどおり誤り
    assert!(sheet(&["(x+u,t)"], &[]).read(0).is_err());
    // ⚙ を入れても、関係の無い行は変わらない
    for row in ["y=x^(2)", "(1, cos t)", "x^(2)+y^(2)=1", "G(t)=t^(2)"] {
        let l = sheet(&[row], &[("flow", "true")]).read(0).unwrap();
        assert!(l.over.is_none(), "{row}");
    }
}

// ---- 流れの線 ----

#[test]
fn three_lines_differ_when_the_field_changes_with_time() {
    // F = (1, cos t)、出す点 (−2, 1): 道は (−2 + s, 1 + sin s)、出し続けた線は (−2 + t − s, 1 + sin t − sin s)、流線は傾き cos t の直線
    let s = flow("F(x,y,t)=(1, cos t)", ["-2", "1"], "6");
    assert!(s.kind(0).contains("F の定義（時間で変わる流れ"), "{}", s.kind(0));
    let s = draw(&s, 0);
    for at in [1.5, 3.0, 6.0] {
        let k = frame(&s, at);
        let t = times(&s)[k];
        let path = line(&s, PATH, k);
        path.iter().for_each(|p| near(p[1], 1.0 + (p[0] + 2.0).sin(), 1e-8));
        assert!(path.last().unwrap()[0] <= -2.0 + t + 1e-9 && path.last().unwrap()[0] > -2.0 + t - 0.1);
        let streak = line(&s, STREAK, k);
        streak.iter().for_each(|p| near(p[1], 1.0 + t.sin() - (t - (p[0] + 2.0)).sin(), 1e-8));
        near(streak.iter().fold(-9.0, |m, p| m.max(p[0])), -2.0 + t, 1e-9);
        let stream = line(&s, STREAM, k);
        assert!(stream.len() > 100);
        stream.iter().for_each(|p| near(p[1] - 1.0, t.cos() * (p[0] + 2.0), 1e-7));
    }
    says(&s, "3 つの線は別のものです");
}

#[test]
fn three_lines_agree_when_the_field_is_steady() {
    // 回転: どれも、出した点を通る円の上
    let s = flow("(-y,x)", ["2", "0"], "5");
    assert!(s.kind(0).starts_with("ベクトル場"));
    let s = draw(&s, 0);
    assert!(s.arrows.is_empty());
    for name in [PATH, STREAK, STREAM] {
        for k in [10, 60, times(&s).len() - 1] {
            let l = line(&s, name, k);
            assert!(!l.is_empty());
            l.iter().for_each(|p| near(p[0].hypot(p[1]), 2.0, 1e-7));
        }
    }
    // 出し続けた線は、道と同じ角の所まで
    let k = frame(&s, 2.5);
    let t = times(&s)[k];
    for name in [PATH, STREAK] {
        near(line(&s, name, k).iter().map(|p| p[1].atan2(p[0])).fold(0.0, f64::max), t, 0.05);
    }
    says(&s, "3 つの線は重なります");
    // 流線は一周で閉じて、何周もしない
    assert!(line(&s, STREAM, 0).len() < 480);
}

#[test]
fn a_slider_can_make_the_lines_agree() {
    let s = |a: f64| draw(&flow("(y,- sin x+a cos t)", ["1", "0"], "8").param("a", a), 0);
    says(&s(0.5), "3 つの線は別のものです");
    says(&s(0.0), "今の値では");
    let l = s(0.0);
    line(&l, STREAK, times(&l).len() - 1).iter().for_each(|p| near(p[1] * p[1] / 2.0 - p[0].cos(), -(1f64.cos()), 1e-6));
}

#[test]
fn nonlinear_steady_lines_agree() {
    // 振り子 (y, −sin x) の E = y²/2 − cos x は、3 つの線の上で同じ
    let s = draw(&flow("P(x,y)=(y,- sin x)", ["1", "0.5"], "8"), 0);
    let e = |p: &P3| p[1] * p[1] / 2.0 - p[0].cos();
    let want = e(&[1.0, 0.5, 0.0]);
    for name in [PATH, STREAK, STREAM] {
        line(&s, name, times(&s).len() - 1).iter().for_each(|p| near(e(p), want, 1e-6));
    }
}

#[test]
fn forced_oscillator_matches_its_solution() {
    // x′ = y, y′ = −x + cos 2t、(0, 0) から: x = (cos t − cos 2t)/3
    let s = draw(&flow("(y,-x+ cos(2t))", ["0", "0"], "7"), 0);
    for k in [13, 77, times(&s).len() - 1] {
        let (t, p) = (times(&s)[k], *line(&s, PATH, k).last().unwrap());
        let f = s.frames.as_ref().unwrap();
        // 動く点は、ちょうどその時刻の所
        let (id, _) = s.points.iter().enumerate().find(|(_, l)| l.role == Role::Main && l.len() == 1).unwrap();
        let d = &f.tracks.iter().find(|x| x.target == Target::Points(id)).unwrap().data[3 * k..3 * k + 3];
        near(d[0], (t.cos() - (2.0 * t).cos()) / 3.0, 1e-8);
        near(d[1], (2.0 * (2.0 * t).sin() - t.sin()) / 3.0, 1e-8);
        assert!((p[0] - d[0]).hypot(p[1] - d[1]) < 0.05);
    }
    says(&s, "3 つの線は別のものです");
}

#[test]
fn time_can_start_anywhere() {
    // (1, 2t) を t = 1 から: 道は y = (1 + s)² − 1
    let s = sheet(&["V(x,y,t)=(1,2t)"], &[("flow", "true"), ("flowx", "0"), ("flowy", "0"), ("flowfrom", "1"), ("flowto", "3")]);
    let s = draw(&s, 0);
    assert_eq!((times(&s)[0], *times(&s).last().unwrap()), (1.0, 3.0));
    line(&s, PATH, times(&s).len() - 1).iter().for_each(|p| near(p[1], (1.0 + p[0]).powi(2) - 1.0, 1e-9));
    assert!(sheet(&["(x,t)"], &[("flowfrom", "2"), ("flowto", "2")]).error(0).contains("時刻の範囲"));
}

#[test]
fn space_fields_are_followed_too() {
    // (−y, x, 1) は半径 1 のらせん。(−y, x, cos t) の道は z = sin t
    let set = [("flow", "true"), ("flowx", "1"), ("flowy", "0"), ("flowz", "0"), ("flowto", "4")];
    let s = draw(&sheet(&["(-y,x,1)"], &set).solid(), 0);
    let end = times(&s).len() - 1;
    for name in [PATH, STREAK, STREAM] {
        line(&s, name, end).iter().for_each(|p| {
            near(p[0], p[2].cos(), 1e-6);
            near(p[1], p[2].sin(), 1e-6);
        });
    }
    let s = draw(&sheet(&["(-y,x, cos t)"], &set).solid(), 0);
    let p = *line(&s, PATH, end).last().unwrap();
    near(p[2], 4f64.sin(), 1e-8);
    assert!(s.arrows.len() > 100 && s.handles[0].write[2] == Write::Setting("flowz".into()));
    // 2D では z = 0 の上で
    says(&draw(&sheet(&["(-y,x, cos t)"], &set), 0), "平面 z = 0");
}

#[test]
fn coordinate_equations_are_fields() {
    let s = flow("x'=1,y'= cos t", ["0", "0"], "5");
    assert!(s.kind(0).starts_with("常微分方程式の解曲線"));
    let s = draw(&s, 0);
    line(&s, PATH, times(&s).len() - 1).iter().for_each(|p| near(p[1], p[0].sin(), 1e-8));
    // 書いた順が逆でも、x は横
    let s = draw(&flow("y'=2,x'=1", ["0", "0"], "2"), 0);
    line(&s, PATH, times(&s).len() - 1).iter().for_each(|p| near(p[1], 2.0 * p[0], 1e-9));
}

#[test]
fn points_are_grabbed_and_sliders_are_counted() {
    let s = sheet(&["(a y,-x+ sin t)"], &[("flow", "true"), ("flowset", "@")]).param("a", 2.0).param("t", 1.0);
    assert!(s.read(0).unwrap().used_params.contains(&"a".to_string()));
    // t は時間: 同じ名前のスライダーの値で、絵は変わらない
    let bits = |s: Sheet| draw(&s, 0).pack(false).data.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert!(bits(s.clone()) == bits(s.clone().param("t", 5.0)));
    let s = draw(&s, 0);
    let writes: Vec<_> = s.handles.iter().map(|h| h.write[0].clone()).collect();
    assert_eq!(writes, [Write::Setting("flowcx".into()), Write::Setting("flowx".into())]);
    let kept: Vec<&str> = s.keep.iter().map(|k| k.0.as_str()).collect();
    assert_eq!(kept, ["flowcx", "flowcy", "flowr", "flowx", "flowy"]);
    // 決めていない文字は、スライダーを足すボタンの出る誤り
    assert!(sheet(&["(b y,t)"], &[]).error(0).contains("変数 'b'"));
}

// ---- 止まる所 ----

#[test]
fn finite_time_blow_up_is_told() {
    // x′ = x²、x(0) = 1/2 は t = 2 で発散
    let s = draw(&flow("(x^(2),0)", ["0.5", "1"], "5"), 0);
    says(&s, "粒子は t = 2 で発散します（有限の時間で (+∞, 1) へ行く");
    let k = frame(&s, 1.0);
    near(line(&s, PATH, k).last().unwrap()[0], 1.0, 0.05);
    assert!(s.frames.as_ref().unwrap().texts.last().unwrap().contains("粒子は止まりました"));
    // 負の向き: y′ = −y² は、y(0) = −1/4 から t = 4 で −∞
    says(&draw(&flow("(0,-y^(2)+0x)", ["1", "-0.25"], "6"), 0), "粒子は t = 4 で発散します（有限の時間で (1, −∞) へ行く");
}

#[test]
fn exponential_growth_is_not_called_a_blow_up() {
    let s = draw(&flow("(3x,-y)", ["1", "1"], "10"), 0);
    assert!(!has(&s, "発散します") && !has(&s, "止ま"), "{:?}", s.notes);
    let s = draw(&flow("(50x,-y)", ["1", "1"], "10"), 0);
    assert!(!has(&s, "発散します"), "{:?}", s.notes);
    says(&s, "計算できる大きさを超えました");
}

#[test]
fn leaving_the_domain_is_told() {
    // x = t が 1 を越えると √(1−x) に値が無い
    let s = draw(&flow("(1, sqrt(1-x))", ["0", "0"], "3"), 0);
    says(&s, "粒子は t = 1 に (1, 0.66667) で止まりました");
    assert!(s.points.iter().any(|l| l.role == Role::Warn));
    // x′ = −1/x、x(0) = 1: x² = 1 − 2t なので t = 1/2 に 0 へ
    says(&draw(&flow("(-((1)/(x)),0)", ["1", "0"], "3"), 0), "粒子は t = 0.5 に (0, 0) で止まりました");
    // 初めから値が無い
    says(&draw(&flow("( ln x,y)", ["-1", "0"], "3"), 0), "出る点 (−1, 0) で場の値が無い");
    // 時刻で値が無くなる場: 後から出た粒子も同じ時刻で止まる
    says(&draw(&flow("(x, sqrt(2-t))", ["1", "0"], "5"), 0), "粒子は t = 2 に");
}

// ---- 領域を運ぶ ----

#[test]
fn rotation_and_shear_keep_the_area() {
    for row in ["(-y,x)", "(y,0)", "K(x,y,t)=(y cos t,0)", "x'=y,y'=-x"] {
        let s = draw(&carry(row, ["1", "1", "0.8"], "6"), 0);
        grows(&s, PI * 0.64, |_| 1.0, 1e-8);
        says(&s, "どこでも 0 なので");
        // まっすぐのまま写るので、点は足さない
        assert!(!has(&s, "点を足して"), "{row}");
    }
    // ずりの形: (x, y) → (x + 3y, y)
    let s = draw(&carry("(y,0)", ["0", "0", "1"], "3"), 0);
    for p in line(&s, EDGE, times(&s).len() - 1) {
        near((p[0] - 3.0 * p[1]).hypot(p[1]), 1.0, 2e-3);
    }
}

#[test]
fn constant_divergence_is_an_exponential() {
    let s = draw(&carry("(x,y)", ["0.5", "0", "0.5"], "2"), 0);
    grows(&s, PI / 4.0, |t| (2.0 * t).exp(), 1e-8);
    says(&s, "どこでも 2 なので");
    // 縮むほう・スライダー: 発散 a − 2
    let s = draw(&carry("(a x,-2y+x)", ["0", "0", "1"], "3").param("a", 0.5), 0);
    grows(&s, PI, |t| (-1.5 * t).exp(), 1e-8);
    says(&s, "どこでも −1.5 なので");
}

#[test]
fn divergence_of_time_alone() {
    // 発散 cos t: 面積は e^(sin t) 倍
    let s = draw(&carry("(x cos t,1)", ["0", "0", "1"], "6"), 0);
    grows(&s, PI, |t| t.sin().exp(), 1e-8);
    says(&s, "t だけで決まる");
}

#[test]
fn bent_regions_get_more_points_and_keep_the_area() {
    // 振り子の流れは面積を変えずに、円を渦に巻く
    // 頂上 x = π の近くは、回り続ける分と戻る分に引き裂かれる
    let s = draw(&carry("(y,- sin x)", ["2.5", "0", "0.8"], "8"), 0);
    grows(&s, PI * 0.64, |_| 1.0, 1e-3);
    says(&s, "点を足して");
    let s = draw(&carry("(y,- sin x)", ["1", "0", "0.8"], "15"), 0);
    grows(&s, PI * 0.64, |_| 1.0, 2e-5);
    // E = y²/2 − cos x の範囲は、縁の点の上で変わらない
    let range = |k: usize| {
        line(&s, EDGE, k).iter().map(|p| p[1] * p[1] / 2.0 - p[0].cos()).fold((9.0f64, -9.0f64), |(a, b), v| (a.min(v), b.max(v)))
    };
    let (a, b) = (range(0), range(times(&s).len() - 1));
    near(a.0, b.0, 2e-2);
    near(a.1, b.1, 2e-3);
}

#[test]
fn cancelling_divergence_is_only_what_was_seen() {
    // ∂P/∂x + ∂Q/∂y = cos x cos y − cos x cos y（式のままでは消えない）
    let s = draw(&carry("( sin x cos y,- cos x sin y)", ["1", "0.6", "0.4"], "5"), 0);
    grows(&s, PI * 0.16, |_| 1.0, 1e-5);
    says(&s, "通った所で見た発散は 0");
    // x² の発散 2x: 円の中心の近くで縮み、広がる
    says(&draw(&carry("(-x^(2),0)", ["1", "0", "0.5"], "2"), 0), "発散は場所で違います");
}

#[test]
fn named_sets_are_carried() {
    let rows = ["(x,0)", "A=⦃(x,y)∣(x,y)∈[-1,1]×[0,2]⦄", "B=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", "C=⦃(x,y)∣y>=x^(2)⦄", "D= ⦃(x,y)∣x^(2)+y^(2)<1⦄"];
    let with = |name: &str| sheet(&rows, &[("flowset", name), ("flowto", "1")]);
    // 正方形 [−1, 1] × [0, 2] は、幅だけ e 倍
    let s = draw(&with("A"), 0);
    grows(&s, 4.0, |t| t.exp(), 2e-3);
    assert!(!has(&s, "点を足して"));
    let edge = line(&s, EDGE, times(&s).len() - 1);
    near(edge.iter().fold(0.0, |m, p| m.max(p[0])), 1f64.exp(), 2e-2);
    // 穴のある輪
    grows(&draw(&with("B"), 0), 3.0 * PI, |t| t.exp(), 2e-3);
    grows(&draw(&with("D"), 0), PI, |t| t.exp(), 2e-3);
    assert!(with("A").read(0).unwrap().used.contains(&"A".to_string()));
    // 限りの無い集合・無い名前
    says(&draw(&with("C"), 0), "範囲の限られた集合と確かめられない");
    says(&draw(&with("E"), 0), "運ぶ領域 E がありません");
}

#[test]
fn regions_stop_before_the_blow_up() {
    // x′ = x² で、右の端 x = 1.5 は t = 2/3 に発散する
    let s = draw(&carry("(x^(2),0)", ["1", "0", "0.5"], "2"), 0);
    let a = areas(&s);
    let ts = times(&s);
    for (t, a) in ts.iter().zip(&a) {
        assert_eq!(a.is_finite(), *t < 2.0 / 3.0 - 1e-3, "t = {t}");
    }
    says(&s, "領域の中の 1 点が t = 0.666");
    assert!(s.frames.as_ref().unwrap().texts.last().unwrap().contains("領域は止まりました"));
    says(&draw(&carry("( ln x,y)", ["0", "0", "1"], "2"), 0), "初めの時刻で場の値が無い");
}

#[test]
fn solid_flows_do_not_carry_flat_regions() {
    let set = [("flowset", "@"), ("flowto", "1")];
    says(&draw(&sheet(&["(-y,x,1)"], &set).solid(), 0), "平面の流れ");
    grows(&draw(&sheet(&["(-y,x)"], &[("flowset", "@"), ("flowr", "1"), ("flowto", "1")]).solid(), 0), PI, |_| 1.0, 1e-8);
}

#[test]
fn work_in_slices_ends_the_same() {
    let s = sheet(&["(y,- sin x+0.2 cos t)"], &[("flowset", "@"), ("flowr", "1"), ("flowto", "7")]);
    let whole = draw(&s, 0);
    timing::forget_all();
    let old = timing::work_slice();
    timing::set_work_slice(20.0);
    let mut rounds = 0;
    let last = loop {
        let _slice = timing::begin_slice();
        let now = draw(&s, 0);
        rounds += 1;
        if timing::take_unfinished().is_empty() {
            break now;
        }
        assert!(rounds < 5000);
    };
    timing::set_work_slice(old);
    timing::forget_all();
    println!("{rounds} 回");
    assert!(rounds > 1);
    assert_eq!(areas(&whole), areas(&last));
    assert_eq!(whole.pack(false).data.len(), last.pack(false).data.len());
}

// ---- 足した解き方（states.rs） ----

fn series(s: &Scene, title: &str, name: &str) -> Vec<(f64, f64)> {
    let g = s.graphs.iter().find(|g| g.title.contains(title)).unwrap_or_else(|| panic!("{title} が無い"));
    let l = g.series.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name} が無い"));
    g.xs.iter().copied().zip(l.ys.iter().copied()).collect()
}

fn spring(h: &str, watch: &str) -> Scene {
    sheet(&["q'=p,p'=-q,q(0)=1,p(0)=0,0<=t<=20"], &[("leapfrog", "true"), ("midpoint", "true"), ("drift", "true"), ("h", h), ("watch", watch)]).scene(0)
}

#[test]
fn midpoint_keeps_squares_and_leapfrog_keeps_its_own() {
    // 陰的中点は q² + p² をそのまま、リープフロッグは p² + (1 − h²/4) q² をそのまま保つ（h = 1/2 なら 15/16）
    let s = spring("0.5", "q^(2)+p^(2),p^(2)+((15)/(16))q^(2)");
    let far = |v: Vec<(f64, f64)>| v.iter().filter(|p| p.1.is_finite()).fold(0.0f64, |m, p| m.max(p.1));
    // 点の間は直線でつないだ値なので、刻みの上の時刻だけを見る
    let on = |v: Vec<(f64, f64)>| v.into_iter().filter(|p| ((p.0 / 0.5).round() * 0.5 - p.0).abs() < 1e-12).collect::<Vec<_>>();
    assert!(far(on(series(&s, "q²+p² の、初めからのずれ", "陰的中点"))) < 1e-12);
    assert!(far(on(series(&s, "の、初めからのずれ", "リープフロッグ"))) > 1e-2);
    let own: Vec<_> = s.graphs.iter().filter(|g| g.title.contains("初めからのずれ")).collect();
    assert_eq!(own.len(), 2);
    assert!(own.iter().all(|g| g.log == [false, true]));
    let l = own[1].series.iter().find(|l| l.name == "リープフロッグ").unwrap();
    assert!(far(on(own[1].xs.iter().copied().zip(l.ys.iter().copied()).collect())) < 1e-12);
    says(&s, "陰的中点（h = 0.5）では、q²+p² がずれません");
}

#[test]
fn both_are_second_order() {
    // 刻みを半分にすると、t = 20 でのずれは 1/4
    let end = |h: &str, name: &str| {
        let s = sheet(&["q'=p,p'=-q,q(0)=1,p(0)=0,0<=t<=20"], &[("leapfrog", "true"), ("midpoint", "true"), ("h", h)]).scene(0);
        let l = s.lines.iter().find(|l| l.name == name).unwrap();
        let p = &l.points[l.points.len() - 3..];
        (p[0] - 20f64.cos()).hypot(p[1] + 20f64.sin())
    };
    for name in ["リープフロッグ", "陰的中点"] {
        let r = end("0.05", name) / end("0.025", name);
        assert!((3.9..4.1).contains(&r), "{name}: {r}");
    }
}

#[test]
fn stiff_steps_are_solved() {
    // S′ = −1000 S を h = 0.1 で: 陰的中点の 1 歩は (1 − 50)/(1 + 50) 倍
    let s = sheet(&["S'=-1000S,S(0)=1,0<=t<=1"], &[("midpoint", "true"), ("h", "0.1")]).scene(0);
    let l = s.lines.iter().find(|l| l.name == "陰的中点").unwrap();
    for (k, p) in l.points.chunks_exact(3).enumerate() {
        near(p[1], (-49.0f64 / 51.0).powi(k as i32), 1e-9);
    }
    // 分かれない系では、リープフロッグが保つとは言わない
    let s = sheet(&["S'=-S I,I'=S I-I"], &[("leapfrog", "true")]).scene(0);
    says(&s, "期待できません");
}

#[test]
fn a_whole_turn_comes_back() {
    // 一周 2π で、領域の形も元に戻る
    let to = TAU.to_string();
    let s = draw(&carry("(-y,x)", ["2", "1", "0.5"], &to), 0);
    let (a, b) = (line(&s, EDGE, 0), line(&s, EDGE, times(&s).len() - 1));
    a.iter().zip(&b).for_each(|(p, q)| near((p[0] - q[0]).hypot(p[1] - q[1]), 0.0, 1e-8));
}

#[test]
fn the_fill_covers_the_same_area() {
    // 塗りの三角形の面積の和は、どのコマでも面積のグラフと合う（渦に巻いた形・穴のある輪）
    let ring = "B=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
    let some = [carry("(y,- sin x)", ["1", "0", "0.8"], "15"), sheet(&["(-y,x)", ring], &[("flowset", "B"), ("flowto", "2")])];
    for s in some.map(|s| draw(&s, 0)) {
        let f = s.frames.as_ref().unwrap();
        let t = f.tracks.iter().find(|t| matches!(t.target, Target::Fills(_))).unwrap();
        let n = t.data.len() / f.times.len();
        for (k, want) in areas(&s).into_iter().enumerate().step_by(20) {
            let sum: f64 = t.data[k * n..(k + 1) * n].chunks_exact(9).map(|t| 0.5 * ((t[3] - t[0]) * (t[7] - t[1]) - (t[4] - t[1]) * (t[6] - t[0])).abs()).sum();
            near(sum / want, 1.0, 0.01);
        }
    }
}

#[test]
fn a_point_inside_can_stop_first() {
    // 原点へ吸い込む場 −(x, y)/(x² + y²) は r² = r₀² − 2t。縁は t = 0.45 ごろまで持つが、中の点はもっと早く原点に着く
    let s = draw(&carry("(-((x)/(x^(2)+y^(2))),-((y)/(x^(2)+y^(2))))", ["0.05", "0", "1"], "1"), 0);
    says(&s, "領域の中の 1 点が t = 0.00125");
    assert!(areas(&s)[1..].iter().all(|a| a.is_nan()));
}
