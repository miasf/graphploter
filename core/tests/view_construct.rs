//! 点の計算の作図（文書 33 の TS5）: 途中の点・補助線・札。答えは手計算。
//! 専用の名前の行と、教科書の定義をそのまま書いた行が、同じ絵になることを確かめる

#[path = "common/view.rs"]
#[allow(dead_code)]
mod view;

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::scene::{Layer, Role, Scene, P3};
use graph_core::views::look;
use view::points;

/// 図 1 枚: 定義の行と、スライダー
#[derive(Clone)]
struct Fig {
    rows: Vec<String>,
    params: Vec<(String, f64)>,
    flat: bool,
    settings: String,
}

impl Fig {
    fn new(rows: &[&str]) -> Fig {
        Fig { rows: rows.iter().map(|r| r.to_string()).collect(), params: Vec::new(), flat: true, settings: "build=true".into() }
    }

    fn param(mut self, name: &str, v: f64) -> Fig {
        self.params.retain(|p| p.0 != name);
        self.params.push((name.into(), v));
        self
    }

    fn solid(mut self) -> Fig {
        self.flat = false;
        self
    }

    fn set(mut self, line: &str) -> Fig {
        self.settings.push_str(&format!("\n{line}"));
        self
    }

    /// 行に重ねた絵と、使ったスライダー（画面と同じく、一般の定義を具体化してから読む）
    fn read(&self, row: &str) -> (Option<Scene>, Vec<String>) {
        let params: Params = self.params.iter().map(|(n, v)| (n.clone(), (*v).into())).collect();
        let mut rows = [row.to_string()];
        let mut all = self.rows.clone();
        if !all.iter().any(|r| r == row) {
            all.push(row.into());
        }
        let _defs = graph_core::generic::install(&all.join("\n"), &mut rows, &params).unwrap_or_else(|e| panic!("{row}: {e}"));
        let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
        let l = look(&rows[0], &params, &Space::standard(), view, self.flat, &self.settings).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(!l.kind.contains('◇') && !l.kind.contains('ǀ'), "{row}: {}", l.kind);
        (l.over, l.used_params)
    }

    fn scene(&self, row: &str) -> Scene {
        self.read(row).0.unwrap_or_else(|| panic!("{row} に重ねた絵が無い"))
    }

    /// 札の文（並べ替えたもの）
    fn tags(&self, row: &str) -> Vec<String> {
        let mut v: Vec<String> = self.scene(row).labels.iter().map(|l| l.text.clone()).collect();
        v.sort();
        v
    }

    /// 札の付いた点の座標
    fn at(&self, row: &str, tag: &str) -> P3 {
        let s = self.scene(row);
        s.labels.iter().find(|l| l.text == tag).unwrap_or_else(|| panic!("{row}: 札 {tag} が無い: {:?}", s.labels)).at
    }
}

type Seg = ([i64; 3], [i64; 3]);

fn round(p: P3) -> [i64; 3] {
    p.map(|v| (v * 1e6).round() as i64)
}

/// 層の線分（向きと順によらない形で）
fn segments(layers: &[Layer], role: Role) -> Vec<Seg> {
    let mut out = Vec::new();
    for l in layers.iter().filter(|l| l.role == role) {
        for w in points(l).windows(2) {
            if w.iter().flatten().all(|v| v.is_finite()) {
                let (a, b) = (round(w[0]), round(w[1]));
                out.push(if a <= b { (a, b) } else { (b, a) });
            }
        }
    }
    out.sort_unstable();
    out
}

/// 期待する線分（平面の点の組）
fn segs(list: &[([f64; 2], [f64; 2])]) -> Vec<Seg> {
    let mut out: Vec<Seg> = list
        .iter()
        .map(|(a, b)| {
            let (a, b) = (round([a[0], a[1], 0.0]), round([b[0], b[1], 0.0]));
            if a <= b { (a, b) } else { (b, a) }
        })
        .collect();
    out.sort_unstable();
    out
}

/// 札のほかの全部
fn picture(s: &Scene) -> (Vec<Seg>, Vec<Seg>, Vec<[i64; 3]>) {
    let mut dots: Vec<[i64; 3]> = s.points.iter().flat_map(|l| points(l).into_iter().map(round)).collect();
    dots.sort_unstable();
    (segments(&s.lines, Role::Aux), segments(&s.lines, Role::Faint), dots)
}

fn near(got: P3, want: [f64; 3]) {
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-9), "{got:?}（期待 {want:?}）");
}

const POINTS: [&str; 4] = ["A=(0,0)", "B=(4,2)", "C=(1,5)", "D=(-3,1)"];

fn plane(more: &[&str]) -> Fig {
    let rows: Vec<&str> = POINTS.iter().chain(more).copied().collect();
    Fig::new(&rows)
}

/// スイッチが切ってあれば、何も重ねない。点でない行・数だけの点の行にも重ねない
#[test]
fn only_switched_point_rows() {
    let mut f = plane(&["M(A,B)=((A+B)/(2))"]);
    f.settings = String::new();
    assert!(f.read("M(A,B)").0.is_none());
    f.settings = "build=true".into();
    assert!(f.read("y=x^(2)").0.is_none());
    assert!(f.read("@dist (A,B)").0.is_none());
    assert!(f.read("M(A,B)").0.is_some());
}

/// 中点の中点: 途中の点 M(A, B) = (2, 1) と、線分 AB・線分 M(A,B)C
#[test]
fn midpoint_of_midpoint() {
    let f = plane(&["M(P,Q)=((P+Q)/(2))"]);
    for row in ["M(M(A,B),C)", "P=M(M(A,B),C)"] {
        let s = f.scene(row);
        near(f.at(row, "M(A, B)"), [2.0, 1.0, 0.0]);
        assert_eq!(segments(&s.lines, Role::Aux), segs(&[([0.0, 0.0], [4.0, 2.0]), ([2.0, 1.0], [1.0, 5.0])]), "{row}");
        // 途中の点は A・B・C と M(A,B)。行の点そのもの (1.5, 3) は、行の絵が描く
        assert_eq!(picture(&s).2.len(), 4, "{row}");
    }
    assert_eq!(f.tags("P=M(M(A,B),C)"), ["A", "B", "C", "M(A, B)", "P"]);
    near(f.at("P=M(M(A,B),C)", "P"), [1.5, 3.0, 0.0]);
}

/// 専用の名前・自作の関数・成分で書いた定義・定義の式そのままが、同じ絵
#[test]
fn the_same_picture_however_it_is_written() {
    let f = plane(&[
        "M(P,Q)=((P+Q)/(2))",
        "K(p,q)=(((p_1+q_1)/(2)),((p_2+q_2)/(2)))",
        "J(U,V)=U+((1)/(2))(V-U)",
        "T(A,B,C)=((A+B+C)/(3))",
        "W(A,B,m,n)=((nA+mB)/(m+n))",
        "H(P,Q,t)=(1-t)P+tQ",
        "F(P,A,B)=A+(((P-A)*(B-A))/(abs(B-A)^(2)))(B-A)",
        "S(P,A)=2A-P",
        "R(P,A,B)=2F(P,A,B)-P",
        "L(P,A,s)=(A_1+(P_1-A_1)cos(s)-(P_2-A_2)sin(s),A_2+(P_1-A_1)sin(s)+(P_2-A_2)cos(s))",
    ]);
    for group in [
        &["@mid (A,B)", "M(A,B)", "K(A,B)", "J(A,B)", "((A+B)/(2))", "(((A_1+B_1)/(2)),((A_2+B_2)/(2)))", "@divide (A,B,1,1)", "H(A,B,((1)/(2)))"][..],
        &["@mid (@mid (A,B),C)", "M(M(A,B),C)", "K(K(A,B),C)", "J(M(A,B),C)", "((M(A,B)+C)/(2))"],
        &["@centroid (A,B,C)", "T(A,B,C)", "((A+B+C)/(3))", "((1)/(3))A+((1)/(3))B+((1)/(3))C"],
        &["@divide (A,B,1,3)", "W(A,B,1,3)", "((3A+1B)/(1+3))", "H(A,B,0.25)"],
        &["@divide (A,C,3,-1)", "W(A,C,3,-1)", "H(A,C,1.5)"],
        &["@reflect (C,B)", "S(C,B)", "2B-C"],
        &["@foot (C,A,B)", "F(C,A,B)"],
        &["@rotate (C,B,((pi)/(3)))", "L(C,B,((pi)/(3)))"],
    ] {
        let want = picture(&f.scene(group[0]));
        assert!(!want.0.is_empty(), "{}", group[0]);
        for row in &group[1..] {
            assert_eq!(picture(&f.scene(row)), want, "{row} と {}", group[0]);
        }
    }
    // 線対称は、垂線の足を途中に使う書き方でも、辺は同じ
    let main = |row: &str| segments(&f.scene(row).lines, Role::Aux);
    assert_eq!(main("@reflect (C,A,B)").len(), 4);
    assert!(main("R(C,A,B)").len() >= 3);
}

/// 引数を数と見ると読めない定義 F(P, A, B) = A + … (P − A)·(B − A) … にも、点を渡せる（前は行そのものが誤りだった）
#[test]
fn definitions_that_need_points() {
    let f = plane(&["F(P,A,B)=A+(((P-A)*(B-A))/(abs(B-A)^(2)))(B-A)", "R(P,A,B)=2F(P,A,B)-P"]);
    // C(1,5) から y = x/2 への垂線の足は (2.8, 1.4)、対称点は (4.6, −2.2)。t = (4 + 10)/20
    near(f.at("Q=F(C,A,B)", "Q"), [2.8, 1.4, 0.0]);
    near(f.at("Q=R(C,A,B)", "Q"), [4.6, -2.2, 0.0]);
    near(f.at("Q=R(C,A,B)", "F(C, A, B)"), [2.8, 1.4, 0.0]);
}

/// 重心は 3 辺と、頂点から向かいの辺の中点への線
#[test]
fn centroid_has_sides_and_medians() {
    let f = plane(&["G(P,Q,R)=((P+Q+R)/(3))"]);
    let s = f.scene("G(A,B,D)");
    let (a, b, d) = ([0.0, 0.0], [4.0, 2.0], [-3.0, 1.0]);
    assert_eq!(segments(&s.lines, Role::Aux), segs(&[(a, b), (b, d), (d, a)]));
    assert_eq!(segments(&s.lines, Role::Faint), segs(&[(a, [0.5, 1.5]), (b, [-1.5, 0.5]), (d, [2.0, 1.0])]));
    // うすい補助線は ⚙ で消せる
    assert!(segments(&f.clone().set("buildfaint=false").scene("G(A,B,D)").lines, Role::Faint).is_empty());
    assert!(f.clone().set("buildtags=false").scene("G(A,B,D)").labels.is_empty());
}

/// 自作の関数の本体の中の呼び出しと、名前の付いた点の定義の中も、途中の点
#[test]
fn inside_the_definitions() {
    // 中線を 2 : 1 に分ける点。本体の M(P,Q)
    let f = plane(&["M(P,Q)=((P+Q)/(2))", "H(P,Q,t)=(1-t)P+tQ", "G(P,Q,R)=H(R,M(P,Q),((2)/(3)))", "N=M(A,B)"]);
    let row = "G(A,B,C)";
    near(f.at(row, "M(A, B)"), [2.0, 1.0, 0.0]);
    assert_eq!(segments(&f.scene(row).lines, Role::Aux), segs(&[([0.0, 0.0], [4.0, 2.0]), ([1.0, 5.0], [2.0, 1.0])]));
    // N を通しても線は同じで、札は N
    assert_eq!(picture(&f.scene("M(N,C)")), picture(&f.scene("M(M(A,B),C)")));
    assert_eq!(f.tags("M(N,C)"), ["A", "B", "C", "M(N, C)", "N"]);
}

/// 射影: u から直線 Ov への垂線と、直角の印。縦に並べたベクトルでも、名前の代わりに式でも
#[test]
fn projection_is_the_foot_on_the_line_through_the_origin() {
    let f = Fig::new(&["u=(1,3)", "v=(4,0)", "p(u,v)=((u*v)/(v*v))v", "a= ⟦1;3⟧", "b= ⟦4;0⟧"]);
    let want = segs(&[
        ([0.0, 0.0], [4.0, 0.0]),
        ([1.0, 3.0], [1.0, 0.0]),
        // 直角の印: 図の大きさ（u と v の間 √18）の 4%
        ([1.0 + 0.04 * 18f64.sqrt(), 0.0], [1.0 + 0.04 * 18f64.sqrt(), 0.04 * 18f64.sqrt()]),
        ([1.0 + 0.04 * 18f64.sqrt(), 0.04 * 18f64.sqrt()], [1.0, 0.04 * 18f64.sqrt()]),
    ]);
    for row in ["((u*v)/(v*v))v", "p(u,v)", "p(a,b)", "@foot (u,(0,0),v)"] {
        let s = f.scene(row);
        assert_eq!(segments(&s.lines, Role::Aux), want, "{row}");
    }
    assert!(f.tags("p(u,v)").contains(&"O".to_string()));
}

/// 和と差は、原点を頂点にした平行四辺形。3 点 A+B−C は、C の向かいの頂点
#[test]
fn sums_are_parallelograms() {
    let f = Fig::new(&["A=(3,1)", "B=(1,2)", "C=(-1,1)"]);
    let (o, a, b, c) = ([0.0, 0.0], [3.0, 1.0], [1.0, 2.0], [-1.0, 1.0]);
    let main = |row: &str| segments(&f.scene(row).lines, Role::Aux);
    assert_eq!(main("A+B"), segs(&[(o, a), (o, b), (a, [4.0, 3.0]), (b, [4.0, 3.0])]));
    assert_eq!(main("A-B"), segs(&[(o, b), (b, a), (a, [2.0, -1.0]), (o, [2.0, -1.0])]));
    assert_eq!(main("A+B-C"), segs(&[(c, a), (c, b), (a, [5.0, 2.0]), (b, [5.0, 2.0])]));
    // 2A は、直線 OA の上
    assert_eq!(main("2A"), segs(&[(o, a), (a, [6.0, 2.0])]));
    // 決まった分だけ動かした点は、もとの点から
    assert_eq!(main("A+(1,0)"), segs(&[(a, [4.0, 1.0])]));
}

/// 三角形の中心と、2 直線の交点
#[test]
fn centers_and_intersections() {
    // 直角三角形 3-4-5: 外心は斜辺の中点 (2, 1.5)・垂心は直角の頂点・内心は (1, 1)
    let f = Fig::new(&["A=(0,0)", "B=(4,0)", "C=(0,3)", "D=(4,4)", "E=(1,-1)"]);
    let sides = segs(&[([0.0, 0.0], [4.0, 0.0]), ([4.0, 0.0], [0.0, 3.0]), ([0.0, 3.0], [0.0, 0.0])]);
    for (row, radius, [x, y]) in [("@circumcenter (A,B,C)", 2.5, [2.0, 1.5]), ("@incenter (A,B,C)", 1.0, [1.0, 1.0])] {
        let s = f.scene(row);
        assert_eq!(segments(&s.lines, Role::Aux), sides, "{row}");
        let circle: Vec<P3> = s.lines.iter().filter(|l| l.role == Role::Faint).flat_map(points).filter(|p| ((p[0] - x).hypot(p[1] - y) - radius).abs() < 1e-9).collect();
        assert!(circle.len() >= 97, "{row}: {}", circle.len());
    }
    assert_eq!(segments(&f.scene("@orthocenter (A,B,C)").lines, Role::Aux), sides);
    // AD: y = x と EB: 3y = x − 4 の交点 (−2, −2)。辺の外なので、うすい延長が付く
    let s = f.scene("@meet (A,D,E,B)");
    assert_eq!(segments(&s.lines, Role::Aux), segs(&[([0.0, 0.0], [4.0, 4.0]), ([1.0, -1.0], [4.0, 0.0])]));
    assert_eq!(segments(&s.lines, Role::Faint), segs(&[([0.0, 0.0], [-2.0, -2.0]), ([1.0, -1.0], [-2.0, -2.0])]));
}

/// 空間: 2 変数でも 3 成分でも。四面体の重心は 6 辺
#[test]
fn space() {
    let f = Fig::new(&["A=(0,0,0)", "B=(2,0,0)", "C=(0,2,0)", "D=(0,0,4)", "M(P,Q)=((P+Q)/(2))", "K(p,q)=(((p_1+q_1)/(2)),((p_2+q_2)/(2)),((p_3+q_3)/(2)))"]).solid();
    near(f.at("M(M(A,B),D)", "M(A, B)"), [1.0, 0.0, 0.0]);
    let want = picture(&f.scene("@mid (@mid (B,C),D)"));
    assert_eq!(want.0.len(), 2);
    assert_eq!(picture(&f.scene("M(M(B,C),D)")), want);
    assert_eq!(picture(&f.scene("K(K(B,C),D)")), want);
    assert_eq!(segments(&f.scene("((A+B+C+D)/(4))").lines, Role::Aux).len(), 6);
    // 外心も 3 点の平面の中で
    assert_eq!(segments(&f.scene("@circumcenter (B,C,D)").lines, Role::Aux).len(), 3);
}

/// 点が重なる: 札を 1 つにまとめ、長さの無い線を描かない
#[test]
fn coincident_points_share_a_label() {
    let f = Fig::new(&["A=(-8,1)", "B=(-8,1)", "C=(8,1)", "M(P,Q)=((P+Q)/(2))"]);
    let s = f.scene("Q=M(M(A,B),C)");
    assert_eq!(f.tags("Q=M(M(A,B),C)"), ["A = B = M(A, B)", "C", "Q"]);
    assert_eq!(segments(&s.lines, Role::Aux), segs(&[([-8.0, 1.0], [8.0, 1.0])]));
    // 全部が 1 点でも落ちない
    let one = Fig::new(&["A=(1,1)", "B=(1,1)", "C=(1,1)", "G(P,Q,R)=((P+Q+R)/(3))"]);
    assert!(one.scene("G(A,B,C)").lines.is_empty());
}

/// 一直線: 重なる辺は 1 本に、つぶれた三角形に中線を描かない
#[test]
fn collinear_points_draw_one_line() {
    let f = Fig::new(&["A=(0,0)", "B=(1,1)", "C=(4,4)", "G(P,Q,R)=((P+Q+R)/(3))", "M(P,Q)=((P+Q)/(2))"]);
    let long = segs(&[([0.0, 0.0], [4.0, 4.0])]);
    for row in ["G(A,B,C)", "@centroid (A,B,C)", "M(M(A,C),B)", "@circumcenter (A,B,C)"] {
        // 外心は、一直線なら値が無い（行は点を描かない）
        if row.contains("circum") {
            continue;
        }
        let s = f.scene(row);
        assert_eq!(segments(&s.lines, Role::Aux), long, "{row}");
        assert!(segments(&s.lines, Role::Faint).is_empty(), "{row}");
    }
}

/// 深い合成: 札は短いまま番号に分かれ、重なる札は隠して、いくつ隠したかを言う
#[test]
fn deep_compositions_stay_readable() {
    let f = plane(&["M(P,Q)=((P+Q)/(2))"]);
    let row = "Z=M(M(M(A,B),C),D)";
    assert_eq!(f.tags(row), ["A", "B", "C", "D", "Z", "① M(A, B)", "② M(①, C)"]);
    let mut deep = "A".to_string();
    for _ in 0..40 {
        deep = format!("M({deep},B)");
    }
    let s = f.scene(&deep);
    assert!(s.labels.iter().all(|l| l.text.chars().count() <= 40), "{:?}", s.labels);
    assert!(s.labels.len() < 12 && s.notes.iter().any(|n| n.contains("隠しています")), "{:?} {:?}", s.labels.len(), s.notes);
    // 全部 AB の上なので、線は 1 本
    assert_eq!(segments(&s.lines, Role::Aux), segs(&[([0.0, 0.0], [4.0, 2.0])]));
    // 同じ計算は 1 回だけ（2 の 30 乗回にならない）
    let mut twice = "M(A,C)".to_string();
    for _ in 0..12 {
        twice = format!("M({twice},{twice})");
    }
    assert_eq!(picture(&f.scene(&twice)).2.len(), 2);
}

/// 自分を使い続ける定義では、止まる（行そのものが誤りなので、重ねる絵だけを見る口は無い）
#[test]
fn values_that_do_not_exist() {
    // 平行な 2 直線の交点は無い。途中の点と線は残る
    let f = Fig::new(&["A=(0,-6)", "B=(4,0)", "C=(0,6)", "D=(k,6)", "M(P,Q)=((P+Q)/(2))"]).param("k", 4.0);
    let s = f.read("@meet (M(A,C),B,C,D)").0.expect("途中の点は描く");
    assert!(s.labels.iter().any(|l| l.text == "M(A, C)"));
}

/// 頂点のスライダーを動かすと、途中の点と線も動く。使ったスライダーに数える
#[test]
fn sliders_move_everything() {
    let f = Fig::new(&["A=(a,b)", "B=(4,0)", "C=(0,4)", "M(P,Q)=((P+Q)/(2))", "W(A,B,m,n)=((nA+mB)/(m+n))"]).param("a", 0.0).param("b", 0.0).param("m", 1.0);
    near(f.at("M(M(A,B),C)", "M(A, B)"), [2.0, 0.0, 0.0]);
    let moved = f.clone().param("a", -2.0).param("b", 2.0);
    near(moved.at("M(M(A,B),C)", "M(A, B)"), [1.0, 1.0, 0.0]);
    assert_eq!(moved.read("M(M(A,B),C)").1, ["a", "b"]);
    // 比のスライダー m : 1
    let row = "M(W(A,B,m,1),C)";
    near(f.at(row, "① W(A, B, m, 1)"), [2.0, 0.0, 0.0]);
    near(f.clone().param("m", 3.0).at(row, "① W(A, B, m, 1)"), [3.0, 0.0, 0.0]);
    assert_eq!(f.read(row).1, ["a", "b", "m"]);
}

/// 引数の名前が、ほかの点・スライダー・座標と同じでも取り違えない
#[test]
fn names_do_not_clash() {
    // 定義の文字 A・B と、点 A・B を逆に渡す
    let f = plane(&["H(A,B)=((2A+B)/(3))"]);
    near(f.at("Q=H(B,D)", "Q"), [5.0 / 3.0, 5.0 / 3.0, 0.0]);
    assert_eq!(segments(&f.scene("H(B,D)").lines, Role::Aux), segs(&[([4.0, 2.0], [-3.0, 1.0])]));
    // 番号つきの点の名前
    let g = Fig::new(&["P_1=(0,0)", "P_2=(2,2)", "M(U,V)=((U+V)/(2))", "M_1=M(P_1,P_2)"]);
    assert_eq!(g.tags("M(M_1,P_2)"), ["M(M₁, P₂)", "M₁", "P₁", "P₂"]);
}

/// 組をそのまま渡した点は、点だけ（札は、それを使った計算に出る）
#[test]
fn literal_points() {
    let f = Fig::new(&["M(P,Q)=((P+Q)/(2))", "K(p,q)=(((p_1+q_1)/(2)),((p_2+q_2)/(2)))"]);
    for row in ["M(M((0,0),(4,2)),(1,5))", "K(K((0,0),(4,2)),(1,5))"] {
        let s = f.scene(row);
        assert_eq!(segments(&s.lines, Role::Aux), segs(&[([0.0, 0.0], [4.0, 2.0]), ([2.0, 1.0], [1.0, 5.0])]), "{row}");
        assert_eq!(picture(&s).2.len(), 4, "{row}");
    }
}

/// 軌跡の行: いつもの「作図の線」に、自作の関数の線も入る（専用の名前と同じ）。⚙ を入れれば途中の点も
#[test]
fn locus_rows() {
    let rows = ["A=(2,0)", "P=(cos(t),sin(t))", "C=(0,3)", "M(U,V)=((U+V)/(2))", "N=M(A,P)", "L= @mid (A,P)"];
    let f = Fig::new(&rows).param("t", 0.0);
    let links = |row: &str| {
        let params: Params = [("t".to_string(), 0.0.into())].into_iter().collect();
        let mut own = [row.to_string()];
        let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        let graph_core::equation::Plot::Locus(l) = look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap().plot else { panic!("{row}") };
        l.segment_names()
    };
    assert_eq!(links("@locus (L,t)"), ["AP"]);
    assert_eq!(links("@locus (N,t)"), ["AP"]);
    assert_eq!(links("@locus (M(A,P),t)"), ["AP"]);
    let s = f.scene("@locus (M(M(A,P),C),t)");
    assert!(s.labels.iter().any(|l| l.text == "M(A, P)" && (l.at[0] - 1.5).abs() < 1e-9), "{:?}", s.labels);
}
