//! 写した先とゆがみ（文書 25 の FV14b）: 点・面積の倍率・楕円・格子・図形・回った回数

use graph_core::scene::Scene;
use graph_core::{definitions, view_answer, view_settings};

const BOX: &str = "-3,3,-3,3";

/// 行の並び（計算エンジンの文）の 1 行目を写像として頼む。スライダーは (名前, 値)
fn ask(rows: &[&str], sliders: &[(&str, f64)], args: &str) -> Result<graph_core::views::Answer, String> {
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    view_answer("imagepane", args, rows[0], &names.join(","), &values)
}

/// 点を写した [u, v, 倍率, 長い軸, 短い軸]
fn at(rows: &[&str], sliders: &[(&str, f64)], x: f64, y: f64) -> [f64; 5] {
    let a = ask(rows, sliders, &format!("points;{x},{y}")).unwrap_or_else(|e| panic!("{}: {e}", rows[0]));
    let body = a.head.trim_start_matches("{\"ok\":[[").trim_end_matches("]]}").to_string();
    let v: Vec<f64> = body.split(',').map(|s| s.parse().unwrap_or(f64::NAN)).collect();
    v.try_into().unwrap_or_else(|_| panic!("{}: {}", rows[0], a.head))
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn is(rows: &[&str], sliders: &[(&str, f64)], p: (f64, f64), want: [f64; 3]) {
    let got = at(rows, sliders, p.0, p.1);
    for k in 0..3 {
        assert!(close(got[k], want[k], 1e-9), "{} の {p:?}: {got:?}（{want:?} のはず）", rows[0]);
    }
}

#[test]
fn maps_are_read_from_every_way_of_writing() {
    // z² = (x² − y², 2xy)。倍率 4(x² + y²)
    let want = [-3.0, 4.0, 20.0];
    for row in ["f(z)=z^(2)", "@conformal(z^(2))", "F(x,y)=(x^(2)-y^(2),2x y)", "F(x,y)=⟦x^(2)-y^(2);2x y⟧", "{mapping}((x,y),(x^(2)-y^(2),2x y))", "{mapping}((u,v),(u^(2)-v^(2),2u v))", "g(w)=w^(2)", "{mapping}((x,y),(x+i y)^(2))", "F(x,y)=(x+i y)^(2)", "F(s,q)=(s^(2)-q^(2),2s q)"] {
        is(&[row], &[], (1.0, 2.0), want);
    }
    is(&["@linear(⟦1,2;0,1⟧)"], &[], (1.0, 2.0), [5.0, 2.0, 1.0]);
    is(&["@linear(A)", "A=⟦0,a;1,0⟧"], &[("a", 3.0)], (1.0, 2.0), [6.0, 1.0, -3.0]);
    is(&["@arrow f= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+y∧v=x y)⦄"], &[], (1.0, 2.0), [3.0, 2.0, -1.0]);
}

#[test]
fn definitions_and_sliders_are_used() {
    is(&["F(x,y)=(p(x),a y)", "p(s)=s^(3)"], &[("a", 2.0)], (2.0, 1.5), [8.0, 3.0, 24.0]);
    is(&["f(z)=g(z)", "g(z)=(2+3i) z"], &[], (1.0, 1.0), [-1.0, 5.0, 13.0]);
    // 引数と同じ名前のスライダーがあっても、引数が勝つ
    is(&["F(r,q)=(r cos(q),r sin(q))"], &[("r", 9.0), ("q", 4.0)], (2.0, 0.0), [2.0, 0.0, 2.0]);
    is(&["{mapping}((u,v),(u+v,k v))"], &[("u", 9.0), ("k", 5.0)], (1.0, 2.0), [3.0, 10.0, 5.0]);
    // 平行移動だけの写像・別の写像の合成
    is(&["F(x,y)=(x,y)+(1,2)"], &[], (3.0, 4.0), [4.0, 6.0, 1.0]);
    is(&["h(z)=f(f(z))", "f(z)=z^(2)"], &[], (1.0, 1.0), [-4.0, 0.0, 128.0]);
}

/// 極座標の面積の倍率は r（6 桁より確か）
#[test]
fn polar_coordinates_stretch_area_by_the_radius() {
    for (r, q) in [(0.5, 0.3), (1.0, 2.0), (2.75, -1.2), (12.5, 5.0), (1e-3, 1.0)] {
        let got = at(&["P(r, theta )=(r cos theta ,r sin theta )"], &[], r, q);
        assert!((got[2] - r).abs() <= 1e-9 * r, "r = {r}: {got:?}");
        assert!(close(got[3], r.max(1.0), 1e-9) && close(got[4], r.min(1.0), 1e-9), "{got:?}");
    }
}

#[test]
fn orientation_is_told_by_the_sign() {
    assert!(close(at(&["f(z)=conj(z)"], &[], 0.4, 0.7)[2], -1.0, 1e-9));
    assert!(close(at(&["f(z)=conj(z)^(2)"], &[], 1.0, 2.0)[2], -20.0, 1e-9));
    assert!(close(at(&["f(z)=exp(z)"], &[], 1.0, 2.0)[2], (2.0f64).exp(), 1e-9));
    // 折り返し (|x|, y): 左は裏返り、右は保つ
    assert!(close(at(&["F(x,y)=(abs(x),y)"], &[], -1.0, 0.0)[2], -1.0, 1e-9));
    assert!(close(at(&["F(x,y)=(abs(x),y)"], &[], 1.0, 0.0)[2], 1.0, 1e-9));
    // 等角写像の円は円のまま、ずらしは面積 1 のまま黄金比で伸びる
    let g = at(&["f(z)=(1)/(z)"], &[], 0.0, 2.0);
    assert!(close(g[3], 0.25, 1e-9) && close(g[4], 0.25, 1e-9), "{g:?}");
    let s = at(&["@linear(⟦1,1;0,1⟧)"], &[], 0.0, 0.0);
    let golden = (1.0 + 5f64.sqrt()) / 2.0;
    assert!(close(s[3], golden, 1e-9) && close(s[4], 1.0 / golden, 1e-9), "{s:?}");
}

#[test]
fn rows_that_are_not_maps_say_so() {
    for row in ["f(x)=x^(2)", "F(x,y)=x^(2)+y^(2)", "F(x,y)=(x,y,x y)", "c(t)=(cos(t),sin(t))", "y=x^(2)", "@linear(⟦1,0,0;0,1,0;0,0,1⟧)", "F(x,y,z)=(x,y)"] {
        assert!(ask(&[row], &[], "points;0,0").is_err(), "{row}");
    }
    assert_eq!(ask(&["f(z)=(1)/(z)"], &[], "points;0,0;").unwrap().head, "{\"ok\":[null]}");
}

/// 絵の見出しから、名前の欄の数を拾う（テスト用の粗い読み方）
fn layers(head: &str, kind: &str) -> usize {
    let from = head.find(&format!("\"{kind}\":[")).unwrap() + kind.len() + 4;
    let mut depth = 0;
    let mut count = 0;
    for c in head[from..].chars() {
        match c {
            '{' | '[' => {
                if depth == 0 && c == '{' {
                    count += 1;
                }
                depth += 1;
            }
            ']' if depth == 0 => break,
            '}' | ']' => depth -= 1,
            _ => {}
        }
    }
    count
}

fn note(head: &str) -> String {
    let from = head.find("\"notes\":[").unwrap() + 9;
    let to = head[from..].find(']').unwrap() + from;
    head[from..to].trim_matches('"').into()
}

fn finite(data: &[f32]) -> Vec<[f32; 2]> {
    data.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect()
}

#[test]
fn the_grid_goes_to_the_right_curves() {
    // z² の格子: 横の線 y = c は、放物線 u = v²/(4c²) − c²（c = 0 は半直線 u ≥ 0, v = 0）
    let a = ask(&["f(z)=z^(2)"], &[], &format!("grid;{BOX};-9,9,-9,9;2;0;0")).unwrap();
    assert_eq!(layers(&a.head, "lines"), 4);
    let pts = finite(&a.data);
    assert!(pts.len() > 500);
    for [u, v] in pts {
        let (u, v) = (f64::from(u), f64::from(v));
        let r = u.hypot(v);
        // z = ±√w の実部か虚部が整数
        let (x, y) = (((r + u) / 2.0).max(0.0).sqrt(), ((r - u) / 2.0).max(0.0).sqrt());
        let off = |t: f64| (t - t.round()).abs();
        assert!(off(x).min(off(y)) < 2e-3, "({u}, {v})");
    }
    // 極座標: 横の線（θ 一定）は原点からの線、縦の線（r 一定）は円
    let a = ask(&["P(r,q)=(r cos(q),r sin(q))"], &[], &format!("grid;{BOX};{BOX};1;1;1")).unwrap();
    // 向きを保つ所と裏返る所は別の層
    assert_eq!(layers(&a.head, "fills"), 2);
    assert!(note(&a.head).contains("向きを保つ所と、裏返る所"), "{}", note(&a.head));
}

#[test]
fn the_colours_say_where_it_turns_over() {
    let told = |row: &str| note(&ask(&[row], &[], &format!("grid;{BOX};-20,20,-20,20;1;1;0")).unwrap().head);
    assert!(told("f(z)=conj(z)").ends_with("裏返します"));
    let t = told("f(z)=z^(2)");
    assert!(t.contains("0〜72") && t.ends_with("向きを保ちます"), "{t}");
    assert!(told("F(x,y)=(x,x)").ends_with("0 になります"));
}

fn figure(rows: &[&str], ranges: &str, source: &str) -> Result<graph_core::views::Answer, String> {
    ask(rows, &[], &format!("figure;{BOX};{BOX}\n{ranges}\n{source}"))
}

#[test]
fn figures_are_carried_over() {
    let map = "F(x,y)=(2x,y+1)";
    // 円 → 楕円 (u/2)² + (v − 1)² = 1。陰関数・媒介変数・名前の付いた曲線のどれでも
    for (rows, source) in [(vec![map], "x^(2)+y^(2)=1"), (vec![map], "(cos(t),sin(t))"), (vec![map, "c(t)=(cos(t),sin(t))"], "c(t)=(cos(t),sin(t))"), (vec![map, "S=⦃(x,y)∣x^(2)+y^(2)=1⦄"], "S")] {
        let a = figure(&rows, "t=0,2pi", source).unwrap_or_else(|e| panic!("{source}: {e}"));
        let pts = finite(&a.data);
        assert!(pts.len() > 60, "{source}: {}", pts.len());
        for [u, v] in pts {
            let r = f64::from(u / 2.0).hypot(f64::from(v) - 1.0);
            assert!((r - 1.0).abs() < 2e-3, "{source}: ({u}, {v})");
        }
    }
    // 領域は塗りと縁。面積は 2 倍
    let a = figure(&[map], "", "x^(2)+y^(2)<=1").unwrap();
    assert_eq!(layers(&a.head, "fills"), 1);
    // グラフ・点・点の並び
    let a = figure(&[map], "", "y=x^(2)").unwrap();
    assert!(finite(&a.data).iter().all(|[u, v]| (v - 1.0 - (u / 2.0).powi(2)).abs() < 2e-2));
    assert_eq!(finite(&figure(&[map], "", "(1,2)").unwrap().data), [[2.0, 3.0]]);
    assert_eq!(finite(&figure(&[map], "", "[(1,2),(0,0)]").unwrap().data).len(), 2);
    // 平面を覆う行・場は写さない
    assert!(figure(&[map], "", "z=x y").is_err());
    assert!(figure(&[map], "", "(-y,x)").is_err());
}

#[test]
fn breaks_are_kept_apart() {
    // √z は負の実軸で上下に跳ぶ: 円の写した先は右の半円で、弦でつながない
    let a = figure(&["f(z)=sqrt(z)"], "t=0,2pi", "(cos(t),sin(t))").unwrap();
    let pts = finite(&a.data);
    assert!(pts.iter().all(|[u, v]| (u.hypot(*v) - 1.0).abs() < 1e-3 && *u > -1e-3));
    let flat: Vec<&[f32]> = a.data.chunks_exact(3).collect();
    for w in flat.windows(2).filter(|w| w[0][0].is_finite() && w[1][0].is_finite()) {
        assert!((w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1]) < 0.5, "{w:?}");
    }
    // 1/z は 0 のそばで無限遠へ。小窓から遠い点は出さない
    let a = figure(&["f(z)=(1)/(z)"], "", "y=0").unwrap();
    assert!(finite(&a.data).iter().all(|p| p[0].abs() < 1e4 && p[1].abs() < 1e-6));
}

fn turns(row: &str, ranges: &str, curve: &str, about: &str) -> String {
    let a = ask(&[row], &[], &format!("turns;{BOX};{BOX};{about}\n{ranges}\n{curve}")).unwrap_or_else(|e| panic!("{row} {curve}: {e}"));
    note(&a.head)
}

#[test]
fn turns_are_counted() {
    let circle = "(cos(t),sin(t))";
    let once = "t=0,2pi";
    let count = |row: &str, ranges: &str, curve: &str, about: &str, n: &str| {
        let got = turns(row, ranges, curve, about);
        assert!(got.contains(&format!("回った回数 {n}（")), "{row}・{curve}・{about}: {got}");
    };
    count("f(z)=z^(2)", once, circle, "0,0", "2");
    count("f(z)=(1)/(z)", once, circle, "0,0", "−1");
    count("f(z)=z^(7)", once, circle, "0,0", "7");
    count("f(z)=conj(z)", once, circle, "0,0", "−1");
    count("f(z)=z^(2)", "t=0,4pi", circle, "0,0", "4");
    // 陰関数の円は反時計回りにそろえる
    count("f(z)=z^(2)", "", "x^(2)+y^(2)=1", "0,0", "2");
    count("f(z)=(1)/(z)", "", "x^(2)+y^(2)=4", "0,0", "−1");
    // 領域は縁で数える
    count("f(z)=z^(3)", "", "x^(2)+y^(2)<=4", "0,0", "3");
    // 点を選ぶ: z² = 1/4 の根 ±1/2 は中、z² = 4 の根は外
    count("f(z)=z^(2)", once, circle, "0.25,0", "2");
    count("f(z)=z^(2)", once, circle, "4,0", "0");
    // 根の数 − 極の数: (z − 1/2)/(z² + 1/4) は 1 − 2
    count("f(z)=(z-0.5)/(z^(2)+0.25)", once, circle, "0,0", "−1");
    count("F(x,y)=(-x,y)", once, circle, "0,0", "−1");
    count("@linear(⟦1,2;0,1⟧)", once, circle, "0,0", "1");
}

#[test]
fn turns_are_not_told_when_unsure() {
    let circle = "(cos(t),sin(t))";
    let once = "t=0,2pi";
    for (row, ranges, curve, about) in [
        ("f(z)=z-1", once, circle, "0,0"),
        // 2 次で触れる（向きは続いて見える）・標本の点でない所を通る
        ("f(z)=(z-1)^(2)", once, circle, "0,0"),
        ("f(z)=(z-exp(i))^(2)", once, circle, "0,0"),
        ("f(z)=z-exp(i)", once, circle, "0,0"),
        ("f(z)=z^(2)", "", "x^(2)+y^(2)=1", "1,0"),
        ("f(z)=0z", once, circle, "0,0"),
    ] {
        let got = turns(row, ranges, curve, about);
        assert!(got.contains("通るか、すぐそば"), "{row}・{curve}: {got}");
    }
    assert!(turns("f(z)=sqrt(z)", once, circle, "0,0").contains("跳ぶ") || turns("f(z)=sqrt(z)", once, circle, "0,0").contains("閉じていない"));
    assert!(turns("f(z)=z", "t=0,pi", circle, "0,0").contains("向きの変わりは 0.5 周"));
    assert!(turns("f(z)=(1)/(z-1)", once, circle, "0,0").contains("値が無い"));
    // 曲線の無い行
    assert!(ask(&["f(z)=z"], &[], &format!("turns;{BOX};{BOX};0,0\n\n(1,2)")).is_err());
}

#[test]
fn the_plain_row_has_a_button() {
    let look = |src: &str| {
        let params = Default::default();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(src, &params));
        graph_core::views::look(src, &params, &graph_core::equation::Space::standard(), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], true, "")
    };
    let l = look("{mapping}((x,y),(x+y,x y))").unwrap();
    let graph_core::equation::Plot::Scene(s) = l.plot else { panic!("絵でない") };
    let s: Scene = *s;
    assert_eq!((s.feature, s.kind.as_str(), s.actions.len()), ("imagepane", "写像 (x, y) ↦ F(x, y)", 1));
    assert!(look("{mapping}((x,y),(x+y,x y,1))").is_err());
}

/// 陰関数の閉曲線は、格子の点をちょうど通っても（よくある範囲 −10〜10 で整数の円など）閉じた 1 本になる
#[test]
fn implicit_loops_close_on_every_grid() {
    for c in ["(x-1)^(2)+y^(2)=4", "x^(2)+y^(2)=1", "(x-1)^(2)+(y-1)^(2)=4", "(x-2)^(2)+y^(2)=9", "(x-0.3)^(2)+y^(2)=4", "x^(2)+4y^(2)=4", "(x-3)^(2)+y^(2)=25", "abs(x)+abs(y)=2"] {
        for b in ["-10,10,-10,10", "-10.4,10.4,-10.3,10.3", "-16.2,16.2,-10,10"] {
            for (map, n) in [("F(x,y)=(x,y)", "1"), ("F(x,y)=(abs(x)+1,y)", "0")] {
                let a = ask(&[map], &[], &format!("turns;{b};{b};0.1,0.2\n\n{c}")).unwrap_or_else(|e| panic!("{map} {c}: {e}"));
                let got = note(&a.head);
                assert!(got.contains(&format!("回った回数 {n}（")), "{map}・{c}・{b}: {got}");
            }
        }
    }
}
