//! べき級数の収束円と部分和・条件「〜が収束」（文書 33 の TS4）。式は計算エンジンの文、答えは手計算

#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Layer, Part, Role, Scene, Target, Write};
use sets::Sets;
use view::{points, Sheet};

const HARMONIC: &str = "@sum(n,1,∞) z^(n)/n";

fn on(rows: &[&str]) -> Sheet {
    Sheet::new(rows).set("pscircle", true)
}

fn layer<'a>(s: &'a Scene, name: &str) -> Option<&'a Layer> {
    s.lines.iter().chain(&s.points).find(|l| l.name.starts_with(name))
}

/// 円の（中心, 半径, 破線か）
fn circle(s: &Scene) -> ([f64; 2], f64, bool) {
    let l = layer(s, "収束円").expect("円が無い");
    let p: Vec<_> = points(l).into_iter().filter(|p| p[0].is_finite()).collect();
    let mid = |k: usize| {
        let (lo, hi) = p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[k]), b.max(q[k])));
        (0.5 * (lo + hi), 0.5 * (hi - lo))
    };
    let ((x, r), (y, _)) = (mid(0), mid(1));
    ([x, y], r, points(l).len() > p.len())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

/// 周の上で発散する点（○）
fn holes(s: &Scene) -> Vec<[f64; 2]> {
    s.points.iter().filter(|l| l.role == Role::Open).flat_map(points).map(|p| [p[0], p[1]]).collect()
}

/// 行ごとの円: 中心・半径・周（全部発散なら破線、○ の点）
#[test]
fn circles_of_series() {
    let half = 3f64.sqrt() / 2.0;
    for (row, center, r, dashed, open) in [
        (HARMONIC, [0.0, 0.0], 1.0, false, vec![[1.0, 0.0]]),
        ("@sum(n,1,∞) z^(n)/n^(2)", [0.0, 0.0], 1.0, false, vec![]),
        ("@sum(n,0,∞) z^(n)", [0.0, 0.0], 1.0, true, vec![]),
        ("w=@sum(n,0,∞) z^(n)", [0.0, 0.0], 1.0, true, vec![]),
        ("f(z)=@sum(k,1,∞) z^(k)/k", [0.0, 0.0], 1.0, false, vec![[1.0, 0.0]]),
        // 中心が 0 でない・複素数
        ("@sum(n,0,∞) (z-1-i)^(n)/2^(n)", [1.0, 1.0], 2.0, true, vec![]),
        ("@sum(n,1,∞) (z+2)^(n)/(n*3^(n))", [-2.0, 0.0], 3.0, false, vec![[1.0, 0.0]]),
        // 番号が飛ぶ: z² = −1・z³ = 1
        ("@sum(n,1,∞) (-1)^(n)*z^(2n)/n", [0.0, 0.0], 1.0, false, vec![[0.0, 1.0], [0.0, -1.0]]),
        ("@sum(n,1,∞) z^(3n+1)/n", [0.0, 0.0], 1.0, false, vec![[1.0, 0.0], [-0.5, half], [-0.5, -half]]),
        // (iz)ⁿ/n: z = −i
        ("@sum(n,1,∞) (i*z)^(n)/n", [0.0, 0.0], 1.0, false, vec![[0.0, -1.0]]),
        // x + iy と書いた複素数
        ("@sum(n,1,∞) (x+i*y)^(n)/n", [0.0, 0.0], 1.0, false, vec![[1.0, 0.0]]),
        // C(2n, n) ≈ 4ⁿ/√(πn)
        ("@sum(n,0,∞) ((2n)!)/((n!)^(2))*z^(n)", [0.0, 0.0], 0.25, false, vec![[0.25, 0.0]]),
        ("@sum(n,1,∞) (1+1/n)^(n^(2))*z^(n)", [0.0, 0.0], (-1f64).exp(), true, vec![]),
    ] {
        let s = on(&[row]).scene(0);
        let (c, got, broken) = circle(&s);
        assert!(near(c[0], center[0]) && near(c[1], center[1]) && near(got, r) && broken == dashed, "{row}: {c:?} {got} {broken}");
        let found = holes(&s);
        assert!(found.len() == open.len() && open.iter().all(|p| found.iter().any(|q| near(p[0], q[0]) && near(p[1], q[1]))), "{row}: {found:?}");
        assert!(!s.notes.iter().any(|n| n.contains("数値で見")), "{row}: {:?}", s.notes);
    }
}

/// 半径 0・∞ には円が無い
#[test]
fn no_circle_when_the_radius_is_zero_or_infinite() {
    let s = on(&["@sum(n,0,∞) z^(n)/(n!)"]).scene(0);
    assert!(layer(&s, "収束円").is_none() && s.kind.contains("収束半径 ∞") && s.notes[0].contains("すべての z"), "{:?}", s.notes);
    let s = on(&["@sum(n,0,∞) (n!)*(z-2)^(n)"]).scene(0);
    assert!(layer(&s, "収束円").is_none() && s.notes[0].contains("z = 2 だけ"), "{:?}", s.notes);
    // 中心そのものでは収束する
    let s = on(&["@sum(n,0,∞) (n!)*(z-2)^(n)"]).set("psx", 2).set("psy", 0).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("中心: 収束します")), "{:?}", s.notes);
}

/// 周の上の点: 収束・発散・確かめられない
#[test]
fn points_on_the_circle() {
    let told = |row: &str, deg: f64| {
        let s = on(&[row]).set("psarc", true).set("psdeg", deg).scene(0);
        s.notes.iter().find(|n| n.starts_with("調べる点")).cloned().unwrap_or_else(|| panic!("{row}: {:?}", s.notes))
    };
    for (row, deg, want) in [
        (HARMONIC, 0.0, "発散します"),
        (HARMONIC, 360.0, "発散します"),
        (HARMONIC, 1.0, "収束します"),
        (HARMONIC, 180.0, "収束します"),
        ("@sum(n,1,∞) z^(n)/n^(2)", 0.0, "収束します"),
        ("@sum(n,0,∞) z^(n)", 77.0, "発散します"),
        ("@sum(n,1,∞) (-1)^(n)*z^(2n)/n", 90.0, "発散します"),
        ("@sum(n,1,∞) (-1)^(n)*z^(2n)/n", 0.0, "収束します"),
        // z^{n²}: −1 では (−1)ⁿ/n、1 では 1/n、度で割り切れない角は分からない
        ("@sum(n,1,∞) z^(n^(2))/n", 180.0, "収束します"),
        ("@sum(n,1,∞) z^(n^(2))/n", 0.0, "発散します"),
        ("@sum(n,1,∞) z^(n^(2))/n", 57.295779513, "確かめられません"),
    ] {
        assert!(told(row, deg).contains(want), "{row} {deg}°: {}", told(row, deg));
    }
}

/// 証明できない係数は「数値で見た」と書き、断定しない
#[test]
fn unproved_answers_say_so() {
    // a_{n+1} = a_n² + 0.1 は (1 − √0.6)/2 ≈ 0.1127 に近づく: 半径 1
    let s = on(&["a_(n+1)=a_(n)^(2)+0.1", "@sum(n,0,∞) a_(n)z^(n)"]).param("a0", 0.3).scene(1);
    assert!(near(circle(&s).1, 1.0) && s.notes[0].contains("証明はしていません") && s.notes[1].contains("数値で見ると"), "{:?}", s.notes);
    // 集合には使わない
    let sheet = Sheet::new(&["a_(n+1)=a_(n)^(2)+0.1", "⦃x∣@sum(n,0,∞) a_(n)x^(n) が収束⦄"]).param("a0", 0.3);
    assert!(sheet.error(1).contains("証明できない"), "{}", sheet.error(1));
    let bad = Sheet::new(&["⦃x∣@sum(n,0,∞) x^(n)/n が収束⦄"]);
    assert!(bad.error(0).contains("n = 0 の項"), "{}", bad.error(0));
    // 周の上に確かめられない点のある集合も、答えない
    let gaps = Sheet::new(&["⦃z∣(z∈ℂ)∧(@sum(n,1,∞) z^(n^(2))/n が収束)⦄"]);
    assert!(gaps.error(0).contains("確かめられない点"), "{}", gaps.error(0));
}

/// 係数を別の行で定義しても、関数の名前で書いても、同じ円
#[test]
fn coefficients_and_names_from_other_rows() {
    let same = |a: &Scene, b: &Scene| {
        let ((c, r, d), (e, s, f)) = (circle(a), circle(b));
        assert!(near(c[0], e[0]) && near(r, s) && d == f && holes(a) == holes(b), "{:?} {:?}", a.notes, b.notes);
        assert_eq!(a.notes, b.notes);
    };
    let plain = on(&[HARMONIC]).scene(0);
    same(&on(&["a_(n)=1/n", "@sum(n,1,∞) a_(n)z^(n)"]).scene(1), &plain);
    same(&on(&["c_(k)=1/k", "@sum(m,1,∞) c_(m)z^(m)"]).scene(1), &plain);
    same(&on(&["f(z)=@sum(n,1,∞) z^(n)/n", "w=f(z)"]).scene(1), &plain);
    // 漸化式: a_n = 1/n
    same(&on(&["a_(n+1)=n*a_(n)/(n+1)", "@sum(n,1,∞) a_(n)z^(n)"]).param("a1", 1.0).scene(1), &plain);
    // フィボナッチ: 半径は黄金比の逆数
    let s = on(&["a_(n+2)=a_(n+1)+a_(n)", "@sum(n,0,∞) a_(n)z^(n)"]).param("a0", 1.0).param("a1", 1.0).scene(1);
    assert!(near(circle(&s).1, 0.618034) && !s.notes[0].contains("証明はしていません"), "{:?}", s.notes);
    // スライダー
    let s = on(&["@sum(n,1,∞) (z/b)^(n)/n"]).param("b", 2.0).scene(0);
    assert!(near(circle(&s).1, 2.0) && holes(&s) == [[2.0, 0.0]]);
}

/// 教科書の定義の集合の行に ⚙ を入れると、専用の行と同じ絵
#[test]
fn the_defining_set_gives_the_same_picture() {
    let picture = |s: Scene| format!("{:?} {:?} {:?} {:?}", s.lines, s.points, s.notes, s.kind);
    let plain = picture(on(&[HARMONIC]).scene(0));
    for row in [
        "⦃z∣(z∈ℂ)∧(@sum(n,1,∞) z^(n)/n が収束)⦄",
        "A=⦃z∣(z∈ℂ)∧(@sum(n,1,∞) z^(n)/n が収束する)⦄",
        "⦃z∣(z∈ℂ)∧(@sum(n,1,∞) z^(n)/n converges)⦄",
        "⦃z∣(z∈ℂ)∧(@lim(N,∞) @sum(n,1,N) z^(n)/n が収束)⦄",
    ] {
        assert_eq!(picture(on(&[row]).scene(0)), plain, "{row}");
    }
}

/// 数直線: 区間・●○・部分和の曲線
#[test]
fn intervals_on_the_line() {
    let ends = |s: &Scene, role: Role| s.points.iter().filter(|l| l.role == role).flat_map(points).map(|p| p[0]).collect::<Vec<_>>();
    for (row, span, closed, open) in [
        ("y=@sum(n,1,∞) x^(n)/n", [-1.0, 1.0], vec![-1.0], vec![1.0]),
        ("y=@sum(n,1,∞) x^(n)/n^(2)", [-1.0, 1.0], vec![-1.0, 1.0], vec![]),
        ("y=@sum(n,0,∞) x^(n)", [-1.0, 1.0], vec![], vec![-1.0, 1.0]),
        ("f(x)=@sum(n,1,∞) (-1)^(n)*(x-3)^(n)/(n*2^(n))", [1.0, 5.0], vec![5.0], vec![1.0]),
        ("y=@sum(n,0,∞) (-1)^(n)*x^(2n+1)/(2n+1)", [-1.0, 1.0], vec![-1.0, 1.0], vec![]),
        ("y=2+3@sum(n,0,∞) (x/4)^(n)", [-4.0, 4.0], vec![], vec![-4.0, 4.0]),
        ("⦃x∣@sum(n,1,∞) x^(n)/n が収束⦄", [-1.0, 1.0], vec![-1.0], vec![1.0]),
    ] {
        let s = on(&[row]).over(0);
        let line = points(layer(&s, "収束する区間").unwrap());
        assert!(near(line[0][0], span[0]) && near(line[1][0], span[1]), "{row}: {line:?}");
        assert_eq!((ends(&s, Role::Closed), ends(&s, Role::Open)), (closed, open), "{row}");
    }
    // どこでも収束・1 点だけ
    let s = on(&["y=@sum(n,0,∞) x^(n)/(n!)"]).over(0);
    assert_eq!(points(layer(&s, "収束する区間").unwrap())[0][0], -10.0);
    let s = on(&["y=@sum(n,0,∞) (n!)*x^(n)"]).over(0);
    assert_eq!(ends(&s, Role::Closed), [0.0]);
    // x^{−n}: 外側
    let s = on(&["y=@sum(n,1,∞) x^(-n)"]).over(0);
    assert_eq!(points(layer(&s, "収束する区間").unwrap()).iter().map(|p| p[0]).filter(|v| v.is_finite()).collect::<Vec<_>>(), [-10.0, -1.0, 1.0, 10.0]);
}

/// 部分和の曲線は S_N そのもの（N = 3 の 1 + x + x²、前後の式も）。▶ のコマは項の数
#[test]
fn partial_sums_are_drawn() {
    for (row, want) in [
        ("y=@sum(n,0,∞) x^(n)", (|x: f64| 1.0 + x + x * x) as fn(f64) -> f64),
        ("y=1-2@sum(n,0,∞) x^(n)", |x| 1.0 - 2.0 * (1.0 + x + x * x)),
        ("y=@sum(n,1,∞) (x-1)^(n)/n", |x| (x - 1.0) + (x - 1.0).powi(2) / 2.0 + (x - 1.0).powi(3) / 3.0),
    ] {
        let s = on(&[row]).set("psn", 3).over(0);
        let curve = points(layer(&s, "部分和").unwrap());
        assert!(curve.len() > 100);
        for p in curve.iter().filter(|p| p[1].abs() < 20.0) {
            assert!((p[1] - want(p[0])).abs() < 1e-9 * (1.0 + p[1].abs()), "{row}: {p:?}");
        }
        let f = s.frames.as_ref().unwrap();
        assert_eq!((f.name.as_str(), f.times[f.at]), ("N", 3.0));
    }
    // 大きな N も、その N のコマがある
    let f = on(&[HARMONIC]).set("psn", 137).scene(0).frames.unwrap();
    assert_eq!((f.times[f.at], *f.times.last().unwrap()), (137.0, 137.0));
}

/// 複素平面の部分和: 調べる点の値・零点・つかめる点
#[test]
fn partial_sums_on_the_plane() {
    let s = on(&["@sum(n,0,∞) z^(n)"]).set("psn", 4).set("psx", 0).set("psy", 0.5).scene(0);
    let f = s.frames.as_ref().unwrap();
    // 1 + i/2 − 1/4 − i/8
    assert_eq!(f.texts[f.at], "はじめの 4 項の和: 調べる点で 0.75 + 0.375i");
    // 1 + z + z² + z³ = 0 は −1, ±i
    let zeros = points(layer(&s, "S_N = 0").unwrap());
    let has = |p: [f64; 2]| zeros.iter().any(|q| near(q[0], p[0]) && near(q[1], p[1]));
    assert!(has([-1.0, 0.0]) && has([0.0, 1.0]) && has([0.0, -1.0]), "{zeros:?}");
    assert_eq!(zeros.iter().filter(|p| p[0].is_finite()).count(), 3);
    assert_eq!(s.handles[0].write[..2], [Write::Setting("psx".into()), Write::Setting("psy".into())]);
    // 色のコマはコマの数だけある（N を ▶ で動かす）
    let cells = s.cells.as_ref().unwrap();
    let track = f.tracks.iter().find(|t| t.target == Target::Cells && t.part == Part::Values).unwrap();
    assert_eq!(track.data.len(), cells.raster.data.len() * f.times.len());
    assert!(cells.raster.data.iter().all(|v| v.is_finite()));
    // 円が表示範囲より大きければ、合わせるボタン
    let s = on(&["@sum(n,0,∞) z^(n)/50^(n)"]).scene(0);
    assert!(matches!(s.actions[0].what, Act::Zoom([0.0, 0.0, _, h]) if h > 50.0));
}

/// 実数の行も、複素平面で見られる: 1/(1+x²) の級数は、±i があるので半径 1
#[test]
fn real_rows_on_the_complex_plane() {
    let row = "y=@sum(n,0,∞) (-1)^(n)*x^(2n)";
    assert_eq!(circle(&on(&[row]).set("psplane", "complex").scene(0)).1.round(), 1.0);
    assert!(layer(&on(&[row]).over(0), "収束円").is_none());
    // 係数が複素数の式は、数直線にはできない
    assert!(near(circle(&on(&["@sum(n,1,∞) (i*z)^(n)/n"]).set("psplane", "real").scene(0)).1, 1.0));
}

/// 切ってあれば何も変わらない。使えない行は、わけを書いて前の図のまま
#[test]
fn off_by_default_and_reasons() {
    let row = "y=@sum(n,1,∞) x^(n)/n";
    assert!(Sheet::new(&[row]).read(0).unwrap().over.is_none());
    let xs = [-0.5, 0.0, 0.5];
    assert_eq!(on(&[row]).graph(0, &xs), Sheet::new(&[row]).graph(0, &xs));
    for (row, why) in [
        ("y=x^(2)", "∞ までの和 Σ のある行"),
        ("y=@sum(n,1,∞) sin(n*x)/n^(2)", "のべき"),
        ("y=@sum(n,0,∞) x^(n)+@sum(n,1,∞) x^(n)/n", "2 つ以上"),
        ("y=@sum(n,0,∞) x^(n)/n", "n = 0 の項に値がありません"),
    ] {
        let s = on(&[row]).over(0);
        assert!(s.lines.is_empty() && s.notes[0].contains(why), "{row}: {:?}", s.notes);
    }
}

/// 条件「〜が収束」は、手で書いた範囲と同じ集合（保存した行の文と、打った行の文の両方）
#[test]
fn convergence_conditions_are_ordinary_sets() {
    for line in [false, true] {
        let s = Sets::new().def("a_(n)=1/n").slider("b", 2.0).def("c_(n)=(-1)^(n)/sqrt(n)");
        let s = if line { s.set("line=true") } else { s };
        for (row, known) in [
            ("⦃x∣@sum(n,1,∞) a_(n)x^(n) が収束⦄", "⦃x∣-1<=x<1⦄"),
            ("⦃x∣(x∈ℝ)∧(@sum(n,1,∞) a_(n)x^(n) が収束する)⦄", "⦃x∣-1<=x<1⦄"),
            ("⦃t∣@sum(n,1,∞) c_(n)t^(n) が収束⦄", "⦃t∣-1<t<=1⦄"),
            ("⦃x∣@sum(n,0,∞) x^(n) converges⦄", "⦃x∣-1<x<1⦄"),
            ("⦃x∣@sum(n,1,∞) (x-1)^(n)/n^(2) が収束⦄", "⦃x∣0<=x<=2⦄"),
            ("⦃x∣@sum(n,0,∞) (x/b)^(n) が収束⦄", "⦃x∣-2<x<2⦄"),
            ("⦃x∣@sum(n,0,∞) x^(2n)/3^(n) が収束⦄", "⦃x∣-sqrt(3)<x<sqrt(3)⦄"),
            ("⦃x∣@sum(n,0,∞) (n!)*(x-1)^(n) が収束⦄", "⦃x∣x=1⦄"),
            ("⦃x∣@sum(n,1,∞) x^(n)/n が発散⦄", "⦃x∣x<-1∨x>=1⦄"),
            ("⦃x∣@sum(n,1,∞) abs(a_(n)x^(n))<∞⦄", "⦃x∣-1<x<1⦄"),
            ("⦃x∣@sum(n,1,∞) a_(n)x^(n)∈ℝ⦄", "⦃x∣-1<=x<1⦄"),
            ("⦃x∣@lim(N,∞) @sum(n,1,N) x^(n)/n が収束⦄", "⦃x∣-1<=x<1⦄"),
            ("⦃x∣x>0∧(@sum(n,1,∞) x^(n)/n が収束)⦄", "⦃x∣0<x<1⦄"),
        ] {
            s.same(row, known);
        }
    }
    let s = Sets::new();
    s.member("⦃z∣(z∈ℂ)∧(@sum(n,1,∞) z^(n)/n が収束)⦄", &[(-1.0, 0.0), (0.0, 1.0), (0.3, 0.2)], &[(1.0, 0.0), (1.1, 0.0), (0.8, 0.8)]);
    s.member("⦃z∣(z∈ℂ)∧(@sum(n,0,∞) z^(n) が収束)⦄", &[(0.9, 0.0)], &[(-1.0, 0.0), (0.0, 1.0)]);
    // 名前を付けて、ほかの集合と組み合わせる
    let s = Sets::new().set("line=true").def("A=⦃x∣@sum(n,1,∞) x^(n)/n が収束⦄").def("B=⦃x∣0<=x<=3⦄");
    s.same("A∩B", "⦃x∣0<=x<1⦄");
}

/// 収束半径の定義の行: 上限・コーシー・アダマール・比の極限
#[test]
fn radius_from_the_definitions() {
    for (a, r) in [("1/n", 1.0), ("1/2^(n)", 2.0), ("(-3)^(n)/n^(2)", 1.0 / 3.0), ("n^(2)/5^(n)", 5.0)] {
        let s = Sets::new().def(&format!("a_(n)={a}")).set("line=true");
        for row in ["((1)/(@limsup(n,∞) surd(abs(a_(n)),n)))", "@lim(n,∞) abs(((a_(n))/(a_(n+1))))"] {
            let v = s.mesh(row).values();
            assert!(v.len() >= 2 && (v[v.len() - 2] - r).abs() < 1e-6 * r, "{a} {row}: {v:?}");
        }
        // 名前を付けた行は、数の行
        for row in ["R=((1)/(@limsup(n,∞) surd(abs(a_(n)),n)))", "R= @lim(n,∞) abs(((a_(n))/(a_(n+1))))"] {
            let v = s.mesh(row).param_value();
            assert!(v.first().is_some_and(|v| (v - r).abs() < 1e-6 * r), "{a} {row}: {v:?}");
        }
        for row in ["@supof(⦃t∣(t>=0)∧(@sum(n,1,∞) abs(a_(n))t^(n) が収束)⦄)", "@supof(⦃abs(z)∣@sum(n,1,∞) a_(n)z^(n) が収束⦄)"] {
            let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
            assert!(k.contains("sup S = ") && !k.contains("決められません"), "{a} {row}: {k}");
        }
    }
}

/// 約分した式を数で調べ直して、丸めの 1 を答えにしない
#[test]
fn limits_are_not_taken_from_rounding() {
    let s = Sets::new().def("a_(n)=2^(-n)").set("line=true");
    let row = "@lim(n,∞) (1+a_(n))^(((1)/(a_(n))))";
    let shown = s.read(row).unwrap_or_default();
    let v = s.mesh(row).values();
    assert!(!v.iter().skip(5).any(|v| (v - 1.0).abs() < 1e-6), "{shown}: {v:?}");
}

/// 変数の無い級数の文
#[test]
fn statements_about_convergence() {
    let s = Sheet::new(&["a_(n)=1/n", "@sum(n,1,∞) a_(n) が収束", "@sum(n,1,∞) (-1)^(n)*a_(n) が収束", "@sum(n,1,∞) 1/n^(2) が収束する", "@sum(n,1,∞) a_(n) が発散", "@sum(n,2,∞) 1/(n*ln(n)^(2)) が収束", "@sum(n,1,∞) sin(1/n) が収束"]);
    for (k, truth) in [(1, false), (2, true), (3, true), (4, true), (5, true), (6, false)] {
        assert!(s.kind(k).starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{k}: {}", s.kind(k));
    }
}

/// 行を増やさずに直ったところ: a_n を使う Σ と、部分和の極限で書いた級数
#[test]
fn sums_with_named_coefficients() {
    let s = Sets::new().def("a_(n)=1/n").def("b_(n+1)=b_(n)/(n+1)").slider("b0", 1.0);
    for (row, known) in [
        ("y=@sum(n,1,∞) a_(n)x^(n)", "y=@sum(n,1,∞) x^(n)/n"),
        ("y=@lim(N,∞) @sum(n,0,N) x^(n)", "y=@sum(n,0,∞) x^(n)"),
        ("y=@sum(n,0,∞) b_(n)x^(n)", "y=exp(x)"),
    ] {
        let (a, b) = (s.shape(row), s.shape(known));
        assert!(b.solid > 3.0 && (a.solid - b.solid).abs() < 0.02 * b.solid, "{row}: {} と {}", a.solid, b.solid);
    }
}

/// スライダーを動かしても、領域の GLSL は 1 通り
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let mut all: Vec<String> = [0.5, 1.0, 1.7, 2.0, 3.3].iter().map(|b| Sets::new().slider("b", *b).mesh("⦃z∣(z∈ℂ)∧(@sum(n,0,∞) (z/b)^(n) が収束)⦄").gpu2d_glsl()).collect();
    all.dedup();
    assert_eq!(all.len(), 1);
}

/// 端の点（issue 126）: 収束のしかたと和の値・発散のしかた
#[test]
fn ends_say_how() {
    let ends = |row: &str| on(&[row]).over(0).notes.into_iter().filter(|n| n.starts_with("端 ")).collect::<Vec<_>>();
    for (row, left, right) in [
        ("y=@sum(n,0,∞) x^(n)", "x = −1 では発散: 部分和が 1・0 をくり返して", "x = 1 では発散: 部分和が +∞ へ"),
        // −ln 2・調和級数
        ("y=@sum(n,1,∞) x^(n)/n", r"x = −1 では条件収束し、和は $-\ln", "x = 1 では発散: 部分和が +∞ へ"),
        ("y=@sum(n,1,∞) (-1)^(n)*x^(n)/n", "x = −1 では発散: 部分和が +∞ へ", r"x = 1 では条件収束し、和は $-\ln"),
        ("y=-@sum(n,1,∞) x^(n)/n", "条件収束", "発散"),
        // Σ1/n² = π²/6、交互なら −π²/12
        ("y=@sum(n,1,∞) x^(n)/n^(2)", "x = −1 では絶対収束し、和は $", "x = 1 では絶対収束し、和は $"),
        ("y=@sum(n,0,∞) (-1)^(n)*x^(2n+1)/(2n+1)", "x = −1 では条件収束", "x = 1 では条件収束"),
        // 中心 3・半径 2
        ("f(x)=@sum(n,1,∞) (-1)^(n)*(x-3)^(n)/(n*2^(n))", "x = 1 では発散: 部分和が +∞ へ", r"x = 5 では条件収束し、和は $-\ln"),
        ("y=@sum(n,0,∞) -x^(n)", "をくり返して", "部分和が −∞ へ"),
        // 1 − 2 + 3 − 4 + ⋯
        ("y=@sum(n,1,∞) n*x^(n)", "振れ幅が 0 に縮まず", "+∞"),
    ] {
        let e = ends(row);
        assert_eq!(e.len(), 2, "{row}: {e:?}");
        assert!(e[0].contains(left) && e[1].contains(right), "{row}: {e:?}");
    }
    // どこでも収束・1 点だけの級数には、端が無い
    for row in ["y=@sum(n,0,∞) x^(n)/(n!)", "y=@sum(n,0,∞) (n!)*x^(n)"] {
        assert!(ends(row).is_empty(), "{row}");
    }
}

/// 描く曲線の選び方（issue 126）: 両方・和だけ・部分和だけ
#[test]
fn sum_or_partial_sum_can_be_chosen() {
    let row = "y=@sum(n,1,∞) x^(n)/n";
    let both = on(&[row]).over(0);
    assert!(layer(&both, "部分和").is_some() && both.frames.is_some());
    let sum = on(&[row]).set("psdraw", "sum").over(0);
    assert!(layer(&sum, "部分和").is_none() && sum.frames.is_none() && layer(&sum, "収束する区間").is_some());
    // 部分和だけ: 行の図の代わりに描く。範囲の外にも線がある（S₂(2) = 2 + 2）
    let part = on(&[row]).set("psdraw", "partial").set("psn", 2).scene(0);
    let curve = points(layer(&part, "部分和").unwrap());
    assert!(curve.iter().any(|p| (p[0] - 2.0).abs() < 0.01 && (p[1] - (p[0] + p[0] * p[0] / 2.0)).abs() < 1e-9));
    // 範囲を決められない級数は、今までの打ち切りの文のまま
    let k = Sheet::new(&["y=@sum(n,1,∞) sin(n x)/n"]).kind(0);
    assert!(k.contains("打ち切り"), "{k}");
}
