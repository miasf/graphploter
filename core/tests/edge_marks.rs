//! 平面の集合の縁の印（入る縁は実線・入らない縁は破線、除いた点は ○、足した点は ●）が、点の所属の行の答えと食い違わないこと（教材の図 ef2）。
//!
//! 縁の上の点（有理数で書けるもの）ごとに、手で決めた「入る・入らない」を、(1) 図の印、(2) 所属の行 `点∈集合` の答え、の両方と比べる。
//! 式は計算エンジンの文（latexToText・latexToSetText の出力）

#[path = "common/sets.rs"]
mod sets;
use graph_core::MeshResult;
use sets::Sets;

/// 縁の上の点と、入るか
type At = (&'static str, bool);

struct Case {
    set: &'static str,
    defs: &'static [&'static str],
    on: &'static [At],
    /// ○・● の数（縁の外の点・塗りの中の点も入れて）
    holes: usize,
    marks: usize,
}

const fn case(set: &'static str, on: &'static [At]) -> Case {
    Case { set, defs: &[], on, holes: 0, marks: 0 }
}

fn number(t: &str) -> f64 {
    match t.split_once('/') {
        Some((a, b)) => a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap(),
        None => t.parse().unwrap(),
    }
}

fn place(t: &str) -> [f64; 2] {
    let (a, b) = t.trim_matches(['(', ')']).split_once(',').unwrap();
    [number(a), number(b)]
}

/// 点から折れ線（NaN の組で区切る）までの距離
fn distance(line: &[f32], p: [f64; 2]) -> f64 {
    let pts: Vec<[f64; 2]> = line.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64]).collect();
    pts.windows(2)
        .filter(|w| w.iter().flatten().all(|v| v.is_finite()))
        .map(|w| {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let q = [p[0] - w[0][0], p[1] - w[0][1]];
            let n = d[0] * d[0] + d[1] * d[1];
            let t = if n > 0.0 { ((q[0] * d[0] + q[1] * d[1]) / n).clamp(0.0, 1.0) } else { 0.0 };
            (q[0] - t * d[0]).hypot(q[1] - t * d[1])
        })
        .fold(f64::INFINITY, f64::min)
}

/// 図の印が言っている所属。印が無ければ None
fn drawn(m: &(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>), p: [f64; 2]) -> Option<bool> {
    let dot = |list: &[f32]| list.chunks_exact(3).any(|c| (c[0] as f64 - p[0]).hypot(c[1] as f64 - p[1]) < 2e-3);
    if dot(&m.2) {
        return Some(false);
    }
    if dot(&m.3) {
        return Some(true);
    }
    // 弧の折れ線は、円から少し内側を通る
    let (s, d) = (distance(&m.0, p), distance(&m.1, p));
    if s.min(d) > 4e-3 {
        return None;
    }
    Some(s < d)
}

fn picture(mut m: MeshResult) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
    (m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_marks())
}

fn check(cases: &[Case]) {
    let (mut wrong, mut undecided) = (Vec::new(), Vec::new());
    for c in cases {
        // 区間の積の行は、画面が新しい行の印を付けて送る（lineMark.ts）
        let new = if c.set.starts_with(['[', '(']) { Sets::new().set("line=true") } else { Sets::new() };
        let s = c.defs.iter().fold(new, |s, d| s.def(d));
        if let Err(e) = s.read(c.set) {
            wrong.push(format!("{}: 誤り {e}", c.set));
            continue;
        }
        let pic = picture(s.mesh(c.set));
        for (at, want) in c.on {
            // 「決められません」は、図と手の答えだけを比べる（違う真偽を言っていなければよい）
            let told = s.read(&format!("{at}∈{}", c.set)).unwrap_or_else(|e| panic!("{at}∈{}: {e}", c.set));
            let says = |t: &str| told.contains(t);
            let answer = if says("成り立つ（真）") { Some(true) } else if says("成り立たない（偽）") { Some(false) } else { None };
            if answer.is_none() {
                undecided.push(format!("{at}∈{}", c.set));
            }
            if answer.is_some_and(|a| a != *want) {
                wrong.push(format!("{}: {at} の所属の行が {answer:?}", c.set));
            }
            let got = drawn(&pic, place(at));
            if got != Some(*want) {
                wrong.push(format!("{}: {at} の印が {got:?}（答えは {want}）", c.set));
            }
        }
        let (h, k) = (pic.2.len() / 3, pic.3.len() / 3);
        if (h, k) != (c.holes, c.marks) {
            wrong.push(format!("{}: ○ {h} 個・● {k} 個（答えは {}・{}）{:?} {:?}", c.set, c.holes, c.marks, pic.2, pic.3));
        }
    }
    println!("所属の行が決められない点 {}: {}", undecided.len(), undecided.join(" ／ "));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn discs_and_rings() {
    check(&[
        case("⦃(x,y)∣x^(2)+y^(2)<1⦄", &[("(1,0)", false), ("(3/5,4/5)", false), ("(-5/13,12/13)", false)]),
        case("⦃(x,y)∣x^(2)+y^(2)<=1⦄", &[("(1,0)", true), ("(3/5,4/5)", true), ("(-5/13,12/13)", true)]),
        case("⦃(x,y)∣1<x^(2)+y^(2)<=4⦄", &[("(1,0)", false), ("(3/5,-4/5)", false), ("(2,0)", true), ("(6/5,8/5)", true)]),
        case("⦃(p,q)∣1<=(p-1)^(2)+q^(2)<4⦄", &[("(2,0)", true), ("(8/5,4/5)", true), ("(3,0)", false), ("(11/5,8/5)", false)]),
        // 楕円・双曲線の間
        case("⦃(x,y)∣x^(2)/4+y^(2)<1⦄", &[("(2,0)", false), ("(6/5,4/5)", false)]),
        case("⦃(x,y)∣1<=x^(2)-y^(2)<4⦄", &[("(1,0)", true), ("(5/3,-4/3)", true), ("(2,0)", false), ("(5/2,3/2)", false)]),
    ]);
}

#[test]
fn differences_and_unions() {
    const AB: &[&str] = &["A=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "B=⦃(x,y)∣(x-1)^(2)+y^(2)<1⦄"];
    // B は開いているので、A∖B の内側の縁は入る。(2,0) は A の縁の上で B の外
    check(&[
        Case { defs: AB, ..case("A∖B", &[("(0,0)", true), ("(1,1)", true), ("(8/5,4/5)", true), ("(2,0)", true), ("(-2,0)", true)]) },
        // B∖A は空でないのは無い（B ⊂ A）。A∪B は A と同じ
        Case { defs: AB, ..case("A∪B", &[("(2,0)", true), ("(0,2)", true), ("(6/5,-8/5)", true)]) },
        // 閉じた円板を引くと、内側の縁は入らず、接する点 (2,0) も入らない
        Case { defs: &["C=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "D=⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄"], holes: 1, ..case("C∖D", &[("(0,0)", false), ("(1,1)", false), ("(2,0)", false), ("(0,2)", true)]) },
        // 開いた円板と閉じた円板の和: 交わる 2 点は、閉じた側の縁の上なので入る
        Case { defs: &["P=⦃(x,y)∣x^(2)+y^(2)<25/16⦄", "Q=⦃(x,y)∣(x-3/2)^(2)+y^(2)<=25/16⦄"], marks: 2, ..case("P∪Q", &[("(-5/4,0)", false), ("(11/4,0)", true), ("(3/4,1)", true), ("(3/4,-1)", true), ("(0,5/4)", false)]) },
        // 共通部分では、同じ 2 点は開いた側の縁の上なので入らない
        Case { defs: &["P=⦃(x,y)∣x^(2)+y^(2)<25/16⦄", "Q=⦃(x,y)∣(x-3/2)^(2)+y^(2)<=25/16⦄"], holes: 2, ..case("P∩Q", &[("(1/4,0)", true), ("(5/4,0)", false), ("(3/4,1)", false), ("(3/4,-1)", false)]) },
        // 縁を共有する和: 重なる辺は、片方が閉じていれば中に消え、両方開いていれば切れ目（破線）
        case("⦃(x,y)∣0<=x<1,0<=y<=1⦄∪⦃(x,y)∣1<=x<=2,0<=y<=1⦄", &[("(0,1/2)", true), ("(2,1/2)", true), ("(1,0)", true), ("(3/2,1)", true)]),
        case("⦃(x,y)∣0<=x<1,0<=y<=1⦄∪⦃(x,y)∣1<x<=2,0<=y<=1⦄", &[("(0,1/2)", true), ("(1,1/2)", false), ("(1,1/3)", false), ("(2,1/2)", true)]).holes(2),
    ]);
}

impl Case {
    fn holes(mut self, n: usize) -> Case {
        self.holes = n;
        self
    }

    fn marks(mut self, n: usize) -> Case {
        self.marks = n;
        self
    }
}

#[test]
fn half_open_rectangles_and_corners() {
    check(&[
        // 右の辺は入らず、右の 2 つの角も入らない
        case("[0,1)×[0,1]", &[("(0,1/2)", true), ("(1/2,0)", true), ("(1/2,1)", true), ("(1,1/2)", false), ("(1,0)", false), ("(1,1)", false), ("(0,0)", true)]).holes(2),
        case("⦃(x,y)∣0<=x<1,0<=y<=1⦄", &[("(0,1/2)", true), ("(1,1/2)", false), ("(1,0)", false), ("(1,1)", false), ("(0,1)", true)]).holes(2),
        // 向かい合う辺が開いている・となり合う辺が開いている
        case("(-1,1)×[0,2]", &[("(-1,1)", false), ("(1,1)", false), ("(0,0)", true), ("(0,2)", true), ("(1,2)", false)]).holes(4),
        case("[0,2)×(0,1]", &[("(0,1/2)", true), ("(1,0)", false), ("(2,1/2)", false), ("(1,1)", true), ("(0,0)", false), ("(2,1)", false), ("(0,1)", true)]).holes(2),
        case("(0,1)×(0,1)", &[("(0,1/2)", false), ("(1,1/2)", false), ("(0,0)", false), ("(1/2,1)", false)]),
        // 角だけ除いた三角形
        case("⦃(x,y)∣x>=0,y>=0,x+y<=1⦄∖⦃(0,0),(1,0),(0,1)⦄", &[("(0,0)", false), ("(1,0)", false), ("(0,1)", false), ("(1/2,1/2)", true), ("(1/3,0)", true)]).holes(3),
        case("⦃(x,y)∣x>=0,y>=0,x+y<2⦄", &[("(0,0)", true), ("(1,1)", false), ("(2,0)", false), ("(0,2)", false), ("(0,1)", true)]).holes(2),
        // 辺の途中・中の 1 点を除く
        case("⦃(x,y)∣0<=x<=2,0<=y<=1⦄∖⦃(1,0),(1,1/2)⦄", &[("(1,0)", false), ("(1,1/2)", false), ("(1/2,0)", true)]).holes(2),
        // 名前の違う変数・傾いた正方形
        case("⦃(s,t)∣abs(s)+abs(t)<1⦄", &[("(1/2,1/2)", false), ("(1,0)", false), ("(-1/3,2/3)", false)]),
    ]);
}

#[test]
fn points_added_and_removed() {
    check(&[
        case("⦃(x,y)∣x^(2)+y^(2)<1⦄∪⦃(1,0)⦄", &[("(1,0)", true), ("(3/5,4/5)", false), ("(-1,0)", false)]).marks(1),
        case("⦃(x,y)∣x^(2)+y^(2)<=1⦄∖⦃(3/5,4/5)⦄", &[("(3/5,4/5)", false), ("(1,0)", true)]).holes(1),
        case("⦃(x,y)∣x^(2)+y^(2)<=4⦄∖⦃(1,1)⦄", &[("(1,1)", false), ("(2,0)", true)]).holes(1),
        case("⦃(x,y)∣x^(2)+y^(2)<=4,(x,y)≠(0,0)⦄", &[("(0,0)", false), ("(0,2)", true)]).holes(1),
        case("⦃(x,y)∣0<x^(2)+y^(2)<1⦄", &[("(0,0)", false), ("(4/5,3/5)", false)]).holes(1),
    ]);
}

#[test]
fn projections_and_images() {
    check(&[
        // 空間の球の射影: 開いた球は開いた円板、閉じた球は閉じた円板
        case("⦃(x,y)∣@exists(z) x^(2)+y^(2)+z^(2)<1⦄", &[("(1,0)", false), ("(3/5,4/5)", false)]),
        case("⦃(x,y)∣@exists(z) x^(2)+y^(2)+z^(2)<=1⦄", &[("(1,0)", true), ("(3/5,4/5)", true)]),
        // 高さが 1 に届かない錐: 縁は入らない。届けば入る
        case("⦃(x,y)∣@exists(z∈[0,1)) x^(2)+y^(2)<=z⦄", &[("(1,0)", false), ("(3/5,4/5)", false)]),
        case("⦃(x,y)∣@exists(z∈[0,1]) x^(2)+y^(2)<=z⦄", &[("(1,0)", true), ("(3/5,4/5)", true)]),
        // 平行四辺形: (u+v, u−v)、0 ≤ u < 1・0 ≤ v ≤ 1。u = 1 の辺 (1+v, 1−v) が入らない
        case("⦃(u+v,u-v)∣0<=u<1,0<=v<=1⦄", &[("(1/2,-1/2)", true), ("(1/2,1/2)", true), ("(3/2,1/2)", false), ("(3/2,-1/2)", true), ("(0,0)", true)]).holes(2),
        // 1 つの成分だけ写す・ずらす
        case("⦃(2u,v+1)∣0<u<=1,0<=v<1⦄", &[("(0,3/2)", false), ("(2,3/2)", true), ("(1,1)", true), ("(1,2)", false)]).holes(2),
    ]);
}

/// 曲がった写像の像（`core/src/set_image/bent.rs`）: 継ぎ目・折り目・つぶれる辺・入れ替わる縁
#[test]
fn bent_images() {
    check(&[
        // 円環・引き伸ばした円環。継ぎ目 θ = 0, 2π は、どちらかが入れば縁でない
        case("⦃(r cos(t),r sin(t))∣1<r<=2,0<=t<=2π⦄", &[("(1,0)", false), ("(3/5,4/5)", false), ("(2,0)", true), ("(6/5,8/5)", true)]),
        case("⦃(r cos(t),2r sin(t))∣1<r<=2,0<=t<2π⦄", &[("(1,0)", false), ("(3/5,8/5)", false), ("(2,0)", true), ("(6/5,16/5)", true)]),
        case("⦃(p cos(q),p sin(q))∣1<=p<2,0<=q<=2π⦄", &[("(-1,0)", true), ("(3/5,-4/5)", true), ("(-2,0)", false)]),
        // 両方の継ぎ目が入らなければ、正の横軸が切れ目
        case("⦃(r cos(t),r sin(t))∣1<=r<=2,0<t<2π⦄", &[("(3/2,0)", false), ("(5/4,0)", false), ("(-1,0)", true), ("(-2,0)", true), ("(1,0)", false), ("(2,0)", false)]).holes(2),
        // 円板: r = 0 は原点につぶれる
        case("⦃(r cos(t),r sin(t))∣0<=r<1,0<=t<=2π⦄", &[("(1,0)", false), ("(3/5,4/5)", false)]),
        case("⦃(r cos(t),r sin(t))∣0<r<=1,0<=t<=2π⦄", &[("(0,0)", false), ("(3/5,4/5)", true)]).holes(1),
        // 四分円: 0 ≤ θ < π/2 なら、縦の辺は入らないが、原点は入る
        case("⦃(r cos(t),r sin(t))∣0<=r<=1,0<=t<π/2⦄", &[("(1/2,0)", true), ("(3/5,4/5)", true), ("(0,1/2)", false), ("(0,0)", true), ("(0,1)", false)]).holes(1).marks(1),
        case("⦃(r cos(t),r sin(t))∣0<r<=1,0<=t<=π/2⦄", &[("(1/2,0)", true), ("(0,1/2)", true), ("(0,0)", false), ("(1,0)", true)]).holes(1),
        // 折り目: u² は 0 で折り返すので、x = 0 は入る縁。両側が重なる −1 < u < 1 では、右の縁は入らない
        case("⦃(u^(2),v)∣-1<u<1,0<=v<=1⦄", &[("(0,1/2)", true), ("(1,1/2)", false), ("(1/2,0)", true), ("(1/2,1)", true), ("(1,0)", false), ("(1,1)", false)]).holes(2),
        // 左端 u = −1 は入り、u = 1 は入らない: 重なった縁 x = 1 は入る
        case("⦃(u^(2),v)∣-1<=u<1,0<=v<=1⦄", &[("(0,1/2)", true), ("(1,1/2)", true), ("(1,1)", true), ("(1/4,0)", true)]),
        case("⦃(u^(2),v)∣0<u<=1,0<=v<=1⦄", &[("(0,1/2)", false), ("(1,1/2)", true), ("(0,0)", false), ("(0,1)", false)]).holes(2),
        // 1 つの辺が 1 点につぶれる三角形 (u, uv)
        case("⦃(u,u v)∣0<u<=1,0<=v<=1⦄", &[("(0,0)", false), ("(1/2,0)", true), ("(1/2,1/2)", true), ("(1,1/2)", true)]).holes(1),
        case("⦃(u,u v)∣0<=u<=1,0<=v<1⦄", &[("(0,0)", true), ("(1/2,0)", true), ("(1/2,1/2)", false), ("(1,1/2)", true), ("(1,1)", false)]).holes(1).marks(1),
        // 1 対 1 の曲がった写像: (u, v + u²)
        case("⦃(u,v+u^(2))∣0<=u<=1,0<=v<1⦄", &[("(0,1/2)", true), ("(1/2,1/4)", true), ("(1/2,5/4)", false), ("(1,3/2)", true), ("(0,1)", false), ("(1,2)", false)]).holes(2),
        // 指数: 円環 e⁰ ≤ |w| < … の内側だけ見る。u ≤ 0 は、原点を除いた円板（原点は、どの (u, v) からも来ない）
        case("⦃(2^(u)cos(v),2^(u)sin(v))∣0<=u<1,0<=v<=2π⦄", &[("(1,0)", true), ("(-1,0)", true), ("(2,0)", false), ("(6/5,8/5)", false)]),
        // 領域が三角形
        case("⦃(a^(2)+b,b)∣0<=a,0<=b,a+b<1⦄", &[("(1,0)", false), ("(1/4,0)", true), ("(1/2,1/2)", true)]).holes(2),
        // 点を除いた領域の像
        case("⦃(u,v+u^(2))∣0<=u<=2,0<=v<=1,(u,v)≠(1,1/2)⦄", &[("(1,3/2)", false), ("(1,2)", true), ("(0,1/2)", true)]).holes(1),
    ]);
}

/// 縁の無い所に線を引かない: 塗りの中を通る縁の像（二重に重なる所の、片方の縁）
#[test]
fn hidden_edges_are_not_drawn() {
    // −1 ≤ u ≤ 2 の u² は [0,4]。u = −1 の辺の像 x = 1 は、内側
    let s = Sets::new();
    let pic = picture(s.mesh("⦃(u^(2),v)∣-1<u<=2,0<=v<=1⦄"));
    for y in [0.2, 0.5, 0.8] {
        assert_eq!(drawn(&pic, [1.0, y]), None);
    }
    assert_eq!(drawn(&pic, [4.0, 0.5]), Some(true));
    // 帯が自分の上を 2 周する: 継ぎ目は出ない
    let pic = picture(s.mesh("⦃(r cos(t),r sin(t))∣1<=r<=2,0<=t<=4π⦄"));
    assert_eq!(drawn(&pic, [1.5, 0.0]), None);
    assert_eq!(drawn(&pic, [0.0, 2.0]), Some(true));
}

/// 細かさ・大きさを変えても、つぶれる辺（r = 0）の点に余分な ○ を付けない
#[test]
fn collapsed_sides_have_no_false_marks() {
    for n in [60, 80, 100, 128, 160, 200] {
        for (set, holes) in [
            ("⦃(r cos(t),r sin(t))∣0<=r<=1,0<=t<=2π⦄", 0),
            ("⦃(3+r cos(t),2r sin(t)-1)∣0<=r<2,0<=t<2π⦄", 0),
            ("⦃(r cos(t),r sin(t))∣0<r<=1,0<=t<=2π⦄", 1),
            ("⦃(3+r cos(t),2r sin(t)-1)∣0<r<2,0<=t<=2π⦄", 1),
            ("⦃(u,u v)∣0<=u<=1,0<=v<=1⦄", 0),
        ] {
            let pic = picture(Sets::new().fineness(n).mesh(set));
            assert_eq!((pic.2.len() / 3, pic.3.len() / 3), (holes, 0), "{set}（細かさ {n}）: {:?} {:?}", pic.2, pic.3);
        }
    }
}

/// 動かしている間（粗い）と止まった後で、縁の種類が同じ
#[test]
fn sliders_keep_the_kinds() {
    for a in [0.5, 0.75, 1.0, 1.3] {
        let s = Sets::new().slider("a", a);
        let pic = picture(s.mesh("⦃(r cos(t),r sin(t))∣a<r<=2,0<=t<=2π⦄"));
        assert_eq!((drawn(&pic, [a, 0.0]), drawn(&pic, [0.0, -a]), drawn(&pic, [2.0, 0.0])), (Some(false), Some(false), Some(true)), "a = {a}");
        assert!(pic.2.is_empty() && pic.3.is_empty(), "a = {a}: 印は無い {:?} {:?}", pic.2, pic.3);
    }
}

/// 折り目が像の縁になるもの・円板や三角形を写すもの・決めた関数の像
#[test]
fn bent_images_of_other_regions() {
    check(&[
        // z²: 開いた円板は開いた円板に 2 重に重なる
        case("⦃(x^(2)-y^(2),2x y)∣x^(2)+y^(2)<1⦄", &[("(1,0)", false), ("(3/5,4/5)", false), ("(-1,0)", false)]),
        // z² で上半分の閉じた円板: 全体の円板になり、縁は全部入る（切れ目も出ない）
        case("⦃(x^(2)-y^(2),2x y)∣x^(2)+y^(2)<=1,y>=0⦄", &[("(1,0)", true), ("(3/5,-4/5)", true)]),
        // 縁の無い上半分 y > 0 では、正の横軸に写る所が抜ける
        case("⦃(x^(2)-y^(2),2x y)∣x^(2)+y^(2)<=1,y>0⦄", &[("(1/2,0)", false), ("(1/4,0)", false), ("(3/5,4/5)", true), ("(1,0)", false), ("(0,0)", false)]).holes(1),
        // 1/z: 円環 1 < |z| ≤ 2 は 1/2 ≤ |w| < 1
        case("⦃((x)/(x^(2)+y^(2)),(-y)/(x^(2)+y^(2)))∣1<x^(2)+y^(2)<=4⦄", &[("(1,0)", false), ("(1/2,0)", true), ("(3/10,2/5)", true), ("(3/5,4/5)", false)]),
        // 和と積 (u+v, uv): 折り目 u = v が放物線 y = x²/4 に写る。v = 1 の辺が入るので、右下の線も入る。(2,1) だけ抜ける
        case("⦃(u+v,u v)∣0<=u<1,0<=v<=1⦄", &[("(1,1/4)", true), ("(3/2,1/2)", true), ("(1/2,0)", true), ("(1,0)", true), ("(2,1)", false)]).holes(1),
        case("⦃(u+v,u v)∣0<=u<1,0<=v<1⦄", &[("(1,1/4)", true), ("(3/2,1/2)", false), ("(1/2,0)", true), ("(1,0)", false), ("(2,1)", false)]).holes(2),
        // 決めた関数による像
        Case { defs: &["f(x,y)=(x^(2),y)", "A=⦃(x,y)∣0<x<=2,0<=y<1⦄"], ..case("f(A)", &[("(4,1/2)", true), ("(0,1/2)", false), ("(1,0)", true), ("(1,1)", false)]).holes(2) },
        // 文字の名前を替えても同じ
        case("⦃(s cos(φ),s sin(φ))∣1<s<=2,0<=φ<=2π⦄", &[("(1,0)", false), ("(2,0)", true)]),
        // つながらない 2 つの領域の像
        case("⦃(r cos(t),r sin(t))∣0<=t<=2π,(0<=r<1∨2<=r<=3)⦄", &[("(1,0)", false), ("(2,0)", true), ("(3,0)", true)]),
    ]);
}

/// 像の縁を足した行の時間（区切りの静かなときに `node scripts/timing.mjs`）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn bent_images_are_fast() {
    let s = Sets::new();
    for set in ["⦃(r cos(t),r sin(t))∣1<r<=2,0<=t<=2π⦄", "⦃(u^(2),v)∣-1<u<1,0<=v<=1⦄", "⦃(u+v,u v)∣0<=u<1,0<=v<=1⦄", "⦃(x^(2)-y^(2),2x y)∣x^(2)+y^(2)<1⦄"] {
        let t = std::time::Instant::now();
        s.mesh(set);
        let ms = t.elapsed().as_millis();
        println!("{ms} ms: {set}");
        assert!(ms < 400, "{ms} ms: {set}");
    }
}
