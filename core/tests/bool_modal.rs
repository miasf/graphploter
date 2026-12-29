//! 様相 ◇P・□P・上に閉じた集合・開集合の代数（文書 32 の BA10）。答えは手で計算したもの。
//! 短い書き方と、定義をそのまま書いた行が同じ答え・同じ絵になることを、いつも対で見る（LaTeX からの対は `boolean_pairs.rs`）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Role, Scene};
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').filter(|(n, _)| !n.contains('⇔')).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

#[track_caller]
fn kind(text: &str) -> String {
    let (c, row) = rows(text, true);
    let new = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
    let (c, row) = rows(text, false);
    let old = c.read(&row).unwrap_or_else(|e| panic!("{text}（保存した行）: {e}"));
    assert_eq!(new, old, "{text}: 新しい行と保存した行で違う");
    new
}

#[track_caller]
fn yes(text: &str) {
    let k = kind(text);
    assert!(k.contains("（真）"), "{text} は真のはず: {k}");
}

#[track_caller]
fn no(text: &str, shown: &str) {
    let k = kind(text);
    assert!(k.contains("（偽）") && k.contains(shown), "{text} は偽（{shown}）のはず: {k}");
}

#[track_caller]
fn error(text: &str, shown: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(shown), "{text}: {e}");
}

/// 点の横の座標
#[track_caller]
fn points(text: &str, want: &[f64]) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let s = c.shape(&row);
        let mut xs: Vec<f64> = s.points.iter().chain(&s.marks).map(|p| p[0]).collect();
        xs.sort_by(f64::total_cmp);
        assert_eq!(xs, want, "{text}: {}", s.kind);
        assert_eq!((s.solid, s.area), (0.0, 0.0), "{text}");
    }
}

/// 新しく打った行の点（保存した行では、名前どうしの ∩・区間の ∪ を、前から平面の集合と読む）
#[track_caller]
fn scene_points(text: &str) -> Vec<f64> {
    let (c, row) = rows(text, true);
    let s = c.shape(&row);
    let mut xs: Vec<f64> = s.points.iter().chain(&s.marks).map(|p| p[0]).collect();
    xs.sort_by(f64::total_cmp);
    xs
}

/// 新しく打った行の種類の文
#[track_caller]
fn typed(text: &str) -> String {
    let (c, row) = rows(text, true);
    c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// 短い行と定義の行が、同じ種類の文・同じ絵
#[track_caller]
fn pair(defs: &str, short: &str, long: &str) {
    for line in [true, false] {
        let shape = |row: &str| {
            let (c, row) = rows(&format!("{defs} ; {row}"), line);
            c.shape(&row)
        };
        let (a, b) = (shape(short), shape(long));
        assert_eq!((&a.kind, a.differs(&b), a.bits), (&b.kind, None, b.bits), "{defs} ; {short} と {long}");
    }
}

#[track_caller]
fn scene(text: &str, set: &[&str]) -> Scene {
    let (mut c, row) = rows(text, true);
    for s in set {
        c = c.set(s);
    }
    match c.plot(&row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(_) => panic!("{text}: 機能の絵でない"),
        Err(e) => panic!("{text}: {e}"),
    }
}

#[track_caller]
fn noted(s: &Scene, want: &str) {
    assert!(s.notes.iter().any(|n| n.contains(want)), "「{want}」が無い: {:?}", s.notes);
}

/// 役目ごとの点の番号（どの層もすべての点を持ち、ほかの層の点は値なし）
fn on(s: &Scene, role: Role) -> Vec<usize> {
    s.points.iter().filter(|l| l.role == role).flat_map(|l| l.points.chunks(3).enumerate().filter(|p| p.1[0].is_finite()).map(|p| p.0).collect::<Vec<_>>()).collect()
}

fn names(s: &Scene) -> Vec<&str> {
    s.labels.iter().map(|l| l.text.as_str()).collect()
}

/// 指示の表の図: 0→1→2→0、2→3。3 は行き止まり
const F: &str = "R=(⦃(0,1),(1,2),(2,0),(2,3)⦄) ; W=(⦃0,1,2,3⦄) ; P=(⦃2,3⦄)";
const LE: &str = "W=(⦃0,1,2,3⦄) ; R=⦃(x,y)∣((x,y)∈W×W)∧(x<=y)⦄";
/// 0 ≤ 1、0 ≤ 2
const V: &str = "W=(⦃0,1,2⦄) ; R=(⦃(0,0),(1,1),(2,2),(0,1),(0,2)⦄) ; K=({Up}(W,R),⊆)";
const OPEN: &str = "K=({cal_O}(ℝ),∩,∪,U↦@interior(ℝ∖U),∅,ℝ)";

#[test]
fn diamonds_and_squares() {
    points(&format!("{F} ; ◇_(R)P"), &[1.0, 2.0]);
    points(&format!("{F} ; □_(R)P"), &[1.0, 3.0]);
    // 行き先の無い 3 は、いつも □ に入り、◇ に入らない
    points(&format!("{F} ; Q=∅ ; □_(R)Q"), &[3.0]);
    points(&format!("{F} ; Q=∅ ; ◇_(R)Q"), &[]);
    points(&format!("{F} ; ◇_(R)W"), &[0.0, 1.0, 2.0]);
    points(&format!("{F} ; □_(R)W"), &[0.0, 1.0, 2.0, 3.0]);
    // 重ねる・集合の式に掛ける
    points(&format!("{F} ; □_(R)□_(R)P"), &[0.0, 3.0]);
    points(&format!("{F} ; ◇_(R)◇_(R)P"), &[0.0, 1.0]);
    points(&format!("{F} ; ◇_(R)(W∖P)"), &[0.0, 2.0]);
    assert_eq!(scene_points(&format!("{F} ; ◇_(R)P∩P")), [2.0]);
    points(&format!("{F} ; ◇_(R)⦃0,1⦄"), &[0.0, 2.0]);
    yes(&format!("{F} ; □_(R)∅=@fracpart(3)"));
    no(&format!("{F} ; ◇_(R)P=@fracpart(3)"), "1 は左");
    // 名前を付けて使う・所属・個数
    assert_eq!(scene_points(&format!("{F} ; Q=□_(R)P ; Q∪P")), [1.0, 2.0, 3.0]);
    yes(&format!("{F} ; 1∈□_(R)P"));
    no(&format!("{F} ; 0∈□_(R)P"), "");
}

#[test]
fn short_names_are_the_definitions() {
    for (short, long) in [
        ("◇_(R)P", "⦃x∣(x∈W)∧(@exists(y∈W) (x,y)∈R∧y∈P)⦄"),
        ("◇_(R)P", "⦃x∣(x∈W)∧(@exists(y∈P) (x,y)∈R)⦄"),
        ("□_(R)P", "⦃x∣(x∈W)∧(@forall(y∈W) (x,y)∈R⇒y∈P)⦄"),
        ("□_(R)P", "W∖(⦃x∣(x∈W)∧(@exists(y∈W) (x,y)∈R∧y∈(W∖P))⦄)"),
        ("Q=□_(R)P", "Q=⦃x∣(x∈W)∧(@forall(y∈W) (x,y)∈R⇒y∈P)⦄"),
    ] {
        let shape = |row: &str| rows(&format!("{F} ; {row}"), true);
        let ((c, a), (d, b)) = (shape(short), shape(long));
        assert_eq!(c.read(&a).unwrap(), d.read(&b).unwrap(), "{short} と {long}");
        assert_eq!(c.shape(&a).differs(&d.shape(&b)), None, "{short} と {long}");
    }
    pair(F, "□_(R)P", "⦃u∣(u∈W)∧(@forall(v∈W) (u,v)∈R⇒v∈P)⦄");
    // 名前・元・向きを変える
    let g = "S=(⦃(5,3),(3,1),(1,1)⦄) ; W=(⦃1,3,5,7⦄) ; Q=(⦃1⦄)";
    points(&format!("{g} ; ◇_(S)Q"), &[1.0, 3.0]);
    points(&format!("{g} ; □_(S)Q"), &[1.0, 3.0, 7.0]);
    pair(g, "□_(S)Q", "⦃x∣(x∈W)∧(@forall(y∈W) (x,y)∈S⇒y∈Q)⦄");
}

/// 点の全体: R の定義の A×A → W の行 → R に書いてある点
#[test]
fn the_world_of_a_relation() {
    points("R=⦃(x,y)∣((x,y)∈D×D)∧(y=x+1)⦄ ; D=(⦃0,1,2,3⦄) ; W=(⦃0,1⦄) ; Q=(⦃2⦄) ; □_(R)Q", &[1.0, 3.0]);
    points("R=⦃(x,y)∣((x,y)∈D^(2))∧(y=x+1)⦄ ; D=(⦃0,1,2,3⦄) ; Q=(⦃2⦄) ; ◇_(R)(Q∪⦃3⦄)", &[1.0, 2.0]);
    points("R=(⦃(0,1),(1,2),(2,0),(2,3)⦄) ; P=(⦃2,3⦄) ; □_(R)P", &[1.0, 3.0]);
    // 記号・語で決めた関係
    points("W=(⦃0,1,2,3⦄) ; P=(⦃2,3⦄) ; □_(<=)P", &[2.0, 3.0]);
    points("x≼y⇔y=x+1 ; W=(⦃0,1,2,3⦄) ; P=(⦃2,3⦄) ; ◇_(≼)P", &[1.0, 2.0]);
    points("a H b⇔b=a+1 ; W=(⦃0,1,2,3⦄) ; P=(⦃2,3⦄) ; ◇_(H)P", &[1.0, 2.0]);
    // 添字の無い ◇・□ は、関係が 1 つのとき。スライダーの入った P
    points("S=(⦃(0,1),(1,2)⦄) ; W=(⦃0,1,2⦄) ; Q=(⦃n⦄) ; n=2 ; ◇Q", &[1.0]);
    points("S=(⦃(0,1),(1,2)⦄) ; W=(⦃0,1,2⦄) ; Q=(⦃n⦄) ; n=1 ; ◇Q", &[0.0]);
    points(&format!("{F} ; @dalembert P"), &[1.0, 3.0]);
    // 関数に掛かる □ は、ダランベール演算子のまま
    error("u(x,t)=sin(x-t) ; R=(⦃(0,1)⦄) ; @dalembert u", "□");
    error("W=(⦃0,1⦄) ; P=(⦃1⦄) ; ◇_(R)P", "R");
}

/// 性質と式の対応を、全部の P の文で
#[test]
fn properties_and_laws_agree() {
    let all = "@forall(P∈{cal_P} (W)) ";
    let laws = [("□_(R)P⊆P", true, false), ("□_(R)P⊆□_(R)□_(R)P", true, false), ("P⊆□_(R)◇_(R)P", false, true)];
    for (law, order, sym) in laws {
        let text = |d: &str| format!("{d} ; {all}{law}");
        let check = |d: &str, want: bool| if want { yes(&text(d)) } else { no(&text(d), "P = ") };
        check(LE, order);
        // 対称的で、反射的でも推移的でもない（0 ↔ 1 ↔ 2）
        check("W=(⦃0,1,2⦄) ; R=(⦃(0,1),(1,0),(1,2),(2,1)⦄)", sym);
        // 同値関係はどれも
        check("W=(⦃0,1,2⦄) ; R=⦃(x,y)∣((x,y)∈W×W)∧((x-y)%%2=0)⦄", true);
        // 指示の図は、どれも壊れる
        check("W=(⦃0,1,2,3⦄) ; R=(⦃(0,1),(1,2),(2,0),(2,3)⦄)", false);
    }
    yes(&format!("{F} ; {all}□_(R)P=W∖◇_(R)(W∖P)"));
    no(&format!("{F} ; {all}□_(R)P=◇_(R)P"), "P = ");
    no(&format!("{F} ; {all}□_(R)P=P"), "P = ");
    yes(&format!("{F} ; @exists(P∈{{cal_P}} (W)) □_(R)P=P"));
}

/// 矢印の図: ● が答え、押した点の理由、⚙ の性質。点の場所は ⚙ で動かない
#[test]
fn arrow_pictures() {
    let row = format!("{F} ; □_(R)P");
    let (c, r) = rows(&row, true);
    let over = c.over(&r).expect("ボタン");
    assert!(over.actions.iter().any(|a| a.what == Act::Set("modal".into(), "arrows".into())));
    let first = scene(&row, &["modal=arrows"]);
    assert_eq!((on(&first, Role::Closed), on(&first, Role::Open)), (vec![1, 3], vec![0, 2]));
    assert_eq!(names(&first), ["0", "1", "2（P）", "3（P）"]);
    assert!(first.kind.contains("{1, 3}"), "{}", first.kind);
    noted(&first, "× 反射的・× 推移的・× 対称的");
    // どちらかの層に、点の場所がある
    let at = |s: &Scene| -> Vec<Vec<f64>> {
        let layer = |role| s.points.iter().find(|l| l.role == role).map(|l| l.points.clone()).unwrap_or_default();
        let (a, b) = (layer(Role::Closed), layer(Role::Open));
        a.chunks(3).zip(b.chunks(3)).map(|(p, q)| if p[0].is_finite() { p.to_vec() } else { q.to_vec() }).collect()
    };
    for (set, note) in [
        ("modalat=3", "3 からは矢印が出ていないので、□P に入る"),
        ("modalat=2", "2 からの矢印の先 0 が P に入らないので、□P に入らない"),
        ("modalat=1", "1 からの矢印の先 2 はすべて P に入るので、□P に入る"),
        ("modalshow=refl", "0 から自分への矢印が無い"),
        ("modalshow=trans", "0 → 1 → 2 なのに 0 → 2 が無い"),
        ("modalshow=sym", "0 → 1 なのに 1 → 0 が無い"),
    ] {
        let s = scene(&row, &["modal=arrows", set]);
        noted(&s, note);
        assert_eq!(at(&s), at(&first), "{set}");
    }
    noted(&scene(&row, &["modal=arrows", "modalshow=refl"]), "16 個の P をすべて調べて");
    let d = scene(&format!("{F} ; ◇_(R)P"), &["modal=arrows", "modalat=3"]);
    assert_eq!(on(&d, Role::Closed), [1, 2]);
    noted(&d, "3 からは矢印が出ていないので、◇P に入らない");
    // 定義の文でも同じ図。順序は、反射的で推移的
    let long = scene(&format!("{F} ; ⦃x∣(x∈W)∧(@forall(y∈W) (x,y)∈R⇒y∈P)⦄"), &["modal=arrows"]);
    assert_eq!((names(&long), on(&long, Role::Closed)), (names(&first), vec![1, 3]));
    let le = scene(&format!("{LE} ; P=(⦃2,3⦄) ; □_(R)P"), &["modal=arrows", "modalshow=trans"]);
    noted(&le, "□P ⊆ □□P は、どの P でも成り立つ（16 個の P のすべてで確かめた）");
}

/// 0 ≤ 1、0 ≤ 2 の上に閉じた集合（指示の表）
#[test]
fn up_closed_sets() {
    assert!(kind("W=(⦃0,1,2⦄) ; R=(⦃(0,0),(1,1),(2,2),(0,1),(0,2)⦄) ; {Up}(W,R)").contains("5 個: ∅, {1}, {2}, {1, 2}, {0, 1, 2}"));
    let value = |t: &str, want: &str| assert!(kind(&format!("{V} ; {t}")).contains(&format!("値は {want}（")), "{t}: {}", kind(&format!("{V} ; {t}")));
    value("¬_(K)⦃1⦄", "{2}");
    value("¬_(K)¬_(K)⦃1⦄", "{1}");
    value("⦃1⦄∨_(K)¬_(K)⦃1⦄", "{1, 2}");
    value("¬_(K)⦃1⦄∨_(K)¬_(K)¬_(K)⦃1⦄", "{1, 2}");
    value("⦃1⦄⇒_(K)⦃2⦄", "{2}");
    value("⦃1,2⦄⇒_(K)⦃1⦄", "{1}");
    value("⦃1⦄⇒_(K)⦃1,2⦄", "{0, 1, 2}");
    no(&format!("{V} ; K⊨p∨¬p"), "p = {1}");
    no(&format!("{V} ; K⊨¬p∨¬¬p"), "p = {1}");
    no(&format!("{V} ; K⊨¬¬p=p"), "p = {1, 2}");
    yes(&format!("{V} ; K⊨p⇒¬¬p"));
    yes(&format!("{V} ; K⊨¬¬¬p=¬p"));
    // 1 本の鎖では、¬p∨¬¬p は成り立ち、p∨¬p は成り立たない
    let chain = "W=(⦃0,1,2⦄) ; K=({Up}(W,<=),⊆)";
    yes(&format!("{chain} ; K⊨¬p∨¬¬p"));
    no(&format!("{chain} ; K⊨p∨¬p"), "p = {2}");
    let s = scene(&format!("{chain} ; K⊨¬p∨¬¬p"), &[]);
    assert_eq!((names(&s), on(&s, Role::Closed)), (vec!["0", "1", "2"], vec![0, 1, 2]));
    // 図: 値に入らない点が ○
    let s = scene(&format!("{V} ; K⊨p∨¬p"), &[]);
    assert_eq!((names(&s), on(&s, Role::Open)), (vec!["0", "1（p）", "2"], vec![0]));
    noted(&s, "{0}（ここでは成り立たない）");
}

/// 台を定義の文・書き並べた開集合・¬ の式で書いても、同じ代数
#[test]
fn finite_topologies() {
    let w = "W=(⦃0,1,2⦄) ; R=(⦃(0,0),(1,1),(2,2),(0,1),(0,2)⦄)";
    let t = "T=(⦃∅,⦃1⦄,⦃2⦄,⦃1,2⦄,⦃0,1,2⦄⦄)";
    let not = "K=(T,∩,∪,U↦@cupof⦃V∣(V∈T)∧(V∩U=∅)⦄,∅,⦃0,1,2⦄)";
    for d in [
        format!("{w} ; T={{Up}}(R) ; K=(T,⊆)"),
        format!("{w} ; T=⦃U⊆W∣@forall(x∈U) @forall(y∈W) (x,y)∈R⇒y∈U⦄ ; K=(T,⊆)"),
        format!("{w} ; K=(⦃U∣(U∈{{cal_P}} (W))∧(@forall(x∈U) @forall(y∈W) (x,y)∈R⇒y∈U)⦄,⊆)"),
        format!("{t} ; K=(T,⊆)"),
        format!("{t} ; {not}"),
    ] {
        assert!(kind(&format!("{d} ; ¬_(K)⦃1⦄")).contains("値は {2}（"), "{d}");
        no(&format!("{d} ; K⊨¬p∨¬¬p"), "p = {1}");
        yes(&format!("{d} ; K⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
    }
    // 内部 = 入っている開集合の和、閉包 = 交わらない開集合の和の外
    let same = |a: &str, b: &str| assert_eq!(kind(&format!("{t} ; A=(⦃0,2⦄) ; {a}")), kind(&format!("{t} ; A=(⦃0,2⦄) ; {b}")), "{a}");
    same("@relint(T) (A)", "@cupof⦃V∣(V∈T)∧(V⊆A)⦄");
    same("@relcl(T) (A)", "(@cupof T)∖(@cupof⦃V∣(V∈T)∧(V∩A=∅)⦄)");
    let shown = |r: &str, want: &str| assert!(kind(&format!("{t} ; A=(⦃0,2⦄) ; {r}")).contains(want), "{r}: {}", kind(&format!("{t} ; A=(⦃0,2⦄) ; {r}")));
    shown("@relint(T) (A)", ": 2）");
    shown("@relcl(T) (A)", ": 0, 2）");
    shown("@relcl(T) (⦃1⦄)", ": 0, 1）");
    shown("@relbd(T) (A)", ": 0）");
    shown("@relext(T) (A)", ": 1）");
    // T が集合の集合でなければ、今までの相対位相
    assert!(typed("Y=⦃x∣x∈([0,2])⦄ ; A=⦃x∣x∈((1,3))⦄ ; @relint(Y) (A)").contains("(1, 2]"));
}

/// 数直線の開集合: ¬U = int(ℝ∖U)。台と演算の行があるときだけ
#[test]
fn open_sets_of_the_line() {
    let u = format!("{OPEN} ; U=((-1,0)∪(0,1))");
    for (short, long, shown) in [
        ("¬_(K)U", "@interior(ℝ∖U)", "(−∞, −1) ∪ (1, ∞)"),
        ("¬_(K)¬_(K)U", "@interior(@cl(U))", "(−1, 1)"),
        ("U∨_(K)¬_(K)U", "U∪@interior(ℝ∖U)", "(−∞, −1) ∪ (−1, 0) ∪ (0, 1) ∪ (1, ∞)"),
        ("U⇒_(K)(-1,0)", "@interior((ℝ∖U)∪(-1,0))", "(−∞, 0) ∪ (1, ∞)"),
        ("U∧_(K)(-1/2,5)", "U∩(-1/2,5)", "(−0.5, 0) ∪ (0, 1)"),
    ] {
        let k = typed(&format!("{u} ; {short}"));
        assert!(k.contains(shown), "{short}: {k}");
        assert_eq!(k, typed(&format!("{u} ; {long}")), "{short}");
    }
    no(&format!("{u} ; ¬_(K)¬_(K)U=U"), "0 は左にあって");
    yes(&format!("{u} ; ¬_(K)¬_(K)¬_(K)U=¬_(K)U"));
    yes(&format!("{u} ; V=(-1,1) ; ¬_(K)¬_(K)U=V"));
    // 順序だけ・定義の文の台でも同じ
    for k in ["K=({cal_O}(ℝ),⊆)", "K=(⦃U⊆ℝ∣@interior(U)=U⦄,∩,∪,U↦@interior(ℝ∖U),∅,ℝ)", "K=(⦃U∣(U∈{cal_P} (ℝ))∧(U=U^(°))⦄,⊆)"] {
        assert!(typed(&format!("{k} ; U=((-1,0)∪(0,1)) ; ¬_(K)¬_(K)U")).contains("(−1, 1)"), "{k}");
    }
    // 代数の行が無ければ、ふつうの補集合のまま（閉集合）
    assert!(typed("U=((-1,0)∪(0,1)) ; ℝ∖U").contains("[1, ∞)"));
}

/// 開集合は無限個: 反例があれば偽、無ければ「決められない」（真と言わない）
#[test]
fn open_set_laws_are_only_refuted() {
    for (f, shown) in [("x∨¬x", "x = "), ("¬¬x=x", "x = "), ("¬x∨¬¬x", "x = "), ("¬(x∧y)=¬x∨¬y", "y = ")] {
        no(&format!("{OPEN} ; K⊨{f}"), shown);
    }
    for f in ["x⇒¬¬x", "x∧(y∨z)=(x∧y)∨(x∧z)", "¬¬¬x=¬x", "¬(x∨y)=¬x∧¬y"] {
        let k = kind(&format!("{OPEN} ; K⊨{f}"));
        assert!(k.contains("決められません") && k.contains("すべてを調べたのではない") && !k.contains("（真）"), "{f}: {k}");
    }
    let s = scene(OPEN, &[]);
    noted(&s, "× 補元");
    assert!(!s.notes.iter().any(|n| n.starts_with('○')), "{:?}", s.notes);
    error("K=({cal_O}(ℝ),∩,∪,()^(c),∅,ℝ)", "int(ℝ ∖ U)");
    error("K=({cal_O}(ℝ),∩,∪,U↦ℝ∖U,∅,ℝ)", "開集合になりません");
    error(&format!("{OPEN} ; @forall(U∈K) ¬_(K)¬_(K)U=U"), "無限個");
}

/// U=(-1,0) は、集合と決まる所でだけ区間
#[test]
fn intervals_named_like_points() {
    let u = "U=(-1,0)";
    for (row, want) in [("@interior(U)", "(−1, 0)"), ("U∪(0,1)", "(−1, 0) ∪ (0, 1)"), ("ℝ∖U", "(−∞, −1] ∪ [0, ∞)"), ("@interior(conj(U))", "(−1, 0)"), ("@cl(U)", "[−1, 0]")] {
        let k = typed(&format!("{u} ; {row}"));
        assert!(k.contains(want), "{row}: {k}");
        assert_eq!(k, typed(&row.replace("conj(U)", "@cl((-1,0))").replace('U', "(-1,0)")), "{row}");
    }
    assert!(typed("U=(-1,0) ; V=(0,1) ; U∪V").contains("(−1, 0) ∪ (0, 1)"));
    assert!(typed("U=(-a,0) ; a=2 ; U∪(1,2)").contains("(−2, 0) ∪ (1, 2)"));
    assert!(typed("U=(-1,0) ; V=(U∪(0,1)) ; @interior(ℝ∖V)").contains("(−∞, −1) ∪ (1, ∞)"));
    yes("U=(-1,0) ; -1/2∈U");
    no("U=(-1,0) ; 0∈U", "");
    yes("U=(-1,0) ; U⊆ℝ");
    no("U=(-1,0) ; V=(0,1) ; @interior(ℝ∖@interior(ℝ∖(U∪V)))=U∪V", "0 は左");
    yes("U=(-1,0) ; @interior(conj(U))=U");
    no("U=((-1,0)∪(0,1)) ; (-1,1)=U", "0 は左");
    yes("U=((-1,0)∪(0,1)) ; (-1,1)=@interior(conj(U))");
    assert!(typed("U=(0,∞) ; ℝ∖U").contains("(−∞, 0]"));
    // 台と順序の組・2 つの集合の組は、区間ではない
    yes("D=(⦃1,2,3,6⦄) ; K=(D,∣) ; @forall(a∈K) a∧_(K)6=a");
    no("D=(⦃1,2,3,6⦄) ; x≼y⇔y%%x=0 ; K=(D,≼) ; @forall(a∈K) @forall(b∈K) a∧_(K)b=1", "a = 2");
    // 行の中で動く文字 U は、区間の行の U ではない
    let k = typed(&format!("{OPEN} ; U=(-1,0) ; V=(0,1) ; U⇒_(K)V"));
    assert!(k.contains("(−∞, −1) ∪ (0, ∞)"), "{k}");
    yes("V=(0,1) ; T=(⦃∅,⦃1⦄,⦃1,2⦄⦄) ; @relint(T) (⦃1⦄)=@fracpart(1)");
    // 点の読みは、前のまま
    for (row, want) in [("U", "点"), ("conj(U)", "点")] {
        assert_eq!(typed(&format!("{u} ; {row}")), want, "{row}");
    }
    yes("U=(-1,0) ; A=⦃(x,y)∣x^(2)+y^(2)<=4⦄ ; U∈A");
    no("U=(-3,0) ; A=⦃(x,y)∣x^(2)+y^(2)<=4⦄ ; U∈A", "");
    // 区間の行が変われば、使う行を計算し直す
    let (c, row) = rows("U=(-1,0) ; U∪(0,1)", true);
    assert!(c.used(&row).unwrap().contains(&"U".to_string()));
}

/// 3 本の直線（どれも違う）
const LINES: &str = "a=@span((1,0)) ; b=@span((1,1)) ; c=@span((0,1))";
const SUB: &str = "L=(⦃⦃0⦄,a,b,c,ℝ^(2)⦄,∩,+,()^(⟂),⦃0⦄,ℝ^(2))";

/// 部分空間の値（直線は、図の線の両端の向き）
#[track_caller]
fn space(text: &str, want: &str) {
    let k = kind(text);
    assert!(k.contains(&format!("答えは {want}）")), "{text}: {k}");
}

/// 分配の法則の両辺が、違う部分空間になる
#[test]
fn three_lines_break_distribution() {
    for (row, want) in [
        ("a∩(b+c)", "a"), ("(a∩b)+(a∩c)", "{0}"), ("a∩b", "{0}"), ("a+b", "ℝ²"), ("a+a", "a"), ("b∩ℝ^(2)", "b"), ("b+⦃0⦄", "b"), ("a^(⟂)", "span{(0, 1)}"),
        ("b^(⟂)", "span{(−1, 1)}"), ("(a+b)^(⟂)", "{0}"), ("⦃u+v∣u∈a,v∈b⦄", "ℝ²"), ("a∩@span((2,0))", "a"),
    ] {
        space(&format!("{LINES} ; {row}"), want);
    }
    // 束の記号でも、台の書き方を変えても同じ
    for l in [SUB, "L=(⦃⦃0⦄,a,b,c,ℝ^(2)⦄,⊆)", "L={Sub}(a,b,c)", "L=(⦃⦃(0,0)⦄,a,b,c,ℝ^(2)⦄,∩,+,⦃(0,0)⦄,ℝ^(2))"] {
        let d = format!("{LINES} ; {l}");
        space(&format!("{d} ; a∧_(L)(b∨_(L)c)"), "a");
        space(&format!("{d} ; (a∧_(L)b)∨_(L)(a∧_(L)c)"), "{0}");
        space(&format!("{d} ; ¬_(L)a"), "span{(0, 1)}");
        no(&format!("{d} ; a∧_(L)(b∨_(L)c)=(a∧_(L)b)∨_(L)(a∧_(L)c)"), "左辺は a、右辺は {0}");
        no(&format!("{d} ; L⊨x∧(y∨z)=(x∧y)∨(x∧z)"), "x = a、y = b、z = c");
        yes(&format!("{d} ; L⊨x∨y=y∨x"));
        yes(&format!("{d} ; a∧_(L)b<=_(L)c"));
        assert!(kind(&d).contains("元 5 個: {0}・a・b・c・ℝ²"), "{}", kind(&d));
        let s = scene(&d, &[]);
        noted(&s, "× 分配（反例 x = a, y = b, z = c）");
        assert_eq!(names(&s), ["{0}", "a", "b", "c", "ℝ²"]);
    }
    pair(&format!("{LINES} ; {SUB}"), "a∧_(L)(b∨_(L)c)", "a∩(b+c)");
    no(&format!("{LINES} ; a∩(b+c)=(a∩b)+(a∩c)"), "左辺は a、右辺は {0}");
    yes(&format!("{LINES} ; a∩(b+c)=a"));
    yes(&format!("{LINES} ; a^(⟂)=c"));
    no(&format!("{LINES} ; b^(⟂)=c"), "");
    yes(&format!("{LINES} ; a⊆a+b"));
    no(&format!("{LINES} ; a+b⊆a"), "");
    yes(&format!("{LINES} ; a≠b"));
    // 直線を定義の文で書いても
    space("A=⦃t(1,0)∣t∈ℝ⦄ ; B=⦃t(1,1)∣t∈ℝ⦄ ; A∩B", "{0}");
    no("a=⦃t(1,0)∣t∈ℝ⦄ ; b=⦃t(1,1)∣t∈ℝ⦄ ; c=⦃t(0,1)∣t∈ℝ⦄ ; a∩(b+c)=(a∩b)+(a∩c)", "左辺は a、右辺は {0}");
    // 混ぜた式は、括弧が無ければ読まない。3 成分は、空間の計算が答える（文書 37 の LN5）
    error(&format!("{LINES} ; a∩b+c"), "");
    assert!(kind("a=@span((1,0,0)) ; b=@span((1,1,0)) ; a∩b").contains("{0}（0 次元、ℝ³ の中）"));
}

/// 2 つの円: 左は太い直線、右は真ん中の点。直線の名前は両方に
#[test]
fn both_sides_are_drawn() {
    let s = scene(&format!("{LINES} ; a∩(b+c)=(a∩b)+(a∩c)"), &[]);
    assert_eq!(names(&s), ["a", "b", "c", "左辺 = a", "a", "b", "c", "右辺 = {0}"]);
    let thick: Vec<_> = s.lines.iter().filter(|l| l.role == Role::Result).collect();
    assert_eq!(thick.len(), 1);
    assert!(thick[0].points.chunks(3).all(|p| p[0] < 0.0 && p[1].abs() < 1e-9), "左の円の横の直線");
    let dot: Vec<_> = s.points.iter().filter(|l| l.role == Role::Result).collect();
    assert_eq!((dot.len(), dot[0].points[0] > 0.0), (1, true));
}

/// 直線を回して重なっても、誤りにならない。重なった瞬間だけ、分配が成り立つ
#[test]
fn turning_a_line_never_fails() {
    for k in 0..=24 {
        let t = k as f64 / 24.0;
        let d = format!("a=@span((1,0)) ; b=@span((1,1)) ; c=@span((cos(pi*p),sin(pi*p))) ; p={t} ; L={{Sub}}(a,b,c)");
        let (same, size) = match k {
            0 | 24 => ("a = c", 4),
            6 => ("b = c", 4),
            _ => ("", 5),
        };
        let l = kind(&d);
        assert!(l.contains(&format!("元 {size} 個")) && l.contains(same), "p = {t}: {l}");
        let law = format!("{d} ; a∩(b+c)=(a∩b)+(a∩c)");
        if size == 5 { no(&law, "右辺は {0}") } else { yes(&law) }
        kind(&format!("{d} ; L⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
        kind(&format!("{d} ; c^(⟂)"));
    }
    // 直交する空間が全部そろう台では、¬ の法則も調べる
    let s = scene("a=@span((1,2)) ; b=@span((-2,1)) ; L={Sub}(a,b)", &[]);
    noted(&s, "○ べき等・交換・結合・吸収・0 と 1・分配・二重否定・ド・モルガン・補元");
    // 直線の行が変われば、使う行を計算し直す
    let (c, row) = rows(&format!("{LINES} ; {SUB} ; a∧_(L)(b∨_(L)c)=a"), true);
    let used = c.used(&row).unwrap();
    assert!(["a", "b", "c"].iter().all(|n| used.contains(&n.to_string())), "{used:?}");
}
