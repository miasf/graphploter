//! 束のハッセ図・順序だけの代数・含意と補元・演算から作れる関数（文書 32 の BA5）。答えは手で計算したもの。
//! 短い書き方と、定義をそのまま書いた行が同じ答えになることを、いつも対で見る（LaTeX からの対は `boolean_pairs.rs`）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Role, Scene};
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

#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        let v = c.mesh(&row).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{k}）"));
        assert!((got - want).abs() < 1e-9, "{text} = {got}（答え {want}）");
    }
}

/// `text` の最後の行を、⚙ の値 `set` で描いた絵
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

/// 後ろに印の付いた名前（`4（a⇒b）`）
fn marked(s: &Scene) -> Vec<&str> {
    s.labels.iter().map(|l| l.text.as_str()).filter(|t| t.contains('（')).collect()
}

/// 役目ごとの点の数
fn dots(s: &Scene, role: Role) -> usize {
    s.points.iter().filter(|l| l.role == role).map(|l| l.len()).sum()
}

const D12: &str = "D=(⦃1,2,3,4,6,12⦄) ; K=(D, gcd , lcm ,x↦((12)/(x)),1,12)";
const D30: &str = "D=(⦃1,2,3,5,6,10,15,30⦄) ; K=(D, gcd , lcm ,x↦((30)/(x)),1,30)";
const D36: &str = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; K=(D, gcd , lcm ,x↦((36)/(x)),1,36)";
/// 同じ束を、順序だけから
const O30: &str = "D=(⦃1,2,3,5,6,10,15,30⦄) ; K=(D,∣)";
const O36: &str = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; x≼y⇔y%%x=0 ; K=(D,≼)";
/// 0 < a, b, c < 1 の形
const M3: &str = "F=(⦃∅,⦃1⦄,⦃2⦄,⦃3⦄,⦃1,2,3⦄⦄,⊆)";
/// 五角形: ∅ < {1} < {1,2} < {1,2,3}、∅ < {3} < {1,2,3}
const N5: &str = "F=(⦃∅,⦃1⦄,⦃1,2⦄,⦃3⦄,⦃1,2,3⦄⦄,⊆)";

/// 指示の表の、元と線の数・補元の無い元・法則
#[test]
fn hasse_diagrams_of_divisors() {
    for (n, d, elements, lines) in [(12, D12, 6, 7), (30, D30, 8, 12), (36, D36, 9, 12)] {
        let s = scene(&format!("{d} ; {{hasse}} (K)"), &[]);
        assert_eq!(s.kind, format!("ハッセ図 K（元 {elements} 個、線 {lines} 本）"), "{n}");
        // 線 1 本 = 2 つの端と切れ目
        assert_eq!(s.lines[0].len(), 3 * lines);
        assert_eq!((s.labels.len(), dots(&s, Role::Closed), dots(&s, Role::Open)), (elements, elements, 0));
        noted(&s, "分配の法則は成り立ちます");
        noted(&s, "モジュラーの法則は成り立ちます");
    }
    noted(&scene(&format!("{D12} ; {{hasse}} (K)"), &[]), "補元の無い元: 2, 6");
    noted(&scene(&format!("{D30} ; {{hasse}} (K)"), &[]), "どの元にも補元があります");
    noted(&scene(&format!("{D30} ; {{hasse}} (K)"), &[]), "原子（いちばん下のすぐ上の元）: 2, 3, 5");
    noted(&scene(&format!("{D36} ; {{hasse}} (K)"), &[]), "補元の無い元: 2, 3, 6, 12, 18");
}

/// 線は、割り切るすぐ上の元だけを結ぶ。上の元ほど高い
#[test]
fn lines_join_neighbours() {
    let s = scene(&format!("{D12} ; {{hasse}} (K)"), &[]);
    let at: Vec<[f64; 3]> = s.points[0].points.chunks(3).map(|p| [p[0], p[1], p[2]]).collect();
    let names = [1, 2, 3, 4, 6, 12];
    let find = |p: &[f64]| names[at.iter().position(|q| q[0] == p[0] && q[1] == p[1]).unwrap()];
    let mut found: Vec<(i32, i32)> = s.lines[0].points.chunks(9).map(|l| (find(&l[0..3]), find(&l[3..6]))).collect();
    found.sort_unstable();
    assert_eq!(found, [(1, 2), (1, 3), (2, 4), (2, 6), (3, 6), (4, 12), (6, 12)]);
    for (a, b) in found {
        let y = |v: i32| at[names.iter().position(|n| *n == v).unwrap()][1];
        assert!(y(a) < y(b), "{a} は {b} より下");
    }
}

/// 元を選んでも・⚙ を替えても・表示範囲を動かしても、点の場所は変わらない
#[test]
fn nodes_do_not_move() {
    let row = format!("{D36} ; {{hasse}} (K)");
    let first = scene(&row, &[]).points[0].points.clone();
    for set in [&["ordershow=path"][..], &["ordershow=imp", "ordera=4", "orderb=1"], &["ordershow=comp", "ordera=3"], &["ordershow=neg"], &["ordershow=imp", "ordertap=b"]] {
        assert_eq!(scene(&row, set).points[0].points, first, "{set:?}");
    }
    let (c, r) = rows(&row, true);
    let Ok(Plot::Scene(s)) = c.half(40.0).plot(&r) else { panic!() };
    assert_eq!(s.points[0].points, first);
    assert!(s.actions.iter().any(|a| a.label == "図に合わせて拡大"));
    // 代数の行の ⚙ でも、順序から作った同じ束でも、同じ図
    assert_eq!(scene(D36, &["draw=hasse"]).points[0].points, first);
    assert_eq!(scene(O36, &[]).points[0].points, first);
}

/// 含意は、束の順序で最大の z。¬a∨b と違えば、そう言う
#[test]
fn implication_is_the_largest_in_the_order() {
    for (text, want) in [("6⇒_(K)2", 4.0), ("6⇒_(K)1", 1.0), ("4⇒_(K)2", 18.0), ("(6⇒_(K)1)⇒_(K)1", 36.0), ("1+(6⇒_(K)2)", 5.0)] {
        value(&format!("{D36} ; {text}"), want);
        value(&format!("{O36} ; {text}"), want);
    }
    assert!(kind("D=(⦃1,2,3,4,6,9,12,18,36⦄) ; max ⦃z∣(z∈D)∧( gcd (6,z)∣2)⦄").contains("max S = 4"));
    no(&format!("{D36} ; (6⇒_(K)2)=(¬_(K)6∨_(K)2)"), "");
    yes(&format!("{D30} ; (6⇒_(K)10)=(¬_(K)6∨_(K)10)"));
    yes(&format!("{D36} ; (6⇒_(K)2)=4"));
    // どちらの定義で読んだか・もう 1 つにするボタン
    let (c, row) = rows(&format!("{D36} ; 6⇒_(K)2"), true);
    let over = c.over(&row).expect("読み方の知らせ");
    noted(&over, "a∧z ≤ b となる最大の z と読みました");
    assert_eq!(over.actions.len(), 1);
    // ¬a∨b と決めた行があれば、その値で、知らせも出ない
    let own = format!("{D36} ; a⇒_(K)b=¬_(K)a∨_(K)b ; 6⇒_(K)2");
    value(&own, 6.0);
    let (c, row) = rows(&own, true);
    assert!(c.over(&row).is_none_or(|s| s.notes.is_empty()));
    // 同じ値の代数では、何も言わない
    let (c, row) = rows(&format!("{D30} ; 6⇒_(K)10"), true);
    assert!(c.over(&row).is_none_or(|s| s.notes.is_empty()));
    // 関数の中・∀・スライダー
    value(&format!("{D36} ; f(a,b)=a⇒_(K)b ; f(6,2)"), 4.0);
    value(&format!("a=6 ; {D36} ; a⇒_(K)2"), 4.0);
    yes(&format!("{D36} ; @forall(a∈K) @forall(b∈K) a∧_(K)(a⇒_(K)b)<=_(K)b"));
    yes(&format!("{D36} ; @forall(a∈K) @forall(b∈K) @forall(c∈K) (a∧_(K)c<=_(K)b⇔c<=_(K)a⇒_(K)b)"));
    no(&format!("{D36} ; @forall(a∈K) @forall(b∈K) (a⇒_(K)b)=(¬_(K)a∨_(K)b)"), "a = 2、b = 1");
    yes(&format!("{D36} ; K⊨x∧(x⇒y)=x∧y"));
    no(&format!("{D36} ; K⊨(x⇒0)⇒0=x"), "x = 2");
}

/// 逆向きの順序では、数の大小の max と、束の順序の max が違う
#[test]
fn largest_is_not_the_largest_number() {
    let r = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; K=(D, lcm , gcd ,x↦((36)/(x)),36,1)";
    // lcm(6, z) が 12 の倍数: z = 4, 12, 36。この順序でいちばん上は 4
    value(&format!("{r} ; 6⇒_(K)12"), 4.0);
    value(&format!("{r} ; max ⦃z∣(z∈D)∧(6∧_(K)z<=_(K)12)⦄"), 4.0);
    value(&format!("{r} ; @choicemax(K) ⦃z∣(z∈D)∧( lcm (6,z)%%12=0)⦄"), 4.0);
    value(&format!("{r} ; @choicemin(K) ⦃z∣(z∈D)∧( lcm (6,z)%%12=0)⦄"), 36.0);
    assert!(kind("D=(⦃1,2,3,4,6,9,12,18,36⦄) ; max ⦃z∣(z∈D)∧( lcm (6,z)%%12=0)⦄").contains("max S = 36"));
    // 演算の行の max も、束の順序
    let own = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; K=(D, lcm , gcd ,36,1) ; a⇒_(K)b= max ⦃z∣(z∈D)∧(a∧_(K)z<=_(K)b)⦄";
    value(&format!("{own} ; 6⇒_(K)12"), 4.0);
    // 関数の中の最大も
    value(&format!("{r} ; f(x)= max ⦃z∣(z∈D)∧(x∧_(K)z<=_(K)12)⦄ ; f(6)"), 4.0);
    value(&format!("{r} ; f(x,y)= max ⦃z∣(z∈D)∧(x∧_(K)z<=_(K)y)⦄ ; f(6,12)+f(6,18)"), 13.0);
    // 区間の台の max は、今までどおり数の最大
    let l = "L=([0,1], min , max ,x↦1-x,0,1) ; a⇒_(L)b= max ⦃z∣(z∈[0,1])∧(a∧_(L)z<=_(L)b)⦄";
    value(&format!("{l} ; 0.8⇒_(L)0.3"), 0.3);
    value(&format!("{l} ; 0.2⇒_(L)0.3"), 1.0);
    // 最大の元が無ければ、極大の元を言う（2 と 3 のどちらも、相手の上でない）
    error(&format!("{D36} ; @choicemax(K) ⦃z∣(z∈D)∧(z<=3)⦄"), "極大の元は 2, 3");
    assert!(kind("D=(⦃1,2,3,4,6,9,12,18,36⦄) ; max ⦃z∣(z∈D)∧(z<=3)⦄").contains("max S = 3"));
    error(&format!("{D36} ; @choicemax(K) ⦃z∣(z∈D)∧(z<1)⦄"), "1 つもありません");
}

/// 順序だけから作った束は、演算で書いた束と同じ
#[test]
fn lattices_from_an_order_alone() {
    for (ops, order) in [(D30, O30), (D36, O36), (D36, "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; a H b⇔(a,b)∈D×D∧a∣b ; K=(D,H)")] {
        for (a, b) in [(6, 4), (2, 3), (9, 6), (1, 5), (30, 10)] {
            let inside = |v: i32| ops.split([',', '⦃', '⦄']).any(|t| t == v.to_string());
            if !inside(a) || !inside(b) {
                error(&format!("{order} ; {a}∧_(K){b}"), "台の元ではありません");
                continue;
            }
            for op in ["∧", "∨", "⇒"] {
                let (c, row) = rows(&format!("{ops} ; {a}{op}_(K){b}"), true);
                value(&format!("{order} ; {a}{op}_(K){b}"), c.mesh(&row).values()[5]);
            }
        }
        yes(&format!("{order} ; @forall(a∈K) @forall(b∈K) a∧_(K)b= gcd (a,b)"));
        no(&format!("{order} ; @forall(a∈K) @forall(b∈K) a∧_(K)b= min (a,b)"), "a = 2、b = 3");
        yes(&format!("{order} ; K⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
        yes(&format!("{order} ; 2<=_(K)6"));
        no(&format!("{order} ; 2<=_(K)3"), "");
        value(&format!("{order} ; g(x)=x∨_(K)2 ; g(3)"), 6.0);
        value(&format!("{order} ; 0_(K)"), 1.0);
    }
    assert!(kind(O30).starts_with("ブール代数 K（元 8 個、順序 ∣ から）"), "{}", kind(O30));
    assert!(kind(O36).starts_with("束 K（元 9 個、順序 ≼ から）"), "{}", kind(O36));
    // ¬ は a∧z = 0 となる最大の z
    value(&format!("{O30} ; ¬_(K)6"), 5.0);
    value(&format!("{O36} ; ¬_(K)6"), 1.0);
    value(&format!("{O36} ; ¬_(K)¬_(K)6"), 36.0);
    value(&format!("{O36} ; ¬_(K)4"), 9.0);
    yes(&format!("{O30} ; K⊨x∨¬x=1"));
    no(&format!("{O36} ; K⊨x∨¬x=1"), "x = 2");
    // 台を条件で・スライダーで
    yes("n=30 ; D=⦃d∣(d∈ℕ)∧(d∣n)⦄ ; K=(D,∣) ; K⊨¬¬x=x");
    no("n=12 ; D=⦃d∣(d∈ℕ)∧(d∣n)⦄ ; K=(D,∣) ; K⊨¬¬x=x", "x = 2");
    // 向き
    value("D=(⦃1,2,3,6⦄) ; K=(D,>=) ; 2∧_(K)3", 3.0);
    value("D=(⦃1,2,3,6⦄) ; K=(D,<=) ; 2∧_(K)3", 2.0);
    // 部分集合の全部と ⊆
    let p = "P=( {cal_P} (⦃1,2,3⦄),⊆)";
    assert!(kind(p).starts_with("ブール代数 P（元 8 個、順序 ⊆ から）"), "{}", kind(p));
    assert!(kind(&format!("{p} ; ⦃1⦄⇒_(P)⦃2⦄")).starts_with("値は {2, 3}"));
    // 組の台は成分ごと
    assert!(kind("K=(⦃0,1⦄^(2),<=)").starts_with("ブール代数 K（元 4 個"));
    assert!(kind("K=(⦃0,1⦄^(2),<=) ; (0,1)∨_(K)(1,0)").starts_with("値は (1, 1)"));
}

/// 鎖 0 < a < 1 の含意
#[test]
fn chains() {
    for c in ["C=(⦃0,((1)/(2)),1⦄) ; K=(C,<=)", "K=(⦃0,((1)/(2)),1⦄, min , max ,0,1) ; ¬_(K)a= max ⦃z∣(z∈K)∧(a∧_(K)z<=_(K)0)⦄"] {
        value(&format!("{c} ; ¬_(K)((1)/(2))"), 0.0);
        value(&format!("{c} ; ¬_(K)¬_(K)((1)/(2))"), 1.0);
        value(&format!("{c} ; ((1)/(2))∨_(K)¬_(K)((1)/(2))"), 0.5);
    }
    let s = scene("C=(⦃0,((1)/(2)),1⦄) ; K=(C,<=) ; {hasse} (K)", &["ordershow=neg"]);
    assert_eq!(s.arrows.len(), 1);
    noted(&s, "¬¬a = a の元（●）は 0, 1");
    // 札の鎖を、組を並べた順序で
    let r = "R=⦃(0,0),(a,a),(1,1),(0,a),(a,1),(0,1)⦄ ; K=(⦃0,a,1⦄,R)";
    assert!(kind(&format!("{r} ; ¬_(K)a")).starts_with("値は 0"));
    assert!(kind(&format!("{r} ; ¬_(K)¬_(K)a")).starts_with("値は 1"));
    assert!(kind(&format!("{r} ; a∨_(K)¬_(K)a")).starts_with("値は a"));
    // 順序にならない関係は、壊れた法則を反例つきで言う構造の行に
    noted(&scene("R=⦃(0,0),(a,a),(1,1),(0,a),(a,1)⦄ ; K=(⦃0,a,1⦄,R)", &[]), "推移律: 0 R a、a R 1 なのに 0 R 1");
}

/// 分配しない束・モジュラーでない束（部分集合の族と ⊆）
#[test]
fn lattices_that_break_the_laws() {
    yes(&format!("{M3} ; ⦃1⦄∧_(F)(⦃2⦄∨_(F)⦃3⦄)=⦃1⦄"));
    yes(&format!("{M3} ; (⦃1⦄∧_(F)⦃2⦄)∨_(F)(⦃1⦄∧_(F)⦃3⦄)=∅"));
    no(&format!("{M3} ; F⊨x∧(y∨z)=(x∧y)∨(x∧z)"), "x = {1}、y = {2}、z = {3}");
    let s = scene(&format!("{M3} ; {{hasse}} (F)"), &["ordershow=dist"]);
    assert_eq!(s.kind, "ハッセ図 F（元 5 個、線 6 本）");
    noted(&s, "分配の法則は成り立ちません（125 組のうち反例 6 組）");
    noted(&s, "左 x∧(y∨z) = {1}、右 (x∧y)∨(x∧z) = ∅");
    assert_eq!(marked(&s), ["∅（右）", "{1}（x・左）", "{2}（y）", "{3}（z）"]);
    noted(&scene(&format!("{M3} ; {{hasse}} (F)"), &["ordershow=mod"]), "モジュラーの法則は成り立ちます（125 組の全部");
    let s = scene(&format!("{N5} ; {{hasse}} (F)"), &["ordershow=dist", "orderno=2"]);
    noted(&s, "反例 2 組");
    noted(&s, "反例 2: x = {1, 2}");
    let s = scene(&format!("{N5} ; {{hasse}} (F)"), &["ordershow=mod"]);
    noted(&s, "モジュラーの法則は成り立ちません（125 組のうち反例 1 組）");
    noted(&s, "x = {1}、y = {3}、z = {1, 2}（{1} ≤ {1, 2}）");
    // 最大の元が無い含意
    error(&format!("{M3} ; ⦃1⦄⇒_(F)⦃2⦄"), "極大の元は {2}, {3}");
    let s = scene(&format!("{M3} ; {{hasse}} (F)"), &["ordershow=imp", "ordera=1", "orderb=2"]);
    noted(&s, "決まりません。極大の元は {2}, {3}");
    noted(&scene(&format!("{M3} ; {{hasse}} (F)"), &["ordershow=comp", "ordera=1"]), "補元は 2 つ: {2}, {3}");
}

/// 束でない順序・半順序でない関係
#[test]
fn orders_that_are_not_lattices() {
    let p = "D=(⦃2,3,4,6,12⦄) ; K=(D,∣)";
    assert!(kind(p).starts_with("半順序 K（元 5 個") && kind(p).contains("束ではない"), "{}", kind(p));
    let s = scene(p, &[]);
    noted(&s, "2 と 3 の最大の下界が無い（下界が 1 つもありません）");
    assert_eq!(s.labels.len(), 5);
    error(&format!("{p} ; 2∧_(K)3"), "2 と 3 の最大の下界が無い");
    let s = scene("D=(⦃1,2,3,12,18,36⦄) ; {hasse} (D,∣)", &[]);
    noted(&s, "2 と 3 の最小の上界が無い（上界の中の極小の元は 12, 18）");
    // 半順序でない関係は、どの法則が壊れるかの表と、矢印の図（文書 31 の LF6）
    let s = scene("D=(⦃1,2,3⦄) ; a H b⇔(a,b)∈D×D∧a<b ; K=(D,H)", &[]);
    assert!(s.kind.starts_with("構造 K（関係。元 3 個"), "{}", s.kind);
    noted(&s, "反射律: 1 H 1");
    noted(&s, "× 反射");
    noted(&s, "○ 推移");
    error("K=(⦃1,2,3⦄,⊆)", "集合ではありません");
    error("K=(ℕ,<=)", "並べられません");
    error("D=(⦃1,2,3,6⦄) ; K=(D,∣) ; 1+(2∧_(K)5)", "5 は");
}

/// 光らせる元の集まり: 定義の行の集合そのもの
#[test]
fn sets_light_up() {
    for set in ["⦃z∣(z∈D)∧( gcd (6,z)∣2)⦄", "⦃z∣(z∈K)∧(6∧_(K)z<=_(K)2)⦄", "⦃1,2,4⦄"] {
        let s = scene(&format!("{D36} ; {{hasse}} (K,{set})"), &[]);
        noted(&s, "● が選んだ 3 個: 1, 2, 4");
        noted(&s, "最大の元は 4");
        assert_eq!((marked(&s), dots(&s, Role::Open)), (vec!["1（最小）", "4（最大）"], 6), "{set}");
    }
    // 名前を付けた集合・⚙ の「含意」と同じ候補
    noted(&scene(&format!("{D36} ; S=⦃z∣(z∈D)∧( gcd (6,z)∣2)⦄ ; {{hasse}} (K,S)"), &[]), "最大の元は 4");
    let s = scene(&format!("{D36} ; {{hasse}} (K)"), &["ordershow=imp", "ordera=4", "orderb=1"]);
    noted(&s, "{z | 6 ∧ z ≤ 2} = {1, 2, 4}（●）の最大の元が 6 ⇒ 2 = 4");
    noted(&s, "¬a ∨ b で読むと 6（違う）");
    assert_eq!(marked(&s), ["2（b）", "4（a⇒b）", "6（a・¬a∨b）"]);
    let s = scene(&format!("{D36} ; {{hasse}} (K,⦃2,3⦄)"), &[]);
    noted(&s, "最大の元は無く、極大の元は 2, 3");
    error(&format!("{D36} ; {{hasse}} (K,⦃5⦄)"), "5 は、K の台の元ではありません");
}

/// ∧・∨ への道
#[test]
fn paths_to_meet_and_join() {
    let s = scene(&format!("{D36} ; {{hasse}} (K)"), &["ordershow=path", "ordera=3", "orderb=5"]);
    noted(&s, "4 ∧ 9 = 1");
    noted(&s, "4 ∨ 9 = 36");
    assert_eq!(marked(&s), ["1（a∧b）", "4（a）", "9（b）", "36（a∨b）"]);
    assert_eq!(s.lines.len(), 3);
    // 選ぶ側の切り替え
    assert_eq!(s.points[0].pick, "ordera");
    assert_eq!(scene(&format!("{D36} ; {{hasse}} (K)"), &["ordershow=path", "ordertap=b"]).points[0].pick, "orderb");
    // 選んだ番号が台に無ければ、始めの組に戻る
    noted(&scene(&format!("{D12} ; {{hasse}} (K)"), &["ordershow=path", "ordera=8", "orderb=-1"]), "2 ∧ 3 = 1");
}

/// 原子は値の集合
#[test]
fn atoms_are_a_set() {
    value(&format!("{D30} ; {{count}} {{atoms}} (K)"), 3.0);
    value(&format!("{D30} ; {{count}} (⦃a∣(a∈D)∧({{count}} (⦃z∣(z∈D)∧(z∣a)⦄)=2)⦄)"), 3.0);
    value(&format!("{O36} ; {{count}} {{atoms}} (K)"), 2.0);
    let (c, row) = rows(&format!("{D30} ; {{atoms}} (K)"), true);
    c.half(8.0).same(&row, "(⦃2,3,5⦄)");
    yes(&format!("{D30} ; 5∈{{atoms}} (K)"));
    no(&format!("{D30} ; 6∈{{atoms}} (K)"), "");
    let sets = "P=( {cal_P} (⦃1,2,3⦄),∩,∪,()^(c),∅,⦃1,2,3⦄)";
    value(&format!("{sets} ; {{count}} {{atoms}} (P)"), 3.0);
    assert!(kind(&format!("{M3} ; {{atoms}} (F)")).starts_with("値は {{1}, {2}, {3}}"));
    value("K=(⦃1⦄,<=) ; {count} {atoms} (K)", 0.0);
    error("{atoms} (Z)", "Z = (台");
}

/// 関係の行から直に
#[test]
fn diagrams_of_relations() {
    let d = "D=(⦃1,2,3,4,6,12⦄)";
    let want = scene(&format!("{D12} ; {{hasse}} (K)"), &[]).points[0].points.clone();
    for text in ["{hasse} (D,∣)", "a H b⇔(a,b)∈D×D∧a∣b ; {hasse} (H)", "x≼y⇔y%%x=0 ; {hasse} (D,≼)", "R=⦃(x,y)∣((x,y)∈D×D)∧(y%%x=0)⦄ ; {hasse} (R)"] {
        let s = scene(&format!("{d} ; {text}"), &[]);
        assert!(s.kind.ends_with("（元 6 個、線 7 本）"), "{text}: {}", s.kind);
        assert_eq!(s.points[0].points, want, "{text}");
    }
    error(&format!("{d} ; a H b⇔(a,b)∈D×D∧a<b ; {{hasse}} (H)"), "半順序ではありません");
    assert!(scene("{hasse} (⦃1,2,4⦄,∣)", &[]).kind.starts_with("ハッセ図 ({1, 2, 4}, ∣)（元 3 個"));
    error("{hasse} (Z)", "代数の行の名前");
    error("{hasse} ()", "代数の行の名前");
    error("L=([0,1], min , max ,x↦1-x,0,1) ; {hasse} (L)", "並べられない");
    // ∧ が順序にならない代数
    error("x⋆y=x*y ; K=(⦃0,1,-1⦄,⋆, max ) ; {hasse} (K)", "半順序ではありません");
}

/// 含意の 2 つの定義が違う組の表
#[test]
fn table_of_the_two_definitions() {
    let s = scene(D36, &["draw=impdiff"]);
    let c = s.cells.as_ref().expect("表");
    // 下の行（36 ⇒ …）から。6 ⇒ 2 は上から 5 行目・左から 2 列目
    assert_eq!(c.texts[(9 - 5) * 9 + 1], "4／6");
    noted(&s, "2 つの定義で値が違う");
    let s = scene(D30, &["draw=impdiff"]);
    noted(&s, "全部の組で同じ値です");
    assert!(s.cells.is_some_and(|c| c.raster.data.iter().all(|v| *v == 0.0)));
}

/// 演算の組から作れる関数（指示の表の数）
#[test]
fn functions_from_operations() {
    for (ops, n) in [("∧,∨", 4), ("⇒", 6), ("∧,⊕", 8), ("⊕,¬", 8), ("⊼", 16), ("(x,y)↦¬(x∧y)", 16), ("∧,¬", 16), ("∨,∧,0,1", 6), ("¬", 4)] {
        let k = kind(&format!("{{gen}} ({ops})"));
        assert!(k.contains(&format!("から作れる 2 変数の関数は {n} 個（全部で 16 個のうち）")), "{ops}: {k}");
        value(&format!("{{count}} {{gen}} ({ops})"), f64::from(n));
    }
    // 名前・向き・同じ表の別の書き方
    for f in ["f(x,y)=¬(x∧y)", "f(p,q)=1-min(p,q)", "f(x,y)=¬x∨¬y"] {
        value(&format!("{f} ; {{count}} {{gen}} (f)"), 16.0);
    }
    value("f(x,y)=¬x∨y ; {count} {gen} (f)", 6.0);
    value("f(x,y)=x∨¬y ; {count} {gen} (f)", 6.0);
    yes("{count} {gen} (∧,∨)=4");
    no("{count} {gen} (∧,∨)=5", "");
    let s = scene("{gen} (∧,∨)", &["genvars=3"]);
    assert!(s.kind.contains("3 変数の関数は 18 個（全部で 256 個のうち）"), "{}", s.kind);
    error("{gen} (f)", "f を演算として読めません");
    error("f(x,y)=x+y ; {gen} (f)", "0・1 の関数ではありません");
    error("{gen} ()", "演算の記号");
}

/// ▶ は段ごとに増え、終わりは全部
#[test]
fn stages_of_generation() {
    let s = scene("{gen} (⇒)", &[]);
    let f = s.frames.as_ref().expect("段の ▶");
    let shown: Vec<f64> = f.tracks[0].data.chunks(2).map(|v| v[1]).collect();
    // 変数 x, y → x⇒x = 1, x⇒y, y⇒x → (x⇒y)⇒y = x∨y
    assert_eq!(shown, [2.0, 5.0, 6.0]);
    assert_eq!(f.at + 1, f.times.len());
    assert_eq!((dots(&s, Role::Closed), dots(&s, Role::Open), s.labels.len()), (6, 10, 6));
    assert!(s.labels.iter().any(|l| l.text == "x⇒y"));
    noted(&s, "作れない 10 個");
}

/// 今までの読みを変えない: 点の組・数の max。グラフ G=(V,E) は、関係の構造（矢印の図。文書 31 の LF6）
#[test]
fn other_rows_are_untouched() {
    assert_eq!(kind("V=⦃0,1⦄ ; E=⦃(0,1),(1,0)⦄ ; G=(V,E)"), "構造 G（関係。元 2 個）");
    assert_eq!(kind("P=(1,2)"), "P の定義（ベクトル）");
    assert!(kind("D=(⦃1,2,3,4⦄) ; a H b⇔(a,b)∈D×D∧a∣b ; a H b⇔(a,b)∈D×D∧a∣b").contains("点 8 個"));
    assert!(kind(&format!("{D36} ; max ⦃z∣(z∈D)∧(z<=5)⦄")).contains("max S = 4"));
}

/// 使ったスライダー・行の名前（変えたら計算し直す）
#[test]
fn used_names() {
    let (c, row) = rows(&format!("{O36} ; 6⇒_(K)2"), true);
    let used = c.used(&row).unwrap();
    for n in ["K", "D", "≼"] {
        assert!(used.contains(&n.to_string()), "{n}: {used:?}");
    }
    // まだ無い含意の行を後から足したら、計算し直す
    for text in [format!("{D36} ; 6⇒_(K)2"), D36.to_string(), format!("{D36} ; f(x)=x⇒_(K)2 ; f(6)"), format!("{D36} ; {{hasse}} (K)")] {
        let (c, row) = rows(&text, true);
        assert!(c.used(&row).unwrap().contains(&"K⇒".to_string()), "{text}: {:?}", c.used(&row));
    }
    let params = |text: &str, names: &[(&str, f64)]| {
        let (_, row) = rows(text, true);
        let params: graph_core::eval::Params = names.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
        let mut rows = [row];
        let _d = graph_core::generic::install(&text.replace(" ; ", "\n"), &mut rows, &params).unwrap();
        graph_core::views::look(&rows[0], &params, &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "line=true").unwrap().used_params
    };
    assert_eq!(params(&format!("{D36} ; a⇒_(K)2"), &[("a", 6.0)]), ["a"]);
    let n = "D=⦃d∣(d∈ℕ)∧(d∣n)⦄ ; K=(D,∣)";
    for row in ["K", "{hasse} (K)", "2∨_(K)3", "{count} {atoms} (K)"] {
        let text = if row == "K" { n.to_string() } else { format!("{n} ; {row}") };
        assert_eq!(params(&text, &[("n", 12.0)]), ["n"], "{row}");
    }
}
