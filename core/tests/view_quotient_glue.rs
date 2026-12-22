//! 同一視で割った商の行（文書 27 の NQ3。`core/src/views/quotient/`）のテスト: 辺の貼り合わせ・x ∼ −x・縁を 1 点に・S^n と D^n の読み。
//! 届く文は `latexToText` の出力（`web/src/lib/latexSets.test.ts` が同じ文を留めている）。答えは手で計算した値
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Layer, Role, Scene, Target, P3};
use std::f64::consts::{PI, TAU};
use view::{points, Sheet};

const BAND: &str = "[0,1]×[-1,1]/((0,t)∼(1,-t))";
const TUBE: &str = "[0,1]×[-1,1]/((0,t)∼(1,t))";
const TORUS: &str = "[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(u,1))";
const BOTTLE: &str = "[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(1-u,1))";
const PLANE: &str = "[0,1]^(2)/((0,v)∼(1,1-v),(u,0)∼(1-u,1))";
const GLUED: [&str; 7] = [BAND, TUBE, TORUS, BOTTLE, PLANE, "S^(2)/(p∼-p)", "D^(2)/∂D^(2)"];

fn sheet(rows: &[&str]) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    s
}

fn kind(row: &str) -> String {
    sheet(&[row]).solid().kind(0)
}

fn solid(row: &str) -> Scene {
    sheet(&[row]).solid().scene(0)
}

fn error(row: &str) -> String {
    sheet(&[row]).error(0)
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "「{text}」に「{p}」が無い");
    }
}

fn finite(l: &Layer) -> Vec<P3> {
    points(l).into_iter().filter(|p| p[0].is_finite()).collect()
}

/// 役目 role の点（小さい順）
fn dots(s: &Scene, role: Role) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| l.role == role).flat_map(finite).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn near(got: &[P3], want: &[P3]) {
    assert_eq!(got.len(), want.len(), "{got:?} と {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((0..3).all(|k| (g[k] - w[k]).abs() < 1e-9), "{got:?} と {want:?}");
    }
}

fn gap(a: P3, b: P3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// 2 つの点の類が同じか
fn same(space: &str, p: &str, q: &str) -> bool {
    let kind = sheet(&[&format!("[{p}]_({space})=[{q}]_({space})")]).kind(0);
    assert!(kind.contains("同じ類") != kind.contains("違う類"), "{kind}");
    kind.contains("同じ類")
}

// ---------------------------------------------------------------------------
// 名前・χ・縁・向き
// ---------------------------------------------------------------------------

#[test]
fn edges_glued_in_pairs_name_the_surface() {
    has(&kind(BAND), &["メビウスの帯", "χ = 0", "縁 1 本", "向き付け不可"]);
    has(&kind(TUBE), &["円柱", "χ = 0", "縁 2 本", "向き付け可能"]);
    has(&kind(TORUS), &["トーラス", "χ = 0", "縁なし", "向き付け可能"]);
    has(&kind(BOTTLE), &["クラインの壺", "χ = 0", "縁なし", "向き付け不可"]);
    has(&kind(PLANE), &["射影平面", "χ = 1", "縁なし", "向き付け不可"]);
}

#[test]
fn spheres_and_discs() {
    has(&kind("S^(2)/(p∼-p)"), &["S²/(p∼−p)", "射影平面", "χ = 1", "縁なし", "向き付け不可"]);
    for row in ["D^(2)/∂D^(2)", "[0,1]^(2)/∂[0,1]^(2)", "((D^(2))/(∂D^(2)))"] {
        has(&kind(row), &["球面", "χ = 2", "縁なし", "向き付け可能"]);
    }
}

#[test]
fn lines_and_circles() {
    for row in ["[0,1]/⦃0,1⦄", "[0,1]/(0∼1)", "[0,1]/∂[0,1]", "[0,1]/⦃1,0⦄"] {
        has(&kind(row), &["円", "周の長さ 1", "χ = 0"]);
    }
    has(&kind("D^(1)/∂D^(1)"), &["円", "周の長さ 2"]);
    has(&kind("ℝ/(x∼-x)"), &["半直線 [0, ∞)", "χ = 1"]);
    has(&kind("S^(1)/(p∼-p)"), &["円", "周の長さ π", "χ = 0"]);
    // 0 の類だけ 1 点
    has(&solid("ℝ/(x∼-x)").notes.join(" "), &["0 の類だけが 1 点", "2 点"]);
}

#[test]
fn the_name_of_the_letter_and_the_order_do_not_matter() {
    for (row, name) in [
        ("[0,1]×[-1,1]/((0,s)∼(1,-s))", "メビウスの帯"),
        ("[0,1]×[-1,1]/((1,t)∼(0,-t))", "メビウスの帯"),
        ("[0,1]×[-1,1]/((0,-t)∼(1,t))", "メビウスの帯"),
        ("[-1,1]×[0,1]/((t,0)∼(-t,1))", "メビウスの帯"),
        ("[0,1]^(2)/((1,v)∼(0,v),(1-u,1)∼(u,0))", "クラインの壺"),
        ("[0,1]^(2)/((u,0)∼(u,1),(0,v)∼(1,1-v))", "クラインの壺"),
        // 2 組の文字が同じでもよい
        ("[0,1]^(2)/((0,t)∼(1,t),(t,0)∼(t,1))", "トーラス"),
        ("[0,2]×[3,5]/((0,3+t)∼(2,5-t))", "メビウスの帯"),
        ("[0,1]×[0, pi ]/((0,t)∼(1, pi -t))", "メビウスの帯"),
    ] {
        has(&kind(row), &[name]);
    }
    has(&kind("ℝ/(s∼-s)"), &["半直線"]);
    has(&kind("ℝ/(-x∼x)"), &["半直線"]);
    has(&kind("S^(2)/(-q∼q)"), &["射影平面"]);
    has(&kind("S^(2)/((x,y,z)∼(-x,-y,-z))"), &["射影平面"]);
    // 文字と同じ名前のスライダーがあっても、貼り方は変わらない
    has(&sheet(&[BAND]).param("t", 0.3).solid().kind(0), &["メビウスの帯"]);
    has(&sheet(&["p=(1,2)", "S^(2)/(p∼-p)"]).solid().kind(1), &["射影平面"]);
}

#[test]
fn sides_that_meet_at_a_corner() {
    // 角を挟む辺どうし: a a⁻¹ b b⁻¹ は球、a a b b はクラインの壺、1 組だけなら円板かメビウスの帯
    has(&kind("[0,1]^(2)/((0,t)∼(t,0),(1,t)∼(t,1))"), &["球面", "χ = 2"]);
    has(&kind("[0,1]^(2)/((0,t)∼(1-t,0),(1,t)∼(1-t,1))"), &["クラインの壺", "χ = 0"]);
    has(&kind("[0,1]^(2)/((0,t)∼(t,0))"), &["円板", "χ = 1", "縁 1 本"]);
    has(&kind("[0,1]^(2)/((0,t)∼(1-t,0))"), &["メビウスの帯", "縁 1 本"]);
    // 形の式が無いものは、基本の領域を出して、そう書く
    let s = solid("[0,1]^(2)/((0,t)∼(1-t,0))");
    has(&s.notes.join(" "), &["貼った形", "まだ描けない"]);
    assert!(s.frames.is_none() && !s.fills.is_empty());
}

#[test]
fn a_shift_is_a_group() {
    has(&kind("ℝ/(x∼x+1)"), &["周の長さ 1 の円"]);
    has(&sheet(&["ℝ/(x∼x+L)"]).param("L", 3.0).kind(0), &["周の長さ 3 の円"]);
    assert!(same("ℝ/(x∼x+1)", "-1/4", "7/4"));
}

#[test]
fn a_fold_may_have_any_centre() {
    has(&kind("ℝ/(x∼2-x)"), &["半直線 [1, ∞)"]);
    has(&kind("[-1,1]/(x∼-x)"), &["区間 [0, 1]", "χ = 1"]);
    assert!(same("ℝ/(x∼2-x)", "-1", "3") && !same("ℝ/(x∼2-x)", "-1", "1"));
}

// ---------------------------------------------------------------------------
// 同じ類か（元の値で決める）
// ---------------------------------------------------------------------------

#[test]
fn classes_are_decided_by_the_values() {
    assert!(same(BAND, "(0,1/3)", "(1,-1/3)"));
    assert!(!same(BAND, "(0,1/3)", "(1,1/3)"));
    assert!(!same(BAND, "(1/2,1/3)", "(1/2,-1/3)"));
    // 画面では重なる、別の類
    assert!(!same(BAND, "(0,0)", "(1,10^(-20))"));
    // トーラスの角は 4 つとも同じ、メビウスの帯の角は 2 組
    assert!(same(TORUS, "(0,0)", "(1,1)") && same(TORUS, "(0,1)", "(1,0)"));
    assert!(same(BAND, "(0,1)", "(1,-1)") && !same(BAND, "(0,1)", "(1,1)"));
    assert!(same(PLANE, "(0,0)", "(1,1)") && !same(PLANE, "(0,0)", "(1,0)"));
    assert!(same("ℝ/(x∼-x)", " sqrt(2)", "- sqrt(2)") && !same("ℝ/(x∼-x)", "0", "10^(-20)"));
    assert!(same("S^(2)/(p∼-p)", "(0,3/5,4/5)", "(0,-3/5,-4/5)"));
    assert!(same("S^(1)/(p∼-p)", "(cos(1),sin(1))", "(-cos(1),-sin(1))"));
    assert!(same("D^(2)/∂D^(2)", "(1,0)", "(3/5,-4/5)") && !same("D^(2)/∂D^(2)", "(0,0)", "(1,0)"));
    assert!(same("[0,1]/⦃0,1⦄", "0", "1") && !same("[0,1]/⦃0,1⦄", "0", "1-10^(-20)"));
}

#[test]
fn the_partner_of_an_edge_point_is_marked_too() {
    let s = sheet(&[BAND]).set("a", "(0,1/2)").solid();
    near(&dots(&s.clone().set("view", "domain").scene(0), Role::Result), &[[0.0, 0.5, 0.0], [1.0, -0.5, 0.0]]);
    near(&dots(&s.clone().set("view", "cover").scene(0), Role::Result), &[[0.0, 0.5, 0.0], [1.0, -0.5, 0.0]]);
    // 貼ると 1 点
    let p = dots(&s.scene(0), Role::Result);
    assert!(p.len() == 2 && gap(p[0], p[1]) < 1e-9, "{p:?}");
    // 角はトーラスで 4 点
    let c = sheet(&[TORUS]).set("a", "(1,0)").set("view", "domain").scene(0);
    assert_eq!(dots(&c, Role::Result).len(), 4);
    // 中の点は 1 つ
    let c = sheet(&[TORUS]).set("a", "(1/2,1/4)").set("view", "domain").scene(0);
    near(&dots(&c, Role::Result), &[[0.5, 0.25, 0.0]]);
}

#[test]
fn a_point_and_its_opposite() {
    let s = sheet(&["ℝ/(x∼-x)"]).set("a", -2);
    near(&dots(&s.clone().set("view", "cover").scene(0), Role::Result), &[[-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
    near(&dots(&s.clone().set("view", "domain").scene(0), Role::Result), &[[2.0, 0.0, 0.0]]);
    let zero = sheet(&["ℝ/(x∼-x)"]).set("a", 0).set("view", "cover").scene(0);
    near(&dots(&zero, Role::Result), &[[0.0; 3]]);
    let s = sheet(&["S^(2)/(p∼-p)"]).set("a", "(0,3/5,-4/5)").solid();
    near(&dots(&s.clone().set("view", "cover").scene(0), Role::Result), &[[0.0, -0.6, 0.8], [0.0, 0.6, -0.8]]);
    // 基本の領域は、上の半球
    near(&dots(&s.set("view", "domain").scene(0), Role::Result), &[[0.0, -0.6, 0.8]]);
}

#[test]
fn the_boundary_is_one_class() {
    // 縁の点を選ぶと、縁の全部が光る
    let s = sheet(&["D^(2)/∂D^(2)"]).set("a", "(0,1)").set("view", "domain").scene(0);
    let ring = s.lines.iter().find(|l| l.role == Role::Result).expect("縁");
    assert!(finite(ring).iter().all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-9));
    // 貼った形では、1 点
    let s = sheet(&["D^(2)/∂D^(2)"]).set("a", "(0,1)").solid().scene(0);
    let ring = finite(s.lines.iter().find(|l| l.role == Role::Result).expect("縁"));
    assert!(ring.iter().all(|p| gap(*p, ring[0]) < 1e-9));
    near(&dots(&s, Role::Result), &ring[..1]);
}

#[test]
fn class_rows() {
    let row = format!("[(0,b)]_({BAND})");
    let s = sheet(&[BAND, &row]).param("b", 0.25).solid();
    has(&s.kind(1), &["[(0, 0.25)] の類", "(1, −0.25)"]);
    assert_eq!(dots(&s.clone().set("follow", "domain").scene(1), Role::Closed).len(), 2);
    assert_eq!(s.scene(0).frames.unwrap().times, s.scene(1).frames.unwrap().times);
    // 小数のスライダーから作った点は小数で、根号・cos は式のまま
    let c = |t: &str| sheet(&[&format!("[{t}]_(S^(1)/(p∼-p))")]).param("b", 0.7).kind(0);
    has(&c("(cos(b),sin(b))"), &["(0.7648, 0.6442)", "(−0.7648, −0.6442)"]);
    has(&c("(cos(1),sin(1))"), &["(−cos(1), −sin(1))"]);
    let named = sheet(&[&format!("M={BAND}"), "@class((1,1/2),M)", "M"]).solid();
    has(&named.kind(0), &["M の定義", "メビウスの帯"]);
    has(&named.kind(1), &["(0, −1/2)"]);
    has(&named.kind(2), &["メビウスの帯"]);
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

#[test]
fn the_domain_has_arrows_that_show_the_gluing() {
    let s = sheet(&[BOTTLE]).set("view", "domain").scene(0);
    let way = |tag: &str| s.arrows.iter().filter(|a| a.tag == tag).map(|a| [a.to[0] - a.from[0], a.to[1] - a.from[1]]).collect::<Vec<_>>();
    let (a, b) = (way("a"), way("b"));
    assert_eq!((a.len(), b.len()), (2, 2));
    // a（左右の辺）は同じ向き、b（下と上の辺）は逆向き
    assert!(a[0][1] * a[1][1] > 0.0 && a[0][0].abs() < 1e-9, "{a:?}");
    assert!(b[0][0] * b[1][0] < 0.0 && b[0][1].abs() < 1e-9, "{b:?}");
    let tone = |name: &str| s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name}")).tone;
    assert_ne!(tone("貼る辺 a"), tone("貼る辺 b"));
    assert!(s.arrows.iter().all(|r| r.tone == tone(&format!("貼る辺 {}", r.tag))));
    // 縁の残る形は、縁の線も
    assert!(sheet(&[BAND]).set("view", "domain").scene(0).lines.iter().any(|l| l.name == "縁"));
}

#[test]
fn no_point_jumps_between_two_frames() {
    for row in GLUED {
        let s = solid(row);
        let f = s.frames.as_ref().unwrap_or_else(|| panic!("{row}: ▶ が無い"));
        assert!(f.times.len() >= 40);
        for t in &f.tracks {
            let n = t.data.len() / f.times.len();
            for k in 1..f.times.len() {
                let (a, b) = (&t.data[(k - 1) * n..k * n], &t.data[k * n..(k + 1) * n]);
                let most = a.chunks_exact(3).zip(b.chunks_exact(3)).filter(|(p, _)| p[0].is_finite()).map(|(p, q)| gap([p[0], p[1], p[2]], [q[0], q[1], q[2]])).fold(0.0, f64::max);
                assert!(most < 0.6, "{row}: コマ {k} で {most} 動く");
            }
        }
    }
}

#[test]
fn the_surface_never_tears() {
    for row in GLUED {
        let s = solid(row);
        let f = s.frames.as_ref().unwrap();
        let t = f.tracks.iter().find(|t| t.target == Target::Fills(0)).unwrap();
        for tri in t.data.chunks_exact(9) {
            let p = [0, 3, 6].map(|k| [tri[k], tri[k + 1], tri[k + 2]]);
            let long = gap(p[0], p[1]).max(gap(p[1], p[2])).max(gap(p[2], p[0]));
            assert!(long < 1.2, "{row}: 三角形の辺が {long}");
        }
    }
}

#[test]
fn glued_edges_meet_at_the_last_frame() {
    // 貼る辺の線は、前の半分と後ろの半分が、貼り終わると同じ道になる
    for row in [BAND, TUBE, TORUS, BOTTLE, PLANE] {
        let s = solid(row);
        for l in s.lines.iter().filter(|l| l.name.starts_with("貼る辺")) {
            let all = points(l);
            let parts: Vec<&[P3]> = all.split(|p| p[0].is_nan()).filter(|p| !p.is_empty()).collect();
            assert_eq!(parts.len(), 2, "{row}");
            let ends = parts[0].len() - 1;
            for (k, p) in parts[0].iter().enumerate() {
                assert!(gap(*p, parts[1][k]) < 1e-9, "{row} {}: {k}/{ends} {p:?} {:?}", l.name, parts[1][k]);
            }
        }
        // 矢印も同じ所・同じ向きで重なる
        for tag in ["a", "b"] {
            if let [x, y] = s.arrows.iter().filter(|a| a.tag == tag).collect::<Vec<_>>().as_slice() {
                assert!(gap(x.from, y.from) < 1e-9 && gap(x.to, y.to) < 1e-9, "{row} {tag}");
            }
        }
    }
}

#[test]
fn surfaces_that_cross_themselves_say_so() {
    for row in [BOTTLE, PLANE, "S^(2)/(p∼-p)"] {
        has(&solid(row).notes.join(" "), &["3D では", "交わって見える", "同じ点ではない"]);
    }
    for row in [BAND, TORUS, "D^(2)/∂D^(2)"] {
        assert!(!solid(row).notes.join(" ").contains("交わって"), "{row}");
    }
}

#[test]
fn the_circle_and_the_double_circle() {
    let s = sheet(&["S^(1)/(p∼-p)"]).set("a", "(0,1)").scene(0);
    // p と −p は、周の長さ π の円の同じ点になる
    let body = finite(s.lines.iter().find(|l| l.role == Role::Main).unwrap());
    assert!(body.iter().all(|p| (p[0].hypot(p[1]) - 0.5).abs() < 1e-9));
    let p = dots(&s, Role::Result);
    assert!(p.len() == 2 && gap(p[0], p[1]) < 1e-9);
    let ring = sheet(&["[0,1]/⦃0,1⦄"]).scene(0);
    assert!(finite(ring.lines.iter().find(|l| l.role == Role::Main).unwrap()).iter().all(|p| (p[0].hypot(p[1]) - 1.0 / TAU).abs() < 1e-9));
}

#[test]
fn flat_views_show_the_domain() {
    for row in GLUED {
        let s = sheet(&[row]).scene(0);
        has(&s.notes.join(" "), &["2D", "基本の領域"]);
        assert!(s.frames.is_none(), "{row}");
        assert!(s.fills.iter().flat_map(finite).all(|p| p[2] == 0.0));
    }
}

#[test]
fn other_views_have_their_own_picture() {
    for row in GLUED.into_iter().chain(["ℝ/(x∼-x)", "S^(1)/(p∼-p)", "[0,1]/⦃0,1⦄"]) {
        let seen = |v: &str| {
            let s = sheet(&[row]).set("view", v).solid().scene(0);
            // 線のつなぎ方まで比べる
            s.lines.iter().chain(&s.fills).chain(&s.points).map(|l| finite(l).into_iter().map(|p| p.map(|v| (v * 1e6).round() as i64)).collect::<Vec<_>>()).collect::<Vec<_>>()
        };
        assert!(seen("cover") != seen("domain"), "{row}");
        assert!(seen("") != seen("domain"), "{row}");
    }
}

// ---------------------------------------------------------------------------
// S^n・D^n・S¹×S¹
// ---------------------------------------------------------------------------

#[test]
fn spheres_and_balls_by_name() {
    let s = sheet(&["S^(1)"]).scene(0);
    has(&s.kind, &["S¹", "円周", "χ = 0"]);
    assert!(finite(&s.lines[0]).iter().all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-9 && p[2] == 0.0));
    let s = solid("S^(2)");
    has(&s.kind, &["S²", "球面", "χ = 2", "縁なし"]);
    assert!(finite(&s.fills[0]).iter().all(|p| (gap(*p, [0.0; 3]) - 1.0).abs() < 1e-9));
    has(&kind("D^(2)"), &["D²", "円板", "χ = 1", "縁 1 本"]);
    has(&kind("D^(1)"), &["D¹", "区間 [−1, 1]"]);
    has(&sheet(&["S^n"]).param("n", 1.0).kind(0), &["円周"]);
    let t = solid("S^(1)×S^(1)");
    has(&t.kind, &["S¹×S¹", "トーラス"]);
    has(&t.notes.join(" "), &["χ = 0"]);
    has(&error("S^(3)"), &["4 次元", "S^1", "S^2"]);
}

#[test]
fn a_defined_s_is_not_a_sphere() {
    // スライダー S があれば、S^2 は今までどおり数
    let l = sheet(&["S^(2)"]).param("S", 3.0).read(0);
    assert!(!l.is_ok_and(|l| l.kind.contains("球面")));
    let l = sheet(&["S=⦃(x,y)∣x<y⦄", "S^(2)"]).read(1);
    assert!(!l.is_ok_and(|l| l.kind.contains("球面")));
    has(&sheet(&["S^(2)/(p∼-p)"]).param("S", 3.0).error(0), &["S", "定義"]);
}

// ---------------------------------------------------------------------------
// 誤り・ボタン
// ---------------------------------------------------------------------------

#[test]
fn mistakes_are_explained() {
    // 同じ端を 2 回貼る
    has(&error("[0,1]×[-1,1]/((0,t)∼(1,t),(0,t)∼(1,-t))"), &["左の辺", "2 回"]);
    has(&error("[0,1]^(2)/((0,t)∼(t,0),(0,t)∼(1,t))"), &["左の辺", "2 回"]);
    // 範囲に入らない式
    has(&error("[0,1]×[-1,1]/((0,t)∼(1,t+1))"), &["(1, 2)", "外"]);
    has(&error("[0,1]×[-1,1]/((0,t)∼(2,t))"), &["2", "[0, 1]", "端"]);
    has(&error("[0,1]×[-1,1]/((1/2,t)∼(1,t))"), &["1/2", "端"]);
    has(&error("[0,1]×[-1,1]/((0,t)∼(1,t/2))"), &["一部"]);
    // 1 対 1 でない
    has(&error("[0,1]×[-1,1]/((0,t)∼(1,t^(2)))"), &["1 対 1"]);
    has(&error("[0,1]×[-1,1]/((0,t)∼(1,0))"), &["1 対 1"]);
    has(&error("[0,1]^(2)/((0,t)∼(1,t^(2)))"), &["1 次式"]);
    // 文字が違う・点どうし・同じ点
    has(&error("[0,1]^(2)/((0,t)∼(1,s))"), &["同じ文字"]);
    has(&error("[0,1]^(2)/((0,0)∼(1,1))"), &["点どうし"]);
    has(&error("ℝ/(x∼x)"), &["自分"]);
    has(&error("ℝ/(x∼2x)"), &["x ∼ −x"]);
    has(&error("[0,1]/(0∼1/2)"), &["1/2", "端"]);
    has(&error("[1,0]/(0∼1)"), &["区間"]);
    has(&error("(0,1)×[0,1]/((0,t)∼(1,t))"), &["[a, b]"]);
    has(&error("ℝ^(2)/((x,y)∼(-x,-y))"), &["まだ"]);
    has(&error("x/(a∼b)"), &["左"]);
    // 2 回書いた同じ貼り方は、1 回と同じ
    has(&kind("[0,1]×[-1,1]/((0,t)∼(1,-t),(1,s)∼(0,-s))"), &["メビウスの帯"]);
    // 点が集合に入っていない
    let s = sheet(&["S^(2)/(p∼-p)"]).set("a", "(1,1,0)").solid().scene(0);
    has(&s.notes.join(" "), &["点 a", "S²"]);
    has(&sheet(&[&format!("[(2,0)]_({BAND})")]).error(0), &["(2, 0)", "入っていません"]);
}

#[test]
fn a_tiny_figure_gets_a_zoom_button() {
    let zoom = |row: &str, half: f64| {
        let mut s = sheet(&[row]);
        s.view = [-half, half, -half, half, -half, half];
        s.scene(0).actions.into_iter().find_map(|a| if let Act::Zoom(z) = a.what { Some(z) } else { None })
    };
    // ℝ/ℤ の円は直径 1/π で、±10 の 1/20 より小さい
    let [x, y, _, half] = zoom("ℝ/ℤ", 10.0).expect("ボタン");
    assert!(x.abs() < 0.01 && y.abs() < 0.01 && half > 0.5 / PI && half < 1.0 / PI, "{x} {y} {half}");
    assert!(zoom("ℝ/ℤ", 1.0).is_none());
    assert!(zoom("[0,1]/⦃0,1⦄", 10.0).is_some());
    assert!(zoom("ℤ/12ℤ", 10.0).is_none());
}
