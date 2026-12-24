//! 微分形式の図（文書 39 の WF5）。文は `latexToText` の出力。値・本数・向き・寄与は手計算。
//! どの図も、名前・数・向きを変えた例と、図の出ない・符号の逆の例を対で置く。

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene, Target, Write, P3};
use view::{points, Sheet};

fn sheet(rows: &[&str], ps: &[(&str, f64)]) -> Sheet {
    let mut s = ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v));
    s.view = [-4.0, 4.0, -4.0, 4.0, -4.0, 4.0];
    s
}

fn over(rows: &[&str]) -> Scene {
    sheet(rows, &[]).over(rows.len() - 1)
}

fn scene(rows: &[&str], set: &[(&str, &str)]) -> Scene {
    set.iter().fold(sheet(rows, &[]), |s, (k, v)| s.set(k, v)).scene(rows.len() - 1)
}

fn texts(s: &Scene) -> Vec<String> {
    s.labels.iter().map(|l| l.text.clone()).collect()
}

fn has(s: &Scene, text: &str) {
    assert!(texts(s).iter().any(|t| t == text), "「{text}」が無い: {:?}", texts(s));
}

/// 名前の付いた線の層の、線の本数
fn runs(s: &Scene, name: &str) -> usize {
    let l = s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("層 {name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>()));
    points(l).split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).count()
}

const CROSSED: &str = "矢印が横切った線";

fn near(a: P3, b: P3) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

// ---- 1. 1 次の形式の平行線の束 ----

#[test]
fn lines_crossed_are_the_value() {
    // (前の行, 行, 値の札, 横切った本数)
    for (rows, text, count) in [
        // 2·1 + 1·1 = 3
        (vec!["{omega}=y dx+x dy", "{omega}_((1,2))((1,1))"], "+3 本", 3),
        // 逆向きの矢印は −3
        (vec!["{omega}=y dx+x dy", "{omega}_((1,2))((-1,-1))"], "−3 本", 3),
        // 2·3 = 6、名前を変えて
        (vec!["{alpha}=x dy", "{alpha}_((2,1))((0,3))"], "+6 本", 6),
        // 係数の符号を変えると負
        (vec!["{alpha}=-x dy", "{alpha}_((2,1))((0,3))"], "−6 本", 6),
        // 線に平行な矢印は 0 本
        (vec!["{omega}=x dy", "{omega}_((2,1))((3,0))"], "0 本", 0),
        // 2.5 は、2 本と半分
        (vec!["{omega}=x dy", "{omega}_((2.5,1))((0,1))"], "+5/2 本", 2),
    ] {
        let s = over(&rows);
        has(&s, text);
        assert_eq!(runs(&s, CROSSED), count, "{rows:?}");
        assert_eq!(points(&s.points[0]).len(), count, "{rows:?}: 横切った点");
        assert!(s.value_only && s.feature == "forms");
    }
}

#[test]
fn the_crossed_lines_have_the_value_of_the_form() {
    // ω = 2dx + dy を p = (1, 0) で: k 本目の線の上の点は、2(x−1) + y = k
    let s = over(&["(2dx+dy)_((1,0))((1,1))"]);
    let l = s.lines.iter().find(|l| l.name == CROSSED).unwrap();
    let mut seen: Vec<i64> = points(l).into_iter().filter(|p| !p[0].is_nan()).map(|p| { let v = 2.0 * (p[0] - 1.0) + p[1]; assert!((v - v.round()).abs() < 1e-9); v.round() as i64 }).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen, [1, 2, 3]);
}

#[test]
fn dragging_writes_the_numbers_of_the_row() {
    let s = over(&["{omega}=y dx+x dy", "{omega}_((1,2))((3,-1))"]);
    // 矢先 (4, 1) の成分は 3・4 番目の数、点 (1, 2) は 1・2 番目
    let key = |w: &Write| match w { Write::Slide { key, value, .. } => (key.clone(), *value), _ => panic!("{w:?}") };
    let [tip, base] = &s.handles[..] else { panic!("{:?}", s.handles) };
    assert!(near(tip.at, [4.0, 1.0, 0.0]) && near(base.at, [1.0, 2.0, 0.0]));
    assert_eq!((key(&tip.write[0]), key(&tip.write[1])), (("number:2".into(), 3.0), ("number:3".into(), -1.0)));
    assert_eq!((key(&base.write[0]), key(&base.write[1])), (("number:0".into(), 1.0), ("number:1".into(), 2.0)));
    // スライダーの成分はスライダーへ、式の成分には書き戻さない
    let s = sheet(&["{omega}=x dy", "{omega}_((a,1))((2a,b))"], &[("a", 1.0), ("b", 2.0)]).over(1);
    assert_eq!(s.handles[0].write[0], Write::None);
    assert_eq!(key(&s.handles[0].write[1]), ("param:b".into(), 2.0));
    assert_eq!(key(&s.handles[1].write[0]), ("param:a".into(), 1.0));
    has(&s, "+2 本");
}

#[test]
fn a_form_row_draws_lines_only_when_chosen() {
    let arrows = sheet(&["{omega}=x dy"], &[]).over(0);
    assert!(arrows.lines.is_empty());
    assert_eq!(arrows.knobs[0].name, "arrows,lines");
    let s = scene(&["{omega}=x dy"], &[("formpic", "lines"), ("fp0", "2"), ("fp1", "0"), ("fv0", "0"), ("fv1", "1.5")]);
    has(&s, "+3 本");
    assert!(s.kind.contains("1 次の微分形式 x dy"), "{}", s.kind);
    assert!(s.handles.iter().all(|h| matches!(&h.write[0], Write::Slide { key, .. } if key.starts_with('f'))));
    // 間隔は |ω| の逆数: 間隔 × 値の大きさ = 線 1 本の値
    let l = s.lines.iter().find(|l| l.name.starts_with("値が")).unwrap();
    let m: f64 = l.name.trim_start_matches("値が ").split(' ').next().unwrap().parse().unwrap();
    let ys: Vec<P3> = points(l).split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(|r| r[0]).collect();
    let pair = ys.windows(2).find(|w| (w[0][0] - w[1][0]).abs() < 1e-9 && (w[0][1] - w[1][1]).abs() < 0.7).unwrap();
    let center = points(l).chunks(3).map(|r| (r[0][0] + r[1][0]) / 2.0).find(|c| (c - pair[0][0]).abs() < 0.5).unwrap();
    assert!(((pair[0][1] - pair[1][1]).abs() * center.abs() - m).abs() < 1e-6, "{pair:?} {center} {m}");
}

#[test]
fn first_choices_are_remembered_and_other_letters_work() {
    let s = scene(&["theta=p dq"], &[("formpic", "lines")]);
    assert!(s.keep.iter().any(|k| k.0 == "fp0") && s.keep.iter().any(|k| k.0 == "fv1"), "{:?}", s.keep);
    assert!(s.notes.iter().any(|n| n.contains("横が q、縦が p")), "{:?}", s.notes);
    // 点を書いた後は覚えさせない
    let s = scene(&["theta=p dq"], &[("formpic", "lines"), ("fp0", "1"), ("fp1", "2"), ("fv0", "2"), ("fv1", "0")]);
    assert!(s.keep.is_empty());
    has(&s, "+4 本");
}

#[test]
fn space_uses_planes() {
    let mut a = sheet(&["{omega}=z dx+dy", "{omega}_((0,0,2))((1,1,5))"], &[]);
    a.flat = false;
    let s = a.over(1);
    has(&s, "+3 枚");
    assert_eq!(runs(&s, "矢印が横切った面"), 3);
}

#[test]
fn rows_without_a_picture() {
    // 値が場所で変わる行・⊗ の値・等式・形式でない値には、図を重ねない
    for rows in [vec!["{omega}=x dy", "{omega}((0,1))"], vec!["(dx⊗dy)((1,2),(3,4))"], vec!["{omega}=x dy", "{omega}_((2,1))((0,3))=6"], vec!["{omega}=x dy", "{omega}_((2,1))((0,3))+1"], vec!["(1,2)·(3,4)"]] {
        let l = sheet(&rows, &[]).read(rows.len() - 1).unwrap();
        assert!(l.over.is_none_or(|s| s.lines.is_empty() && s.arrows.is_empty()), "{rows:?}");
    }
    // ⚙ で消した行
    let l = sheet(&["{omega}=x dy", "{omega}_((2,1))((0,3))"], &[]).set("formpic", "none").over(1);
    assert!(l.lines.is_empty() && !l.value_only);
}

// ---- 2. 2 次の形式の平行四辺形 ----

/// 正・負の塗りに、つぶれていない三角形があるか
fn filled(s: &Scene, role: Role) -> bool {
    s.fills.iter().filter(|f| f.role == role).flat_map(|f| points(f).chunks(3).map(|t| (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])).collect::<Vec<_>>()).any(|a| a.abs() > 1e-9)
}

/// 回る矢印の向き（左回りなら正）。中心 `p` から見た、終わりの矢じり
fn turning(s: &Scene, p: P3) -> f64 {
    let a = s.arrows.last().unwrap();
    let d = [a.to[0] - a.from[0], a.to[1] - a.from[1]];
    (a.from[0] - p[0]) * d[1] - (a.from[1] - p[1]) * d[0]
}

#[test]
fn swapping_the_two_arrows_flips_everything() {
    // det((2,0),(1,1)) = 2
    let a = over(&["{beta}=dx∧dy", "{beta}((2,0),(1,1))"]);
    let b = over(&["{beta}=dx∧dy", "{beta}((1,1),(2,0))"]);
    has(&a, "+2");
    has(&b, "−2");
    let o = [0.0; 3];
    assert!(filled(&a, Role::Main) && !filled(&a, Role::Warn) && turning(&a, o) > 0.0);
    assert!(!filled(&b, Role::Main) && filled(&b, Role::Warn) && turning(&b, o) < 0.0);
    // 凡例と札の数は、符号が変わっても同じ
    assert_eq!((a.fills.len(), a.labels.len(), a.notes.len()), (b.fills.len(), b.labels.len(), b.notes.len()));
}

#[test]
fn the_coefficient_multiplies_the_area() {
    // (x+1) = 3 倍 × det((1,0),(0,2)) = 6、係数の符号が負なら −6
    has(&over(&["{gamma}=(x+1) dx∧dy", "{gamma}_((2,5))((1,0),(0,2))"]), "+6");
    has(&over(&["{gamma}=-(x+1) dx∧dy", "{gamma}_((2,5))((1,0),(0,2))"]), "−6");
    // 1 次従属なら 0
    has(&over(&["(dx∧dy)((1,2),(2,4))"]), "0");
    // 空間: (dy∧dz)((0,1,0),(0,0,3)) = 3
    has(&sheet(&["(dy∧dz)((0,1,0),(0,0,3))"], &[]).solid().over(0), "+3");
}

#[test]
fn a_two_form_row_offers_the_parallelogram() {
    let set = [("formpic", "area"), ("fp0", "1"), ("fp1", "1"), ("fv0", "2"), ("fv1", "0"), ("fw0", "0"), ("fw1", "1")];
    let s = scene(&["{beta}=x dx∧dy"], &set);
    has(&s, "+2");
    let swapped = scene(&["{beta}=x dx∧dy"], &[&set[..], &[("fpswap", "true")]].concat());
    has(&swapped, "−2");
    // 係数が数だけの行は、今までどおり、選ばなければ何も描かない
    let s = scene(&["{beta}=dx∧dy"], &[]);
    assert!(s.lines.is_empty() && s.knobs[0].name == "none,area");
}

// ---- 3. 引き戻し ----

fn hatched(s: &Scene) -> usize {
    runs(s, "斜線: 裏返った所（倍率が負）")
}

#[test]
fn pullback_shows_the_factor_at_the_held_point() {
    let f = "F(u,v)=(u^(2)-v^(2),2u v)";
    // 4u² + 4v² = 4·(1/4 + 1) = 5
    let s = scene(&[f, "F^(∗)(dx∧dy)"], &[("fps0", "0.5"), ("fps1", "1")]);
    has(&s, "+5 倍");
    assert_eq!(hatched(&s), 0);
    // 名前を変えて、dy∧dx なら −5（向きつきの面積の倍率は +5 のまま）
    let s = scene(&["G(s,t)=(s^(2)-t^(2),2s t)", "G^(∗)(dy∧dx)"], &[("fps0", "0.5"), ("fps1", "1")]);
    has(&s, "面積 +5 倍、係数 −5");
}

#[test]
fn folded_cells_are_marked() {
    // F(u, v) = (v, u) は全部のマスが裏返る（2 枚の側 × 斜線 2 本）
    let s = scene(&["F(u,v)=(v,u)", "F^(∗)(dx∧dy)"], &[("fpn", "4")]);
    has(&s, "−1 倍");
    assert_eq!(hatched(&s), 4 * 4 * 4);
    // (u², v) は u < 0 の半分だけ
    let s = scene(&["F(u,v)=(u^(2),v)", "F^(∗)(dx∧dy)"], &[("fpn", "4"), ("fplo0", "-1"), ("fps0", "-0.5")]);
    has(&s, "−1 倍");
    assert_eq!(hatched(&s), 2 * 4 * 4);
    // そのままの写像は 0
    assert_eq!(hatched(&scene(&["F(u,v)=(u,v)", "F^(∗)(dx∧dy)"], &[("fpn", "4")])), 0);
}

#[test]
fn the_two_grids_do_not_overlap() {
    for f in ["F(u,v)=(u^(2)-v^(2),2u v)", "F(u,v)=(u+3,v)", "F(u,v)=(-5u,v-u)"] {
        let s = scene(&[f, "F^(∗)(dx∧dy)"], &[]);
        let side = |k: usize| points(&s.lines[k]).into_iter().filter(|p| !p[0].is_nan()).map(|p| p[0]).collect::<Vec<_>>();
        let (left, right) = (side(0).into_iter().fold(f64::MIN, f64::max), side(1).into_iter().fold(f64::MAX, f64::min));
        assert!(left < right, "{f}: {left} {right}");
    }
}

#[test]
fn pullbacks_to_x_and_y_keep_the_old_picture() {
    let s = sheet(&["F(x,y)=(x^(2)-y^(2),2x y)", "F^(∗)(dx∧dy)"], &[]).over(1);
    assert!(s.lines.is_empty());
    assert_eq!(s.knobs[0].name, "value,area,pull");
    // 和の行は、引き戻しだけの行でない
    let s = scene(&["F(u,v)=(v,u)", "F^(∗)(dx∧dy)+2du∧dv"], &[]);
    assert!(s.lines.is_empty() && !s.knobs[0].name.contains("pull"), "{:?}", s.knobs);
}

// ---- 4. ストークスの等式 ----

const RING: &str = "M=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
const STOKES: &str = "@intset((x,y),(x,y)∈∂M; {form},{closed})({omega})=@intset((x,y),(x,y)∈M; {form})(d {omega})";

#[test]
fn bars_are_the_numbers_under_the_row() {
    let s = scene(&["{omega}=x dy", RING, STOKES], &[]);
    assert!(s.kind.starts_with("成り立つ（真）。左 = 3π、右 = 3π"), "{}", s.kind);
    assert_eq!(texts(&s), ["r = 2 → +4π", "r = 1 → −π", "縁の合計 → +3π", "中 ∫dω → +3π"]);
    // 棒の向きと長さ: 正は右、負は左で、4π と −π は 4 : 1
    let wide = |role: Role| { let f = s.fills.iter().find(|f| f.role == role).unwrap(); let p = points(f); p[1][0] - p[0][0] };
    assert!((wide(Role::Main) + 4.0 * wide(Role::Warn)).abs() < 1e-9 && wide(Role::Main) > 0.0);
    // 行の下の文と同じ値
    let said = s.notes.iter().find(|n| n.contains("縁の片ごとの寄与")).unwrap();
    assert!(said.contains("r = 2 → 4π") && said.contains("r = 1 → −π") && said.contains("合計 3π"), "{said}");
}

/// ▶ のコマ k の、小さい四角の縁の点
fn at_frame(s: &Scene, k: usize) -> Vec<P3> {
    let f = s.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| matches!(t.target, Target::Lines(_))).unwrap();
    let n = t.data.len() / f.times.len();
    t.data[k * n..(k + 1) * n].chunks(3).map(|p| [p[0], p[1], p[2]]).filter(|p| !p[0].is_nan()).collect()
}

#[test]
fn only_the_outer_edge_is_left() {
    let s = scene(&["{omega}=x dy", RING, STOKES], &[("fpn", "6")]);
    let last = s.frames.as_ref().unwrap().times.len() - 1;
    // 初めは中にも辺があり、終わりは半径 1 と 2 の円のそばだけ（矢じりの幅の分を除く）
    let inner = |k: usize| at_frame(&s, k).iter().filter(|p| (1.25..1.75).contains(&p[0].hypot(p[1]))).count();
    assert!(inner(0) > 50 && inner(last) == 0, "{} {}", inner(0), inner(last));
    // 6 × 6 枚の辺 144 本のうち、外の 12 本のほかは打ち消し合う
    assert!(s.frames.unwrap().texts[last - 12].contains("132 本"));
}

#[test]
fn too_many_squares_are_told() {
    let told = |n: &str| scene(&["{omega}=x dy", RING, STOKES], &[("fpn", n)]).notes.iter().any(|t| t.contains("64 個で描いています"));
    assert!(told("100") && !told("8"));
}

#[test]
fn the_seam_of_a_disk_and_a_box() {
    // 円板: 中心につぶれた辺と、θ = 0 と 2π の継ぎ目も消える。残りは 4 本
    let s = scene(&["{omega}=x dy", "M=⦃(x,y)∣x^(2)+y^(2)<=4⦄", STOKES], &[]);
    let last = s.frames.as_ref().unwrap().times.len() - 1;
    assert!(at_frame(&s, last).iter().all(|p| p[0].hypot(p[1]) > 1.6));
    has(&s, "縁の合計 → +4π");
    // 正方形: x = 1 の辺だけが 1、ほかは 0
    let s = scene(&["{alpha}=x dy", "@intset((x,y),(x,y)∈∂[0,1]^(2); {form})({alpha})=@intset((x,y),(x,y)∈[0,1]^(2); {form})(d {alpha})"], &[]);
    assert_eq!(texts(&s).iter().filter(|t| t.ends_with(" → 0")).count(), 3, "{:?}", texts(&s));
    let last = s.frames.as_ref().unwrap().times.len() - 1;
    assert!(at_frame(&s, last).iter().all(|p| [p[0], p[1]].iter().any(|x| x.min(1.0 - x).abs() < 0.08)));
}

#[test]
fn a_false_equation_shows_different_bars() {
    let wrong = STOKES.replace("(d {omega})", "(2d {omega})");
    let s = scene(&["{omega}=x dy", RING, &wrong], &[]);
    assert!(s.kind.starts_with("成り立たない（偽）"), "{}", s.kind);
    has(&s, "縁の合計 → +3π");
    has(&s, "中 ∫dω → +6π");
    // 消した行
    assert!(scene(&["{omega}=x dy", RING, STOKES], &[("formpic", "none")]).lines.is_empty());
}

// ---- 5. 4 次元の箱 ----

#[test]
fn eight_cards() {
    let rows = ["{omega}=x_1 dx_2∧dx_3∧dx_4", "@intset((x,y),(x,y)∈∂([0,1]^(4)); {form})({omega})"];
    let s = over(&rows);
    for k in 1..=4 {
        has(&s, &format!("x_{k} = 1"));
        has(&s, &format!("x_{k} = 0"));
    }
    has(&s, "縁の合計 +1");
    // 8 枚で、色の値は x_1 = 1 の面だけ 1
    let f = &s.fills[0];
    assert_eq!((f.len(), f.values.iter().filter(|v| **v != 0.0).count()), (48, 6));
    // 向かい合う面は、同じ列の上下
    let c = |k: usize| points(f)[6 * k];
    assert!((0..4).all(|k| (c(2 * k)[0] - c(2 * k + 1)[0]).abs() < 1e-9 && c(2 * k)[1] > c(2 * k + 1)[1]));
    assert_eq!(s.frames.as_ref().unwrap().texts.last().unwrap(), "x_4 = 0 まで足すと +1");
}

#[test]
fn cards_change_with_the_form() {
    // x_4 dx_1∧dx_2∧dx_3: x_4 = 1 の面の、外向きを先頭にした符号は (−1)³ = −1
    let s = over(&["{eta}=x_4 dx_1∧dx_2∧dx_3", "@intset((x,y),(x,y)∈∂([0,1]^(4)); {form})({eta})"]);
    has(&s, "縁の合計 −1");
    // 等式の行では、中の積分も
    let s = scene(&["{eta}=x_4 dx_1∧dx_2∧dx_3", "@intset((x,y),(x,y)∈∂[0,2]^(4); {form})({eta})=@intset((x,y),(x,y)∈[0,2]^(4); {form})(d {eta})"], &[]);
    has(&s, "縁の合計 −16、中の積分 −16");
    // 5 次元なら 10 枚
    let s = over(&["{eta}=x_1 dx_2∧dx_3∧dx_4∧dx_5", "@intset((x,y),(x,y)∈∂[0,1]^(5); {form})({eta})"]);
    assert_eq!(s.fills[0].len(), 60);
}

// ---- 6. 計量の輪と、鎖 ----

fn rings<'s>(s: &'s Scene, name: &str) -> Vec<P3> {
    points(s.lines.iter().find(|l| l.name.starts_with(name)).unwrap()).into_iter().filter(|p| !p[0].is_nan()).collect()
}

#[test]
fn unit_rings_of_a_metric() {
    let set = [("fp0", "0"), ("fp1", "0"), ("fv0", "2"), ("fv1", "0.5")];
    // g = dx² + 4dy²: 長さの 2 乗は 4 + 1 = 5、輪は x² + 4y² = 1, 4
    let s = scene(&["g=dx^(2)+4dy^(2)"], &set);
    assert!(texts(&s)[0].contains("2 乗 5"), "{:?}", texts(&s));
    let held = rings(&s, "つかんだ点");
    assert!(held.iter().all(|p| { let q = (p[0] * p[0] + 4.0 * p[1] * p[1]).sqrt(); (q - q.round()).abs() < 1e-9 && q < 2.5 }));
    // 斜めの項: 1·4 + 2·1·(2·0.5)·... = 4 + 2·(1/2)·1 + 1/4 = 5.25
    let s = scene(&["g=dx^(2)+dx dy+dy^(2)"], &set);
    assert!(texts(&s)[0].contains("2 乗 5.25") || texts(&s)[0].contains("2 乗 21/4"), "{:?}", texts(&s));
}

#[test]
fn rings_of_an_indefinite_metric_are_open() {
    let s = scene(&["ds^(2)=-dt^(2)+dx^(2)"], &[("fp0", "0"), ("fp1", "0"), ("fv0", "2"), ("fv1", "1")]);
    assert!(texts(&s)[0].starts_with("g(v, v) = −3"), "{:?}", texts(&s));
    assert!(s.lines.iter().any(|l| l.name == "g(v, v) = −1 の所"));
    assert!(s.notes.iter().any(|n| n.contains("横が t、縦が x")));
    // 正の計量には、その層が無い
    assert!(!scene(&["g=dx^(2)+dy^(2)"], &[]).lines.iter().any(|l| l.name == "g(v, v) = −1 の所"));
}

#[test]
fn chains_show_direction_and_weight() {
    let rows = ["{gamma}_1(t)=(cos(t),sin(t))", "{gamma}_2(t)=(3+cos(t),sin(t))", "K={gamma}_1-2{gamma}_2"];
    let s = scene(&rows, &[]);
    let t = texts(&s);
    assert!(t.iter().any(|t| t.contains("重み +1")) && t.iter().any(|t| t.contains("重み −2")), "{t:?}");
    // γ₁ は左回り、−2γ₂ は右回り
    let turn = |k: usize, c: f64| { let a = &s.arrows[k]; (a.from[0] - c) * (a.to[1] - a.from[1]) - a.from[1] * (a.to[0] - a.from[0]) };
    assert_eq!(s.arrows.len(), 6);
    assert!((0..3).all(|k| turn(k, 0.0) > 0.0) && (3..6).all(|k| turn(k, 3.0) < 0.0));
}

#[test]
fn a_multiple_of_a_closed_set_is_a_chain() {
    // ∫_{2K} x dy = 2π
    let rows = ["K=⦃(x,y)∣x^(2)+y^(2)=1⦄", "{omega}=x dy", "@intset((x,y),(x,y)∈2K; {form})({omega})"];
    let s = over(&rows);
    assert!(texts(&s).iter().any(|t| t.contains("重み +2") && t.contains("+2π")), "{:?}", texts(&s));
}

#[test]
fn every_scene_is_well_formed_in_both_views() {
    for rows in [
        vec!["{omega}=x dy", "{omega}_((1,2))((1,1))"],
        vec!["{beta}((2,0),(1,1))", "{beta}=dx∧dy"],
        vec!["{omega}=x dy", RING, STOKES],
        vec!["g=dx^(2)+dy^(2)+dz^(2)"],
        vec!["S=⦃(x,y,z)∣z=1-x^(2)-y^(2),x^(2)+y^(2)<=1⦄", "{omega}=x dy", "@intset((x,y,z),(x,y,z)∈∂S; {form})({omega})=@intset((x,y,z),(x,y,z)∈S; {form})(d {omega})"],
        vec!["{omega}=z dx∧dy", "@intset((x,y,z),(x,y,z)∈∂[0,1]^(3); {form})({omega})=@intset((x,y,z),(x,y,z)∈[0,1]^(3); {form})(d {omega})"],
    ] {
        for flat in [true, false] {
            let mut s = sheet(&rows, &[]);
            s.flat = flat;
            for k in 0..rows.len() {
                let l = s.read(k).unwrap_or_else(|e| panic!("{}: {e}", rows[k]));
                if let Some(o) = l.over {
                    o.check().unwrap();
                }
            }
        }
    }
}
