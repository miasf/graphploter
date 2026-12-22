//! 図形を覆うマス `cells(S, h)`（文書 25 の FV13）のテスト。中身は `core/src/views/cells.rs`。答えは手で計算した値。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_cells)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::boxdim::box_dimension_segments;
use graph_core::scene::{Part, Role, Scene, Target};
use std::f64::consts::PI;
use view::Sheet;

/// コマ 1 つの文から読んだもの
#[derive(Debug, Clone, Copy, PartialEq)]
struct Step {
    h: f64,
    /// 中のマス・境目のマスの数
    inside: f64,
    edge: f64,
    /// 文に出ている挟み
    lo: f64,
    hi: f64,
}

impl Step {
    /// 数から計算した挟み（面積）
    fn area(&self) -> (f64, f64) {
        (self.inside * self.h * self.h, (self.inside + self.edge) * self.h * self.h)
    }
    fn width(&self) -> f64 {
        self.edge * self.h * self.h
    }
}

fn number(s: &str) -> f64 {
    let t: String = s.trim().chars().filter(|c| *c != ',').map(|c| if c == '−' { '-' } else { c }).collect();
    t.parse().unwrap_or_else(|_| panic!("数でない: {s}"))
}

/// コマの文 `1 辺 0.5: 6.75 ≤ 面積 ≤ 11.25（中 27 個・境目 18 個）`・`1 辺 0.25: 面積 = 1（…）`・`…: 面積の見積もり 6.7 〜 11.3（…）` を読む
fn steps(s: &Scene) -> Vec<Step> {
    let f = s.frames.as_ref().expect("コマがある");
    f.texts
        .iter()
        .zip(&f.times)
        .map(|(t, &h)| {
            let (_, rest) = t.split_once(": ").unwrap_or_else(|| panic!("{t}"));
            let (bounds, counts) = rest.split_once('（').unwrap();
            let (a, b) = counts.trim_end_matches('）').split_once('・').unwrap();
            let count = |x: &str, head: &str| number(x.strip_prefix(head).unwrap().strip_suffix(" 個").unwrap());
            let (lo, hi) = if let Some((_, v)) = bounds.split_once(" = ") {
                (number(v), number(v))
            } else if let Some((_, v)) = bounds.split_once("見積もり ") {
                let (a, b) = v.split_once(" 〜 ").unwrap();
                (number(a), number(b))
            } else {
                let v: Vec<&str> = bounds.split(" ≤ ").collect();
                (number(v[0]), number(v[2]))
            };
            Step { h, inside: count(a, "中 "), edge: count(b, "境目 "), lo, hi }
        })
        .collect()
}

fn proved(s: &Scene) -> bool {
    let yes = s.notes.iter().any(|n| n.contains("証明つき"));
    let guess = s.notes.iter().any(|n| n.contains("見積もり"));
    assert_ne!(yes, guess, "{:?}", s.notes);
    let texts = &s.frames.as_ref().unwrap().texts;
    assert!(texts.iter().all(|t| t.contains("見積もり") == guess), "{texts:?}");
    yes
}

/// 集合 S を h で測ったコマ
fn measure(set: &str, h: f64) -> Vec<Step> {
    let s = Sheet::new(&[&format!("S={set}"), "{cells} (S,h)"]).param("h", h).scene(1);
    assert!(proved(&s), "{set}: {:?}", s.notes);
    steps(&s)
}

/// 面積（か長さ）v を、どのコマの文も挟む。下は減らず、上は増えない
fn brackets(list: &[Step], v: f64) {
    for t in list {
        assert!(t.lo <= v && v <= t.hi, "{v} を挟まない: {t:?}");
    }
    for w in list.windows(2) {
        assert_eq!(w[1].h, w[0].h / 2.0);
        assert!(w[1].inside >= 4.0 * w[0].inside, "中が減った: {w:?}");
        assert!(w[1].inside + w[1].edge <= 4.0 * (w[0].inside + w[0].edge), "外が減った: {w:?}");
        assert!(w[1].lo >= w[0].lo - 1e-9 && w[1].hi <= w[0].hi + 1e-9, "{w:?}");
    }
}

const ELLIPSE: &str = "⦃(x,y)∣x^(2)+2y^(2)<=4⦄";

#[test]
fn ellipse_is_squeezed_and_the_gap_halves() {
    let area = 2.0 * 2f64.sqrt() * PI;
    for h in [1.0, 0.5, 0.3, 0.1, 0.07] {
        let l = measure(ELLIPSE, h);
        assert_eq!(l.len(), 7);
        brackets(&l, area);
        for w in l.windows(2).skip(if h > 0.2 { 2 } else { 0 }) {
            let r = w[1].width() / w[0].width();
            assert!((0.4..0.6).contains(&r), "幅の比 {r}: {w:?}");
        }
        assert!(l[6].width() < 0.15 * area * h, "{l:?}");
    }
}

#[test]
fn disc_of_radius_two_counted_by_hand() {
    // 第 1 象限で、右上の角が円の中: (0,0) だけ。左下の角が円の中で右上の角が外: (0,1)・(1,0)・(1,1)
    for set in ["⦃(x,y)∣x^(2)+y^(2)<=4⦄", "⦃(x,y)∣x^(2)+y^(2)<4⦄", "⦃(x,y)∣sqrt(x^(2)+y^(2))<=2⦄", "⦃(x,y)∣((x^(2)+y^(2))/(4))<=1⦄"] {
        let l = measure(set, 1.0);
        assert_eq!((l[0].inside, l[0].edge), (4.0, 12.0), "{set}");
        // 1 辺 1/2: 列 k の右上の角 (k+1)² + (l+1)² ≤ 16 は 3+3+2+0 = 8 個、左下の角 k² + l² < 16 は 4+4+4+3 = 15 個
        assert_eq!((l[1].inside, l[1].edge), (32.0, 28.0), "{set}");
        brackets(&l, 4.0 * PI);
    }
}

#[test]
fn unit_square_on_the_grid_is_exact() {
    for (set, h) in [("⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄", 0.25), ("⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄", 0.1), ("⦃(x,y)∣0<x<1,0<y<1⦄", 0.2), ("⦃(x,y)∣max(abs(x-0.5),abs(y-0.5))<=0.5⦄", 0.5)] {
        for t in measure(set, h) {
            assert_eq!((t.inside, t.edge), ((1.0 / t.h).powi(2).round(), 0.0), "{set} {t:?}");
            assert_eq!((t.lo, t.hi), (1.0, 1.0));
        }
    }
}

#[test]
fn unit_square_off_the_grid() {
    // 1 辺 0.3: 列 0〜2 が中（0.9 ≤ 1）、列 3 は 0.9〜1.2 で境目。中 9、境目 16 − 9 = 7
    let l = measure("⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄", 0.3);
    assert_eq!((l[0].inside, l[0].edge), (9.0, 7.0));
    // 1 辺 0.15: 1/0.15 = 6.67。中 36、境目 49 − 36
    assert_eq!((l[1].inside, l[1].edge), (36.0, 13.0));
    brackets(&l, 1.0);
}

#[test]
fn triangle_counted_by_hand() {
    // 斜辺 x + y = 1 はマスの角を通る。n = 1/h なら中は n(n−1)/2、境目は斜辺の上の n 個
    for set in ["⦃(x,y)∣x>=0,y>=0,x+y<=1⦄", "⦃(x,y)∣0<=y<=1-x,0<=x⦄"] {
        let l = measure(set, 0.25);
        assert_eq!((l[0].inside, l[0].edge), (6.0, 4.0), "{set}");
        assert_eq!((l[1].inside, l[1].edge), (28.0, 8.0), "{set}");
        brackets(&l, 0.5);
    }
    // ひし形 |x| + |y| ≤ 1 は、三角形 4 つ
    let l = measure("⦃(x,y)∣abs(x)+ abs(y)<=1⦄", 0.25);
    assert_eq!((l[0].inside, l[0].edge), (24.0, 16.0));
}

#[test]
fn ring_with_a_hole() {
    // 半径 1 と 2 の間。1 辺 1: 第 1 象限の (0,0) は穴の境目、(0,1)・(1,0)・(1,1) は外の円の境目
    let l = measure("⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", 1.0);
    assert_eq!((l[0].inside, l[0].edge), (0.0, 16.0));
    brackets(&l, 3.0 * PI);
    // 円板から小さい円板を抜いても同じ
    let s = Sheet::new(&["A=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "B=⦃(x,y)∣x^(2)+y^(2)<1⦄", "S=A∖B", "{cells} (S,h)"]).param("h", 1.0).scene(3);
    assert_eq!(steps(&s), l);
}

#[test]
fn empty_set_points_and_two_pieces() {
    for set in ["∅", "⦃(x,y)∣x^(2)+y^(2)<0⦄", "⦃(x,y)∣(x>1)∧(x<0)⦄"] {
        for t in measure(set, 0.5) {
            assert_eq!((t.inside, t.edge, t.lo, t.hi), (0.0, 0.0, 0.0, 0.0), "{set}");
        }
    }
    // 点は、どの細かさでも点の数だけのマスに入る（(0,0) はマスの角）
    for (row, n) in [("S=⦃(0,0),(1,1),(0.3,0.7)⦄", 3.0), ("S=((0,0))", 1.0)] {
        let s = Sheet::new(&[row, "{cells} (S,h)"]).param("h", 0.5).scene(1);
        assert!(proved(&s));
        for t in steps(&s) {
            assert_eq!((t.inside, t.edge, t.lo), (0.0, n, 0.0), "{row}");
        }
    }
    // 離れた 2 つの円板（半径 1、中心 (±3, 0)）
    let l = measure("⦃(x,y)∣((x-3)^(2)+y^(2)<=1)∨((x+3)^(2)+y^(2)<=1)⦄", 0.5);
    let one = measure("⦃(x,y)∣(x-3)^(2)+y^(2)<=1⦄", 0.5);
    brackets(&l, 2.0 * PI);
    for (a, b) in l.iter().zip(&one) {
        assert_eq!((a.inside, a.edge), (2.0 * b.inside, 2.0 * b.edge));
    }
}

#[test]
fn moving_and_stretching() {
    // 平行移動しても真の面積を挟む
    for (a, b) in [(0.0, 0.0), (0.37, -1.1), (12.3, 4.56), (-1000.1, 0.005)] {
        let set = format!("⦃(x,y)∣(x-({a}))^(2)+2(y-({b}))^(2)<=4⦄");
        brackets(&measure(&set, 0.25), 2.0 * 2f64.sqrt() * PI);
    }
    // 2 倍に伸ばして 1 辺も 2 倍にすると、数は同じ（面積は 4 倍）
    let (one, two) = (measure("⦃(x,y)∣x^(2)+y^(2)+xy<=1⦄", 0.1), measure("⦃(x,y)∣((x)/(2))^(2)+((y)/(2))^(2)+((x)/(2))((y)/(2))<=1⦄", 0.2));
    for (p, q) in one.iter().zip(&two) {
        assert_eq!((p.inside, p.edge), (q.inside, q.edge));
    }
    brackets(&one, 2.0 * PI / 3f64.sqrt());
    brackets(&two, 8.0 * PI / 3f64.sqrt());
}

#[test]
fn halving_h_by_hand_is_the_next_frame() {
    for set in [ELLIPSE, "⦃(x,y)∣y^(2)<=x^(2)-x^(4)⦄", "⦃(x,y)∣ sin (x)<=y<=1,0<=x<=2⦄"] {
        let (a, b) = (measure(set, 0.4), measure(set, 0.2));
        assert_eq!(a[1..], b[..6], "{set}");
    }
}

#[test]
fn ways_to_write_the_same_set() {
    let want = measure("⦃(x,y)∣(x-1)^(2)+y^(2)<=4⦄", 0.5);
    for set in ["⦃(x,y)∣x^(2)-2x+y^(2)<=3⦄", "⦃(x,y)∣4>=y^(2)+(1-x)^(2)⦄", "⦃(x,y)∣(x-1)^(2)+y^(2)<4⦄", "⦃(x,y)∣¬((x-1)^(2)+y^(2)>4)⦄", "⦃(x,y)∣ sqrt((x-1)^(2)+y^(2))<=2⦄"] {
        assert_eq!(measure(set, 0.5), want, "{set}");
    }
    // その場に書いた集合・条件だけの行
    for row in ["{cells} (⦃(x,y)∣(x-1)^(2)+y^(2)<=4⦄,h)", "{cells} ((x-1)^(2)+y^(2)<=4,h)", "{cells} ((x-1)^(2)+y^(2)<=4,((1)/(2)))"] {
        assert_eq!(steps(&Sheet::new(&[row]).param("h", 0.5).scene(0)), want, "{row}");
    }
}

#[test]
fn transcendental_edges_and_undefined_points() {
    // 0 ≤ y ≤ sin x, 0 ≤ x ≤ π: 面積 2
    brackets(&measure("⦃(x,y)∣0<=y<= sin (x),0<=x<= pi⦄", 0.25), 2.0);
    // e^x の下、0 ≤ x ≤ 1: e − 1
    brackets(&measure("⦃(x,y)∣0<=y<=e^(x),0<=x<=1⦄", 0.25), 1f64.exp() - 1.0);
    // 有界だと見抜く（表示範囲に依らず全部を測る）: ∫₋₂² e^(−x²) dx = 1.764162781524843
    let bell = Sheet::new(&["S=⦃(x,y)∣0<=y<=e^(-x^(2)), abs(x)<=2⦄", "{cells} (S,h)"]).param("h", 0.25).scene(1);
    assert!(proved(&bell) && !bell.notes.iter().any(|n| n.contains("表示範囲")), "{:?}", bell.notes);
    brackets(&steps(&bell), 1.764_162_781_524_843);
    // √ の定義域の外は入らない: 0 ≤ y ≤ √x, x ≤ 1 は 2/3
    let l = measure("⦃(x,y)∣0<=y<= sqrt(x),x<=1⦄", 0.25);
    brackets(&l, 2.0 / 3.0);
    // 定義されない点では、否定も成り立たない（ln x > 5 でない、は x > 0 の所だけ）: 0 < x ≤ 1, 0 ≤ y ≤ 1
    let l = measure("⦃(x,y)∣¬( ln (x)>5),abs(x)<=1,0<=y<=1⦄", 0.25);
    brackets(&l, 1.0);
    // x = 0 の際の境目も、細かくすれば細くなる
    assert!(l[6].width() < 0.01, "{l:?}");
    // 星形 |x|^p + |y|^p ≤ 1 の p = 1/2: 面積 2/3
    let s = Sheet::new(&["S=⦃(x,y)∣abs(x)^(p)+ abs(y)^(p)<=1⦄", "{cells} (S,h)"]).param("p", 0.5).param("h", 0.25).scene(1);
    assert!(proved(&s));
    brackets(&steps(&s), 2.0 / 3.0);
}

#[test]
fn sliders_in_the_figure_are_counted() {
    let sheet = |r: f64| Sheet::new(&["S=⦃(x,y)∣x^(2)+y^(2)<=r^(2)⦄", "{cells} (S,h)"]).param("r", r).param("h", 0.25);
    for r in [0.3, 1.0, 2.7] {
        brackets(&steps(&sheet(r).scene(1)), PI * r * r);
    }
    let l = sheet(1.0).read(1).unwrap();
    assert_eq!(l.used_params, ["h", "r"]);
    assert_eq!(l.used, ["S"]);
}

#[test]
fn sets_on_the_line_are_measured_by_length() {
    let s = Sheet::new(&["S=⦃x∣x∈[0,1]∪[2,2.6]⦄", "{cells} (S,h)"]).param("h", 0.25).scene(1);
    // その場に書いた区間の和・直積
    let inline = |t: &str| steps(&Sheet::new(&[&format!("{{cells}} ({t},h)")]).param("h", 0.25).scene(0));
    assert_eq!(inline("[0,1]∪[2,2.6]"), steps(&s));
    assert_eq!((inline("[0,1]×[0,1]")[0].inside, inline("([0,1]×[0,1])∪([2,3]×[0,1])")[0].inside), (16.0, 32.0));
    assert!(proved(&s));
    assert!(s.frames.as_ref().unwrap().texts[0].contains("長さ"));
    let l = steps(&s);
    // 1 辺 1/4: [0,1] に 4 個、[2,2.5] に 2 個、[2.5, 2.75] が境目
    assert_eq!((l[0].inside, l[0].edge, l[0].lo, l[0].hi), (6.0, 1.0, 1.5, 1.75));
    assert!(l.iter().all(|t| t.lo <= 1.6 && 1.6 <= t.hi));
    // カントール集合の 2 段目: 1/9 の区間が 4 つ
    let s = Sheet::new(&["{cells} (⦃x∣@bigcup(k; k∈⦃0,2,6,8⦄) (((k)/(9))<=x<=((k+1)/(9)))⦄,h)"]).param("h", 0.1).scene(0);
    assert!(steps(&s).iter().all(|t| t.lo <= 4.0 / 9.0 && 4.0 / 9.0 <= t.hi));
}

#[test]
fn unbounded_sets_are_measured_in_the_view() {
    let mut sheet = Sheet::new(&["S=⦃(x,y)∣y>=0⦄", "{cells} (S,h)"]).param("h", 1.0);
    sheet.view = [-2.0, 3.0, -1.0, 4.0, -1.0, 1.0];
    let s = sheet.scene(1);
    assert!(s.notes.iter().any(|n| n.contains("表示範囲の中だけ")), "{:?}", s.notes);
    assert_eq!((steps(&s)[0].inside, steps(&s)[0].edge), (20.0, 0.0));
    // 表示範囲の外にあっても、有界な図形は全部を測る
    let far = Sheet::new(&["S=⦃(x,y)∣(x-50)^(2)+y^(2)<=4⦄", "{cells} (S,h)"]).param("h", 0.5).scene(1);
    assert!(!far.notes.iter().any(|n| n.contains("表示範囲")), "{:?}", far.notes);
    brackets(&steps(&far), 4.0 * PI);
}

#[test]
fn what_intervals_cannot_decide_is_an_estimate() {
    // ガンマ関数は区間演算に無い。標本で決めた数は「見積もり」
    let s = Sheet::new(&["S=⦃(x,y)∣0<=y<= gamma (x),1<=x<=2⦄", "{cells} (S,h)"]).param("h", 0.25).scene(1);
    assert!(!proved(&s), "{:?}", s.notes);
    let l = steps(&s);
    // ∫₁² Γ(x) dx = 0.922745950…
    let t = l[6];
    assert!((0.5 * (t.lo + t.hi) - 0.922_745_95).abs() < t.hi - t.lo && t.width() < 0.05, "{t:?}");
    // 像の形で書いた半円板も、描いた三角形で測る
    let s = Sheet::new(&["S=⦃(r cos t,r sin t)∣0<=r<=1,0<=t<= pi⦄", "{cells} (S,h)"]).param("h", 0.25).scene(1);
    assert!(!proved(&s), "{:?}", s.notes);
    let t = steps(&s)[5];
    assert!(t.lo - 0.01 <= PI / 2.0 && PI / 2.0 <= t.hi + 0.01, "{t:?}");
}

/// 絵の中のマスの広さと境目のマスの広さ（コマごと。三角形の面積の和）
fn painted(s: &Scene, k: usize) -> [f64; 2] {
    let f = s.frames.as_ref().unwrap();
    let mut out = [0.0; 2];
    for t in &f.tracks {
        let Target::Fills(j) = t.target else { continue };
        assert_eq!(t.part, Part::Shown);
        let (from, n) = (t.data[2 * k] as usize, t.data[2 * k + 1] as usize);
        let p = &s.fills[j].points[3 * from..3 * (from + n)];
        let area: f64 = p.chunks_exact(9).map(|q| 0.5 * ((q[3] - q[0]) * (q[7] - q[1]) - (q[6] - q[0]) * (q[4] - q[1])).abs()).sum();
        out[usize::from(s.fills[j].role == Role::Result)] += area;
    }
    out
}

#[test]
fn the_picture_agrees_with_the_counts() {
    for adapt in [false, true] {
        let s = Sheet::new(&["{cells} (x^(2)+2y^(2)<=4,h)"]).param("h", 0.5).set("adapt", adapt).set("steps", 4).scene(0);
        let l = steps(&s);
        assert_eq!(l.len(), 5);
        for (k, t) in l.iter().enumerate() {
            let [a, b] = painted(&s, k);
            assert!((a - t.area().0).abs() < 1e-9 && (b - t.width()).abs() < 1e-9, "{a} {b} {t:?}");
        }
    }
}

/// 決まった種の乱数（0〜1）
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// 終わりのコマで、塗られた正方形の中の点を 1 つずつ選び、式から決めた答えと比べる。中のマスには外の点が、どのマスでも塗られていない所には中の点が無いこと
#[test]
fn no_cell_is_called_wrongly() {
    type Test = (&'static str, fn(f64, f64) -> bool);
    let sets: [Test; 14] = [
        ("x^(2)+2y^(2)<=4", |x, y| x * x + 2.0 * y * y <= 4.0),
        ("x^(4)+y^(4)-3x y<=1", |x, y| x.powi(4) + y.powi(4) - 3.0 * x * y <= 1.0),
        (" sin (3x)+ cos (2y)>=0.7", |x, y| (3.0 * x).sin() + (2.0 * y).cos() >= 0.7),
        ("y< sin (5x) e^(x)", |x, y| y < (5.0 * x).sin() * x.exp()),
        ("x y>1/2", |x, y| x * y > 0.5),
        ("((x)/(y))<=1", |x, y| x / y <= 1.0),
        (" sqrt(x-y)<=1", |x, y| x >= y && (x - y).sqrt() <= 1.0),
        (" ln (x+y)<=0.3", |x, y| x + y > 0.0 && (x + y).ln() <= 0.3),
        (" floor (2x)<=y", |x, y| (2.0 * x).floor() <= y),
        (" tan (x)<=y", |x, y| x.tan() <= y),
        ("max(x,y)-2min(x^(2),y)<=0.3", |x, y| x.max(y) - 2.0 * (x * x).min(y) <= 0.3),
        ("(x^(2)+y^(2)<=3)∧¬(abs(x-0.4)+ abs(y)<=0.6)", |x, y| x * x + y * y <= 3.0 && (x - 0.4).abs() + y.abs() > 0.6),
        ("(x>0)⊕(y>0)", |x, y| (x > 0.0) != (y > 0.0)),
        ("abs(x)^(0.7)+ abs(y)^(0.7)<=1.3", |x, y| x.abs().powf(0.7) + y.abs().powf(0.7) <= 1.3),
    ];
    let mut rng = Lcg(20261222);
    for (text, truth) in sets {
        let mut sheet = Sheet::new(&[&format!("S=⦃(x,y)∣{text}⦄"), "{cells} (S,h)"]).param("h", 0.3).set("steps", 4);
        sheet.view = [-2.4, 2.4, -2.4, 2.4, -1.0, 1.0];
        let s = sheet.scene(1);
        assert!(proved(&s), "{text}: {:?}", s.notes);
        // 終わりのコマの正方形（左, 右, 下, 上, 中か）
        let f = s.frames.as_ref().unwrap();
        let last = f.times.len() - 1;
        let mut squares = Vec::new();
        for t in &f.tracks {
            let Target::Fills(j) = t.target else { continue };
            let (from, n) = (t.data[2 * last] as usize, t.data[2 * last + 1] as usize);
            let inside = s.fills[j].role == Role::Main;
            squares.extend(s.fills[j].points[3 * from..3 * (from + n)].chunks_exact(18).map(|q| ([q[0], q[6], q[1], q[7]], inside)));
        }
        for ([a, b, c, d], inside) in &squares {
            if *inside {
                for _ in 0..12 {
                    let (x, y) = (a + (b - a) * (0.001 + 0.998 * rng.next()), c + (d - c) * (0.001 + 0.998 * rng.next()));
                    assert!(truth(x, y), "{text}: ({x}, {y}) は外なのに中のマス");
                }
            }
        }
        // 塗られていない所
        let mut index = std::collections::HashSet::new();
        let fine = 0.3 / 16.0;
        for ([a, b, c, d], _) in &squares {
            for i in (a / fine).round() as i64..(b / fine).round() as i64 {
                for j in (c / fine).round() as i64..(d / fine).round() as i64 {
                    index.insert((i, j));
                }
            }
        }
        for _ in 0..40_000 {
            let (x, y) = (4.8 * rng.next() - 2.4, 4.8 * rng.next() - 2.4);
            if truth(x, y) {
                assert!(index.contains(&((x / fine).floor() as i64, (y / fine).floor() as i64)), "{text}: ({x}, {y}) は中なのに塗られていない");
            }
        }
        // 決まらないマスは、縁の近くだけ
        let edge = squares.iter().filter(|q| !q.1).count();
        assert!(edge < 6000, "{text}: 境目が多すぎる（{edge} 個）");
    }
}

#[test]
fn slope_is_the_box_dimension() {
    // 名前の無い L システム（コッホ曲線）の次元は log 4 / log 3。今ある箱次元（1.283）は同じ段の粗い見積もりなので、近いことだけを見る。
    // マスの線にちょうど乗る点の丸めは機械で違い、値は 1.261（Windows）〜1.266（Linux）
    let koch = "@lsystem (\"F\",\"F=F+F--F+F\",60^(°),7,3^(-7))";
    let mut mesh = Sheet::new(&[koch]).mesh(0);
    let figure = Some(mesh.take_extra()).filter(|v| !v.is_empty()).unwrap_or_else(|| mesh.positions());
    let pts: Vec<[f64; 3]> = figure.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect();
    let known = box_dimension_segments(&pts, 2).unwrap().d;
    println!("コッホ曲線: 今の箱次元 {known}（点 {} 個）", pts.len());
    let koch_d = 4f64.ln() / 3f64.ln();
    assert!((known - koch_d).abs() < 0.03, "{known}");
    for (row, h, want) in [
        (format!("{{cells}} ({koch},h)"), 0.0625, koch_d),
        // なめらかな円は 1、面のある図形の縁も 1
        ("{cells} (x^(2)+y^(2)=4,h)".to_string(), 0.1, 1.0),
        ("{cells} (x^(2)+2y^(2)<=4,h)".to_string(), 0.1, 1.0),
    ] {
        let s = Sheet::new(&[&row]).param("h", h).set("steps", 5).scene(0);
        let d = s.notes.iter().find_map(|n| n.split_once("D ≈ ")).unwrap_or_else(|| panic!("{:?}", s.notes)).1;
        let d = number(&d.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>());
        println!("{row}: {d}（比べる値 {want}） {:?}", steps(&s).iter().map(|t| t.edge).collect::<Vec<_>>());
        assert!((d - want).abs() <= 0.02, "{row}: {d} と {want}");
    }
}

#[test]
fn an_interrupted_count_still_brackets_and_finishes_the_same() {
    let sheet = Sheet::new(&["{cells} (x^(2)+2y^(2)<=4,h)"]).param("h", 0.05).set("steps", 5);
    graph_core::timing::forget_all();
    let whole = steps(&sheet.scene(0));
    graph_core::timing::forget_all();
    // 1 回の持ち時間をとても短くして、同じ頼みを続ける（何回で終わるかは機械で違ってよい）
    graph_core::timing::set_work_slice(1e-3);
    let mut last = Vec::new();
    for _ in 0..200_000 {
        let _slice = graph_core::timing::begin_slice();
        last = steps(&sheet.scene(0));
        assert!(last.iter().all(|t| t.lo <= 2.0 * 2f64.sqrt() * PI && 2.0 * 2f64.sqrt() * PI <= t.hi));
        if graph_core::timing::take_unfinished().is_empty() {
            break;
        }
    }
    graph_core::timing::set_work_slice(0.0);
    assert_eq!(last, whole);
}

#[test]
fn many_cells_are_counted_without_being_remembered() {
    // 1 段 5 万個を超えると、マスを覚えずに数える。粗い方から割っていった数と同じで、挟みは縮み続ける
    let area = 2.0 * 2f64.sqrt() * PI;
    let small = measure(ELLIPSE, 0.0004);
    brackets(&small, area);
    assert!(small[2].edge > 100_000.0, "{small:?}");
    for w in small.windows(2) {
        assert!((0.45..0.55).contains(&(w[1].width() / w[0].width())), "{w:?}");
    }
    // 整数だけでちょうど数えた 1 辺 1/2000 の数（覚える段・覚えない段のどちらを通っても同じ）
    let (mut inside, mut edge) = (0i64, 0i64);
    for k in 0..4000i64 {
        // k² + 2 l² ≤ 4·2000² の l の数（右上の角・左下の角）
        let most = |k: i64, strict: bool| {
            let rest = 16_000_000 - k * k;
            if rest < 0 { return 0 }
            let mut l = ((rest as f64) / 2.0).sqrt() as i64 + 2;
            while l >= 0 && (2 * l * l > rest || (strict && 2 * l * l == rest)) { l -= 1 }
            l
        };
        inside += most(k + 1, false).max(0);
        edge += most(k, true) + 1;
    }
    let l = measure(ELLIPSE, 0.0005);
    assert_eq!((l[0].inside as i64, l[0].edge as i64), (4 * inside, 4 * (edge - inside)));
    let coarse = measure(ELLIPSE, 0.002);
    assert_eq!(coarse[2..], l[..5]);
}

#[test]
fn errors_say_what_to_fix() {
    let e = |rows: &[&str], h: f64| Sheet::new(rows).param("h", h).error(rows.len() - 1);
    assert!(e(&["{cells} (x^(2)+y^(2)<=1,h)"], 0.0).contains("正の数"));
    assert!(e(&["{cells} (x^(2)+y^(2)<=1,h)"], -1.0).contains("正の数"));
    assert!(e(&["{cells} (x^(2)+y^(2)<=1)"], 1.0).contains("cells(S, h)"));
    assert!(e(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄", "{cells} (S,h)"], 1.0).contains("平面"));
    assert!(Sheet::new(&["{cells} ((t,t,t),h)"]).param("h", 1.0).solid().error(0).contains("平面"));
    assert!(e(&["{cells} (Q,h)"], 1.0).contains('Q'));
    assert!(e(&["{cells} (x^(2)+y^(2)<=z,h)"], 1.0).contains('z'));
}
