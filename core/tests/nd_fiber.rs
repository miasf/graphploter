//! 4 次元以上の空間から見た図の 1 点に重なっている元の点（`core/src/nd_fiber.rs`）。期待値は手計算

use graph_core::equation::{rot_dims, set_world, Space, World};
use graph_core::eval::Params;
use graph_core::nd_fiber::{asked_id, fiber, in_front, origins, values, How, Origins};
use graph_core::pick::Setting;
use std::f64::consts::{PI, TAU};

type Turn = ((usize, usize), f64);

/// n 次の回転（組ごとの角度を順に）
fn turn(n: usize, turns: &[Turn]) -> Vec<Vec<f64>> {
    let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
    for &((i, j), deg) in turns {
        let (s, c) = deg.to_radians().sin_cos();
        let (a, b) = (m[i].clone(), m[j].clone());
        for k in 0..n {
            m[i][k] = c * a[k] - s * b[k];
            m[j][k] = s * a[k] + c * b[k];
        }
    }
    m
}

struct Look {
    space: Space,
    world: World,
    params: Vec<(&'static str, f64)>,
    range: (f64, f64),
}

fn look(dims: usize, dist: f64) -> Look {
    Look {
        space: Space::basic(dims, [0, 1, 2], vec![0.0; dims]),
        world: World { turn: turn(rot_dims(dims), &[]), depth: 3, dist, ..Default::default() },
        params: Vec::new(),
        range: (0.0, TAU),
    }
}

impl Look {
    fn slice(mut self, k: usize, v: f64) -> Look {
        self.space.slice[k] = v;
        self
    }
    fn row(mut self, turns: &[Turn], center: &[f64]) -> Look {
        let n = rot_dims(self.space.dims);
        let mut k = 0;
        for i in 0..n {
            for j in i + 1..n {
                self.space.rotation[k] = turns.iter().find(|t| t.0 == (i, j)).map_or(0.0, |t| t.1.to_radians());
                k += 1;
            }
        }
        self.space.center[..center.len()].copy_from_slice(center);
        self
    }
    fn world(mut self, turns: &[Turn]) -> Look {
        self.world.turn = turn(self.world.turn.len(), turns);
        self
    }
    fn with<R>(&self, f: impl FnOnce(&Setting) -> R) -> R {
        let params: Params = self.params.iter().map(|(n, v)| (n.to_string(), (*v).into())).collect();
        set_world(Some(self.world.clone()));
        let range = |_: &str| self.range;
        let s = Setting { params: &params, space: &self.space, view: self.space.view(0.0), flat: false, size: 10.0, range: &range };
        let out = f(&s);
        set_world(None);
        out
    }
    fn ask(&self, src: &str, y: [f64; 3]) -> Result<Origins, String> {
        self.with(|s| {
            let got = origins(src, s, y, 0.03);
            // どの答えも、写すと押した画面の点に戻る
            if let Ok(o) = &got {
                for f in &o.found {
                    let to = s.show(&f.p);
                    assert!((0..3).all(|k| (to[k] - o.y[k]).abs() < 1e-6), "{src}: {:?} → {to:?} ≠ {:?}", f.p, o.y);
                }
            }
            got
        })
    }
    fn get(&self, src: &str, y: [f64; 3]) -> Origins {
        self.ask(src, y).unwrap_or_else(|e| panic!("{src}: {e}"))
    }
}

/// 元の点の並びが want（順も）
fn points(o: &Origins, want: &[&[f64]]) {
    assert_eq!(o.found.len(), want.len(), "{:?}", o.found);
    for (f, w) in o.found.iter().zip(want) {
        assert!(f.p.iter().zip(*w).all(|(a, b)| (a - b).abs() < 1e-6), "{:?} ≠ {w:?}", f.p);
    }
}

const SPHERE: &str = "x^2+y^2+z^2+w^2=1";

// ---- 元の点の全体（直線・平面） ----

#[test]
fn the_fiber_of_an_orthogonal_view_is_a_line_along_w() {
    look(4, 0.0).with(|s| {
        let f = fiber(&s.view, 4, &[0, 1, 2], [0.1, 0.2, 0.3], 1e-9).unwrap();
        assert_eq!((f.base, f.dirs, f.free), (vec![0.1, 0.2, 0.3, 0.0], vec![vec![0.0, 0.0, 0.0, 1.0]], vec![3]));
    });
}

/// 透視: (x, y, z) = y (1 − w/D)。y = (1, 0, −2)、D = 4、w = 2 なら (0.5, 0, −1, 2)
#[test]
fn the_fiber_of_a_perspective_view_goes_through_the_eye() {
    look(4, 4.0).with(|s| {
        let f = fiber(&s.view, 4, &[0, 1, 2], [1.0, 0.0, -2.0], 1e-9).unwrap();
        let near = |a: Vec<f64>, b: [f64; 4]| assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12), "{a:?} ≠ {b:?}");
        near(f.at(&[2.0]), [0.5, 0.0, -1.0, 2.0]);
        // 視点 w = 4 には全部の直線が集まる。その手前だけが図に出る
        near(f.at(&[4.0]), [0.0, 0.0, 0.0, 4.0]);
        assert!(in_front(&s.view, &f.at(&[3.7])) && !in_front(&s.view, &f.at(&[3.9])) && !in_front(&s.view, &f.at(&[5.0])));
    });
}

/// 世界を xw で 90° 回すと、画面の横 = −w、奥行き = x: 元の点は x に沿った直線
#[test]
fn the_fiber_turns_back_with_the_world() {
    look(4, 0.0).world(&[((0, 3), 90.0)]).with(|s| {
        let f = fiber(&s.view, 4, &[0, 1, 2], [0.5, 0.2, 0.0], 1e-9).unwrap();
        assert_eq!(f.free, vec![0]);
        assert!(f.at(&[0.7]).iter().zip([0.7, 0.2, 0.0, -0.5]).all(|(a, b)| (a - b).abs() < 1e-12));
    });
}

/// 5 次元では平面、3 次元の行なら 1 点。真横から見た 3 次元の行では、平面 x = 0 の外にはどの点も写らない
#[test]
fn the_dimension_of_the_fiber() {
    look(5, 4.0).with(|s| assert_eq!(fiber(&s.view, 5, &[0, 1, 2], [0.1; 3], 1e-9).unwrap().free, vec![3, 4]));
    look(3, 4.0).with(|s| assert_eq!(fiber(&s.view, 3, &[0, 1, 2], [0.1; 3], 1e-9).unwrap().dirs.len(), 0));
    look(3, 0.0).world(&[((0, 3), 90.0)]).with(|s| {
        assert!(fiber(&s.view, 3, &[0, 1, 2], [0.5, 0.0, 0.0], 1e-6).is_none());
        assert_eq!(fiber(&s.view, 3, &[0, 1, 2], [0.0, 0.3, 0.0], 1e-6).unwrap().free, vec![0]);
    });
}

// ---- 等式 ----

/// 断面 w = 0.6 の球面（半径 0.8）を押すと、向こう側の w = −0.6 も同じ所に見える
#[test]
fn two_points_of_the_sphere() {
    let o = look(4, 0.0).slice(3, 0.6).get(SPHERE, [0.8, 0.0, 0.0]);
    assert_eq!(o.how, How::Roots);
    points(&o, &[&[0.8, 0.0, 0.0, 0.6], &[0.8, 0.0, 0.0, -0.6]]);
}

/// 描いた三角形の上の点（少し内側）を押しても、式の上へ寄せてから答える
#[test]
fn a_pressed_point_is_pulled_onto_the_figure() {
    let o = look(4, 0.0).slice(3, 0.6).get(SPHERE, [0.79, 0.0, 0.0]);
    points(&o, &[&[0.8, 0.0, 0.0, 0.6], &[0.8, 0.0, 0.0, -0.6]]);
    // 遠すぎる点は、この図形の点ではない
    assert!(look(4, 0.0).slice(3, 0.6).ask(SPHERE, [0.5, 0.0, 0.0]).is_err());
}

/// |y| = 1 は 1 点（触れるだけ）
#[test]
fn the_rim_of_the_sphere_is_one_point() {
    for y in [[1.0, 0.0, 0.0], [0.6, 0.0, 0.8], [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0], [0.9999, 0.0, 0.0]] {
        let o = look(4, 0.0).get(SPHERE, y);
        assert_eq!(o.found.len(), 1, "{:?}", o.found);
        assert!(o.found[0].touch && o.found[0].p[3].abs() < 1e-6);
    }
}

/// 透視の球面の輪郭の半径は 1/√(1 − 1/D²)。D = 1.25 なら 5/3 で、触れる点は w = 1/D = 0.8、x = 0.6
#[test]
fn the_rim_grows_in_perspective() {
    let at = |w: f64| look(4, 1.25).slice(3, w);
    points(&at(0.8).get(SPHERE, [5.0 / 3.0, 0.0, 0.0]), &[&[0.6, 0.0, 0.0, 0.8]]);
    // 半径 1 の所（w = 0 の断面）は、もう輪郭ではない: 1 − w² = (1 − 0.8 w)² から w = 0 と 1.6/1.64
    let w = 1.6 / 1.64;
    points(&at(0.0).get(SPHERE, [1.0, 0.0, 0.0]), &[&[1.0 - 0.8 * w, 0.0, 0.0, w], &[1.0, 0.0, 0.0, 0.0]]);
}

/// 視点の後ろの根は入れない: 64x² = (w − 8)² の x = 1 − w/4（D = 4）は w = 0 と w = 16/3 で、後ろの 16/3 は図に出ない
#[test]
fn points_behind_the_eye_are_left_out() {
    points(&look(4, 4.0).get("64x^2=(w-8)^2", [1.0, 0.3, 0.0]), &[&[1.0, 0.3, 0.0, 0.0]]);
}

/// 多項式の全部の根: (w² − 1)(w² − 4) = x は x = 0 で w = ±1, ±2
#[test]
fn every_root_of_a_polynomial() {
    points(
        &look(4, 0.0).slice(3, 1.0).get("(w^2-1)*(w^2-4)=x", [0.0, 0.5, -0.5]),
        &[&[0.0, 0.5, -0.5, 2.0], &[0.0, 0.5, -0.5, 1.0], &[0.0, 0.5, -0.5, -1.0], &[0.0, 0.5, -0.5, -2.0]],
    );
    // 陽関数 z = x w: x = 2, z = 1 なら w は 0.5 だけ
    points(&look(4, 0.0).slice(3, 0.5).get("z=x*w", [2.0, 0.0, 1.0]), &[&[2.0, 0.0, 1.0, 0.5]]);
}

/// 隠れた座標を使わない式は、w のどの値でも図形の中
#[test]
fn a_cylinder_holds_the_whole_line() {
    let o = look(4, 0.0).get("x^2+y^2+z^2=1", [0.0, 0.0, 1.0]);
    assert!(o.how == How::Whole && o.found.is_empty());
    // 同じ式を 3 次元の空間の行として 4 次元から見るなら、元の点は 1 つ
    let o = look(3, 0.0).get("x^2+y^2+z^2=1", [0.0, 0.0, 1.0]);
    assert_eq!(o.how, How::Single);
    points(&o, &[&[0.0, 0.0, 1.0]]);
}

/// 多項式でなければ、画面側が値を聞いて探す
#[test]
fn other_equations_are_searched_by_value() {
    let o = look(4, 0.0).get("z=cos(w)", [0.2, 0.0, 1.0]);
    assert!(o.how == How::Search { op: "=" } && o.found.is_empty());
    let v = values(asked_id(), &[0.0, PI, TAU]);
    assert!(v[0].abs() < 1e-12 && (v[1] - 2.0).abs() < 1e-12 && v[2].abs() < 1e-12, "{v:?}");
    // 古い番号には答えない
    assert!(values(asked_id().wrapping_sub(1), &[0.0]).is_empty());
}

/// 5 次元の球面の内側の点の上は円 w² + w₂² = 1 − |y|²: 値で確かめる
#[test]
fn a_circle_over_the_five_dimensional_sphere() {
    let o = look(5, 0.0).slice(3, 0.6).get("x^2+y^2+z^2+w^2+w_2^2=1", [0.8, 0.0, 0.0]);
    assert_eq!((o.how, o.fiber.free), (How::Search { op: "=" }, vec![3, 4]));
    let ts: Vec<f64> = (0..12).flat_map(|k| [0.6 * (k as f64).cos(), 0.6 * (k as f64).sin()]).collect();
    assert!(values(asked_id(), &ts).iter().all(|v| v.abs() < 1e-12));
    assert!((values(asked_id(), &[0.0, 0.0])[0] + 0.36).abs() < 1e-12);
}

/// 不等式の領域: 境目を押しても、中の値が負になる。スライダーを使う式も
#[test]
fn a_ball_is_searched_as_a_region() {
    let mut l = look(4, 0.0).slice(3, 0.6);
    l.params = vec![("a", 1.0)];
    for (src, op) in [("x^2+y^2+z^2+w^2<=1", "≤"), ("x^2+y^2+z^2+w^2<a", "<")] {
        let o = l.get(src, [0.8, 0.0, 0.0]);
        assert_eq!(o.how, How::Search { op }, "{src}");
        let v = values(asked_id(), &[0.0, 0.6, 1.0]);
        assert!((v[0] + 0.36).abs() < 1e-9 && v[1].abs() < 1e-9 && (v[2] - 0.64).abs() < 1e-9, "{src}: {v:?}");
    }
}

/// 等式を不等式で切る: x + w ≥ 1 は w = 0.6 だけ
#[test]
fn a_cut_sphere_keeps_one_side() {
    let l = look(4, 0.0).slice(3, 0.6);
    points(&l.get("x^2+y^2+z^2+w^2=1, x+w>=1", [0.8, 0.0, 0.0]), &[&[0.8, 0.0, 0.0, 0.6]]);
    // 隠れた座標だけの条件は図の式に残らないので、条件を落として 2 点と答えてはいけない
    for src in ["x^2+y^2+z^2+w^2=1, w>=0", "x^2+y^2+z^2+w^2<=1, w>=0"] {
        assert!(l.ask(src, [0.8, 0.0, 0.0]).is_err(), "{src}");
    }
}

/// リストの行は、どの要素の図形も合わせて
#[test]
fn a_list_counts_every_member() {
    points(
        &look(4, 0.0).get("x^2+y^2+z^2+w^2=[1,4]", [1.0, 0.0, 0.0]),
        &[&[1.0, 0.0, 0.0, 3f64.sqrt()], &[1.0, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, -(3f64.sqrt())]],
    );
}

/// 画面の 3 本が y, z, w のとき、隠れた座標は x
#[test]
fn other_axes_on_the_screen() {
    let mut l = look(4, 0.0);
    l.space = Space::basic(4, [1, 2, 3], vec![0.6, 0.0, 0.0, 0.0]);
    l.world.depth = 0;
    points(&l.get("x^2+4y^2+9z^2+w^2=1", [0.4, 0.0, 0.0]), &[&[0.6, 0.4, 0.0, 0.0], &[-0.6, 0.4, 0.0, 0.0]]);
}

/// 行の回転の中心がずれた場合: 中心 (1, 0, 0, 0)・xw 90° で、断面の座標は w' = x − 1、x' = 1 − w。
/// 球面の断面 w' = −0.4 は x = 0.6 で、画面の (1.8, 0, 0) は w = −0.8。直線は x に沿うので、もう 1 つは x = −0.6
#[test]
fn a_row_turned_about_another_centre() {
    let l = look(4, 0.0).slice(3, -0.4).row(&[((0, 3), 90.0)], &[1.0]);
    let o = l.get(SPHERE, [1.8, 0.0, 0.0]);
    points(&o, &[&[0.6, 0.0, 0.0, -0.8], &[-0.6, 0.0, 0.0, -0.8]]);
}

/// 世界を回しても、答えは写すと同じ点に戻り、球面の上にある（ask の中と、ここで確かめる）
#[test]
fn a_turned_world_with_perspective() {
    let l = look(4, 6.25).slice(3, 0.6).world(&[((0, 3), 30.0), ((1, 2), 20.0), ((2, 3), -50.0)]);
    let y = l.with(|s| s.show(&[0.48, 0.0, 0.64, 0.6]));
    let o = l.get(SPHERE, y);
    assert_eq!(o.found.len(), 2);
    assert!(o.found.iter().all(|f| (f.p.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9));
    assert!(o.found.iter().any(|f| (f.p[0] - 0.48).abs() + (f.p[2] - 0.64).abs() + (f.p[3] - 0.6).abs() < 1e-6));
}

/// 断面を真横から見る（世界の xw 90°: 横 = −w なので、w = 0 の断面は平面 x = 0）: 元の点は x に沿って ±0.6
#[test]
fn a_section_seen_edge_on() {
    let l = look(4, 0.0).world(&[((0, 3), 90.0)]);
    points(&l.get(SPHERE, [0.0, 0.8, 0.0]), &[&[0.6, 0.8, 0.0, 0.0], &[-0.6, 0.8, 0.0, 0.0]]);
}

/// 箱の外の根は、印を付けて残す
#[test]
fn points_outside_the_box_are_marked() {
    let mut l = look(4, 0.0);
    l.world.range = vec![(-3.0, 3.0); 4];
    let o = l.get("w*(w-1)*(w-5)=z", [0.0, 0.0, 0.0]);
    points(&o, &[&[0.0, 0.0, 0.0, 5.0], &[0.0, 0.0, 0.0, 1.0], &[0.0; 4]]);
    assert_eq!(o.found.iter().map(|f| f.outside).collect::<Vec<_>>(), [true, false, false]);
}

// ---- 点・媒介変数 ----

#[test]
fn listed_points_are_compared_directly() {
    let o = look(4, 0.0).get("[(1,2,3,1),(1,2,3,-2),(1,2,2,0),(1,2,3,1)]", [1.0, 2.0, 3.0]);
    assert_eq!(o.how, How::Points);
    points(&o, &[&[1.0, 2.0, 3.0, 1.0], &[1.0, 2.0, 3.0, -2.0]]);
    // 透視では、同じ直線の上の点だけが重なる: (2, 0, 0, 0) と (1, 0, 0, 2)（D = 4）
    points(&look(4, 4.0).get("[(2,0,0,0),(1,0,0,2),(2,0,0,2)]", [2.0, 0.0, 0.0]), &[&[1.0, 0.0, 0.0, 2.0], &[2.0, 0.0, 0.0, 0.0]]);
    points(&look(4, 0.0).get("(1,2,3,4)", [1.0, 2.0, 3.0]), &[&[1.0, 2.0, 3.0, 4.0]]);
}

/// (cos t, sin t, 0, sin 2t) を w に沿って見ると円。0〜4π では、同じ点に t が 2 つずつ
#[test]
fn a_curve_passing_twice_is_one_point_with_two_values() {
    let mut l = look(4, 0.0);
    let (a, w) = (PI / 6.0, 3f64.sqrt() / 2.0);
    let y = [a.cos(), a.sin(), 0.0];
    let src = "(cos(t),sin(t),0,sin(2t))";
    let o = l.get(src, y);
    points(&o, &[&[y[0], y[1], 0.0, w]]);
    assert_eq!((o.names.clone(), o.found[0].vars.len()), (vec!["t".to_string()], 1));
    l.range = (0.0, 2.0 * TAU);
    let o = l.get(src, y);
    points(&o, &[&[y[0], y[1], 0.0, w]]);
    let t: Vec<f64> = o.found[0].vars.iter().map(|v| v[0]).collect();
    assert!(t.len() == 2 && (t[0] - a).abs() < 1e-6 && (t[1] - a - TAU).abs() < 1e-6, "{t:?}");
}

/// 違う点が重なる曲線: (cos t, 0, sin 2t, sin t) は t = π/2・3π/2 で画面の原点、w = 1・−1。
/// 交わりの少し横を押しても、交わりに寄せる
#[test]
fn a_crossing_only_on_the_screen() {
    for y in [[0.0; 3], [0.006, 0.0, -0.012]] {
        let o = look(4, 0.0).get("(cos(t),0,sin(2t),sin(t))", y);
        points(&o, &[&[0.0, 0.0, 0.0, 1.0], &[0.0, 0.0, 0.0, -1.0]]);
        assert!((o.found[0].vars[0][0] - PI / 2.0).abs() < 1e-6 && (o.found[1].vars[0][0] - 1.5 * PI).abs() < 1e-6);
    }
}

/// 平らなトーラス (cos u, sin u, cos v, sin v): v と −v が重なる。z = 1 の縁では 1 点（折り目）
#[test]
fn two_sheets_of_a_flat_torus() {
    let src = "(cos(u),sin(u),cos(v),sin(v))";
    let o = look(4, 0.0).get(src, [0.6, 0.8, 0.6]);
    points(&o, &[&[0.6, 0.8, 0.6, 0.8], &[0.6, 0.8, 0.6, -0.8]]);
    assert!(o.found.iter().all(|f| !f.touch && f.vars.len() == 1));
    let o = look(4, 0.0).get(src, [0.6, 0.8, 1.0]);
    assert!(o.found.len() == 1 && o.found[0].touch, "{:?}", o.found);
}

/// 媒介変数の範囲の外の値は数えない
#[test]
fn parameters_stay_in_their_range() {
    let mut l = look(4, 0.0);
    l.range = (0.0, PI);
    points(&l.get("(cos(u),sin(u),cos(v),sin(v))", [0.6, 0.8, 0.6]), &[&[0.6, 0.8, 0.6, 0.8]]);
}

/// 読めない図形は、「無い」と言わずに誤り
#[test]
fn what_cannot_be_read_is_not_answered() {
    for src in ["(t,u,v,t_1)", "x^2+y^2+z^2+w^2=1, x+y+z+w=1"] {
        assert!(look(4, 0.0).ask(src, [0.5, 0.0, 0.0]).is_err(), "{src}");
    }
    // 4 次元以上で見ていなければ使わない
    let params = Params::new();
    let space = Space::basic(4, [0, 1, 2], vec![0.0; 4]);
    let s = Setting { params: &params, space: &space, view: space.view(0.0), flat: false, size: 10.0, range: &|_| (0.0, TAU) };
    assert!(origins(SPHERE, &s, [1.0, 0.0, 0.0], 0.03).is_err());
}
