//! 代数の行 $K=(B,\land,\lor,\lnot,0,1;E)$・添字の演算・妥当と帰結（文書 32 の BA2）。答えは手で計算したもの。
//! 短い書き方と、定義をそのまま書いた行が同じ答えになることを、いつも対で見る（LaTeX からの対は `boolean_pairs.rs`）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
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

/// 偽で、種類の文に `shown`（反例）がある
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

#[track_caller]
fn scene(text: &str) -> Scene {
    let (c, row) = rows(text, true);
    match c.plot(&row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(_) => panic!("{text}: 機能の絵でない"),
        Err(e) => panic!("{text}: {e}"),
    }
}

/// 代数の行の、法則の欄（○ の名前の並び・× の行の並び）
#[track_caller]
fn laws(text: &str) -> (String, Vec<String>) {
    let s = scene(text);
    let yes = s.notes.iter().find_map(|n| n.strip_prefix("○ ")).unwrap_or("").to_string();
    (yes, s.notes.iter().filter_map(|n| n.strip_prefix("× ")).map(String::from).collect())
}

const TWO: &str = "B=(⦃0,1⦄,∧,∨,¬,0,1)";
const THREE: &str = "K=(⦃0,((1)/(2)),1⦄, min , max ,x↦1-x,0,1;⦃1⦄)";
const LOOSE: &str = "K=(⦃0,((1)/(2)),1⦄, min , max ,x↦1-x,0,1;⦃((1)/(2)),1⦄)";
const D30: &str = "D=(⦃1,2,3,5,6,10,15,30⦄) ; K=(D, gcd , lcm ,x↦((30)/(x)),1,30)";
const D36: &str = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; K=(D, gcd , lcm ,x↦((36)/(x)),1,36)";
const FUZZY: &str = "L=([0,1], min , max ,x↦1-x,0,1)";
const FOUR: &str = "M=(⦃0,1⦄^(2),((a,b),(c,d))↦( min (a,c), max (b,d)),((a,b),(c,d))↦( max (a,c), min (b,d)),(a,b)↦(b,a),(0,1),(1,0);⦃(1,0),(1,1)⦄)";
const SETS: &str = "P=( {cal_P} (⦃1,2,3⦄),∩,∪,()^(c),∅,⦃1,2,3⦄)";
const TAGS: &str = "T= @optable(0,u,1;0,0,0,0;u,0,u,u;1,0,u,1) ; S= @optable(0,u,1;0,0,u,1;u,u,u,1;1,1,1,1) ; N= @optable(0,u,1;¬x,1,u,0) ; M=(⦃0,u,1⦄,T,S,N,0,1)";

/// 排中律は代数しだい（指示書の表の 1〜3・7〜9・12・14 番）。定義の側も同じ答え
#[test]
fn excluded_middle_in_each_algebra() {
    yes(&format!("{TWO} ; B⊨x∨¬x"));
    no(&format!("{THREE} ; K⊨x∨¬x"), "x = 1/2");
    no("@forall(x∈⦃0,((1)/(2)),1⦄) max (x,1-x)∈⦃1⦄", "x = 1/2");
    let k = kind(&format!("{LOOSE} ; K⊨x∨¬x"));
    assert!(k.contains("（真）") && k.contains("3 組の全部"), "{k}");
    yes("@forall(x∈⦃0,((1)/(2)),1⦄) max (x,1-x)∈⦃((1)/(2)),1⦄");
    let k = kind(&format!("{D30} ; K⊨x∨¬x=1"));
    assert!(k.contains("（真）") && k.contains("8 組の全部"), "{k}");
    no(&format!("{D36} ; K⊨x∨¬x=1"), "x = 2");
    no("D=(⦃1,2,3,4,6,9,12,18,36⦄) ; @forall(x∈D) lcm (x,((36)/(x)))=36", "x = 2");
    no(&format!("{FUZZY} ; L⊨x∨¬x=1"), "x = 1/2");
    no(&format!("{FOUR} ; M⊨x∨¬x"), "x = (0, 0)");
    yes(&format!("{SETS} ; P⊨x∨¬x=1"));
    no(&format!("{TAGS} ; M⊨x∨¬x"), "x = u");
}

/// 帰結は、前提が指定値に入る割り当てだけを見る（4〜6・13 番）
#[test]
fn consequence() {
    yes(&format!("{THREE} ; x∧¬x⊨_(K)y"));
    assert!(scene(&format!("{THREE} ; x∧¬x⊨_(K)y")).notes.iter().any(|n| n.contains("1 つも無い")));
    no(&format!("{LOOSE} ; x∧¬x⊨_(K)y"), "x = 1/2、y = 0");
    no("@forall(x∈⦃0,((1)/(2)),1⦄) @forall(y∈⦃0,((1)/(2)),1⦄) min (x,1-x)∈⦃((1)/(2)),1⦄⇒y∈⦃((1)/(2)),1⦄", "x = 1/2、y = 0");
    no(&format!("{LOOSE} ; x, ¬x∨y⊨_(K)y"), "x = 1/2、y = 0");
    yes(&format!("{THREE} ; x, ¬x∨y⊨_(K)y"));
    assert!(!scene(&format!("{THREE} ; x, ¬x∨y⊨_(K)y")).notes.iter().any(|n| n.contains("1 つも無い")));
    no(&format!("{FOUR} ; x∧¬x⊨_(M)y"), "x = (1, 1)");
    yes(&format!("{TWO} ; x∧¬x⊨_(B)y"));
    yes(&format!("{TWO} ; x, y⊨_(B)x∧y"));
    no(&format!("{TWO} ; x∨y⊨_(B)x∧y"), "x = 0、y = 1");
    // 帰結と、含意の妥当は別のもの: この含意では、前提 1/2 が外れでも x∧¬x⇒y が 1 にならない
    no(&format!("{THREE} ; a⇒_(K)b= min (1,1-a+b) ; K⊨x∧¬x⇒y"), "x = 1/2、y = 0");
    // 前提が等式
    yes(&format!("{D30} ; x∧y=x⊨_(K)x∨y=y"));
    no(&format!("{D30} ; x∧y=x⊨_(K)x=y"), "x = 1、y = 2");
}

/// 添字の演算と順序（11 番）。0・1 は数のまま
#[test]
fn indexed_operations_are_values() {
    for (text, want) in [("6∧_(K)10", 2.0), ("6∨_(K)10", 30.0), ("¬_(K)6", 5.0), ("¬_(K)(6∧_(K)10)∨_(K)3", 15.0), ("6∧_(K)¬_(K)10", 3.0), ("1_(K)", 30.0), ("0_(K)", 1.0), ("6⇒_(K)10", 10.0), ("1+5∧_(K)4+6", 2.0), ("(3∧_(K)15)*(6∧_(K)10)", 6.0)] {
        value(&format!("{D30} ; {text}"), want);
    }
    value("gcd (6,10)", 2.0);
    yes(&format!("{D30} ; 2<=_(K)6"));
    no(&format!("{D30} ; 6<=_(K)10"), "");
    yes(&format!("{D30} ; 6>=_(K)2"));
    no(&format!("{D30} ; 6<_(K)6"), "");
    yes(&format!("{D30} ; 1<_(K)2<=_(K)6<_(K)30"));
    no(&format!("{D30} ; 1<_(K)2<=_(K)15"), "");
    yes(&format!("{D30} ; (2<=_(K)6)∧(6∧_(K)10≠6)"));
    yes(&format!("{D30} ; 6∧_(K)10=2"));
    no(&format!("{D30} ; 6∧_(K)10=6"), "");
    value(&format!("{FUZZY} ; 0.3∧_(L)0.8"), 0.3);
    value(&format!("{THREE} ; @class([0.5∨¬0.5],K)"), 0.5);
    value(&format!("{TWO} ; @class([1∧0∨1],B)"), 1.0);
    // 定数だけの妥当
    assert_eq!(kind(&format!("{TWO} ; B⊨1∨0")).split('（').nth(1), Some("真）"));
    no(&format!("{TWO} ; B⊨1∧0"), "");
}

/// 閉区間の代数は、今の曲面・判定の道のまま（9・10 番）
#[test]
fn intervals_go_to_the_usual_paths() {
    yes(&format!("{FUZZY} ; L⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
    yes("@forall(x∈[0,1]) @forall(y∈[0,1]) @forall(z∈[0,1]) min (x, max (y,z))= max ( min (x,y), min (x,z))");
    let (c, row) = rows(&format!("{FUZZY} ; z=x∧_(L)y"), true);
    c.clone().solid().same(&row, "z= min (x,y)");
    let (yes, no) = laws(FUZZY);
    assert!(yes.contains("分配") && !yes.contains("補元") && no.len() == 1 && no[0].starts_with("補元"), "{yes} {no:?}");
    // t ノルムの積は、べき等でも分配でもない
    let (yes, no) = laws("L=([0,1],(x,y)↦xy,(x,y)↦x+y-xy,x↦1-x,0,1)");
    assert!(yes.contains("交換") && yes.contains("ド・モルガン") && no.iter().any(|n| n.starts_with("べき等")) && no.iter().any(|n| n.starts_with("分配")), "{yes} {no:?}");
}

/// 法則の欄は、利用者が書いた K⊨s=t と同じ答え
#[test]
fn law_list_agrees_with_rows() {
    let all = [
        ("べき等", "x∨x=x"),
        ("交換", "x∧y=y∧x"),
        ("結合", "x∧(y∧z)=(x∧y)∧z"),
        ("吸収", "x∧(x∨y)=x"),
        ("分配", "x∧(y∨z)=(x∧y)∨(x∧z)"),
        ("二重否定", "¬¬x=x"),
        ("ド・モルガン", "¬(x∧y)=¬x∨¬y"),
        ("補元", "x∨¬x=1"),
    ];
    for (def, name) in [(TWO, "B"), (THREE, "K"), (D30, "K"), (D36, "K"), (FOUR, "M"), (SETS, "P"), (TAGS, "M")] {
        let (yes, _) = laws(def);
        for (law, text) in all {
            let k = kind(&format!("{def} ; {name}⊨{text}"));
            assert_eq!(k.contains("（真）"), yes.contains(law), "{def}: {law} {k}");
        }
    }
    assert!(kind(D30).starts_with("ブール代数 K（元 8 個"), "{}", kind(D30));
    assert!(kind(D36).starts_with("代数 K（元 9 個"), "{}", kind(D36));
}

/// 分配しない束（下と上の間に、比べられない 3 個の元）を演算表で
#[test]
fn a_lattice_that_does_not_distribute() {
    let t = "T= @optable(0,a,b,c,1;0,0,0,0,0,0;a,0,a,0,0,a;b,0,0,b,0,b;c,0,0,0,c,c;1,0,a,b,c,1) ; S= @optable(0,a,b,c,1;0,0,a,b,c,1;a,a,a,1,1,1;b,b,1,b,1,1;c,c,1,1,c,1;1,1,1,1,1,1) ; M=(⦃0,a,b,c,1⦄,T,S,0,1)";
    no(&format!("{t} ; M⊨x∧(y∨z)=(x∧y)∨(x∧z)"), "x = a、y = b、z = c");
    yes(&format!("{t} ; M⊨x∧(y∨x)=x"));
    let s = scene(t);
    assert!(s.notes.iter().any(|n| n.contains("二重否定") && n.contains("調べていません")), "{:?}", s.notes);
    no(&format!("{t} ; a∧_(M)(b∨_(M)c)=(a∧_(M)b)∨_(M)(a∧_(M)c)"), "");
    yes(&format!("{t} ; a∧_(M)(b∨_(M)c)=a"));
    assert!(kind(&format!("{t} ; b∨_(M)c")).starts_with("値は 1"));
    // 補元は 2 つずつ
    yes(&format!("{t} ; @forall(x∈M) @exists(y∈M) (x∧_(M)y=0∧x∨_(M)y=1)"));
    no(&format!("{t} ; @forall(x∈M) @unique(y∈M) (x∧_(M)y=0∧x∨_(M)y=1)"), "x = a");
    no(&format!("{t} ; a<=_(M)b"), "");
    yes(&format!("{t} ; 0<=_(M)b∧b<=_(M)1"));
}

/// 演算を別の行で決める（教科書の書き方）と、組の行は同じもの
#[test]
fn operations_on_their_own_rows() {
    let d = "D=(⦃1,2,3,5,6,10,15,30⦄) ; x∧_(D)y= gcd (x,y) ; x∨_(D)y= lcm (x,y) ; ¬_(D)x=((30)/(x))";
    value(&format!("{d} ; 6∧_(D)10"), 2.0);
    yes(&format!("{d} ; D⊨x∨¬x=1"));
    no(&format!("{d} ; D⊨x∨y=x"), "x = 1、y = 2");
    // 台が集合の名前のままでも、集合として使える
    let (c, row) = rows(&format!("{d} ; D"), true);
    assert!(c.read(&row).unwrap().starts_with("有限集合（8 個"));
    let imp = "D=(⦃1,2,3,4,6,9,12,18,36⦄) ; x∧_(D)y= gcd (x,y) ; x∨_(D)y= lcm (x,y) ; a⇒_(D)b= max ⦃z∣(z∈D)∧(a∧_(D)z<=_(D)b)⦄";
    value(&format!("{imp} ; 6⇒_(D)2"), 4.0);
    assert!(kind("D=(⦃1,2,3,4,6,9,12,18,36⦄) ; max ⦃z∣(z∈D)∧( gcd (6,z)∣2)⦄").contains("max S = 4"));
    assert!(kind(&format!("{d} ; x∧_(D)y= gcd (x,y)")).contains("演算 ∧ の定義"));
    // 組で決めた 4 値を、演算の行で
    let m = "V=⦃0,1⦄^(2) ; (a,b)∧_(V)(c,d)=( min (a,c), max (b,d)) ; (a,b)∨_(V)(c,d)=( max (a,c), min (b,d)) ; ¬_(V)(a,b)=(b,a)";
    no(&format!("{m} ; V⊨x∨¬x=1"), "x = (0, 0)");
    assert!(kind(&format!("{m} ; (1,1)∧_(V)(1,0)")).starts_with("値は (1, 1)"));
}

/// 台を条件で書く: 約数だけの集合・範囲の整数・直積
#[test]
fn carriers_by_conditions() {
    for d in ["D=⦃d∣(d∈ℕ)∧(d∣12)⦄", "n=12 ; D=⦃d∣(d∈ℕ)∧(d∣n)⦄", "D=⦃d∣(d∈ℕ∩[1,12])∧(d∣12)⦄", "D=(⦃1,2,3,4,6,12⦄)"] {
        let k = format!("{d} ; K=(D, gcd , lcm ,x↦((12)/(x)),1,12)");
        assert!(kind(&k).starts_with("代数 K（元 6 個"), "{}", kind(&k));
        no(&format!("{k} ; K⊨x∨¬x=1"), "x = 2");
        yes(&format!("{k} ; K⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
        error(&format!("{k} ; 5∧_(K)3"), "5 は");
    }
    // 並べられない台は、表を作らずに判定へ
    let k = "K=(⦃x∣(x∈ℝ)∧(0<=x<=2)⦄, min , max ,x↦2-x,0,2)";
    yes(&format!("{k} ; K⊨¬¬x=x"));
    no(&format!("{k} ; K⊨x∨¬x=1"), "x = 1");
    assert!(kind("C=⦃0,1⦄ ; K=(C×C,((a,b),(c,d))↦(ac,bd),((a,b),(c,d))↦( max (a,c), max (b,d)),(a,b)↦(1-a,1-b),(0,0),(1,1))").starts_with("ブール代数 K（元 4 個"));
}

/// 決めた記号 ⋆・⊓（16 番）。定義の行が無ければ、⋆ は積のまま
#[test]
fn stars_and_square_caps() {
    let t = "x⋆y= max (0,x+y-1)";
    value(&format!("{t} ; 0.6⋆0.6"), 0.2);
    value("0.6⋆0.6", 0.36);
    value(&format!("{t} ; 1+0.6⋆0.6"), 1.2);
    value(&format!("{t} ; 0.9⋆0.8⋆0.7"), 0.4);
    value(&format!("{t} ; (0.9⋆0.8)-0.1"), 0.6);
    value(&format!("{t} ; a=0.5 ; a⋆0.75"), 0.25);
    value("a=0.5 ; a⋆0.75", 0.375);
    assert_eq!(kind("x⋆y=1"), kind("x*y=1"));
    let (c, row) = rows(&format!("{t} ; z=x⋆y"), true);
    c.clone().solid().same(&row, "z= max (0,x+y-1)");
    no(&format!("{t} ; @forall(x∈[0,1]) x⋆x=x"), "");
    value("x⊓y= gcd (x,y) ; 6⊓10", 2.0);
    error("6⊓10", "⊓ の定義の行");
    // 記号を演算に使う代数
    yes("x⊓y= min (x,y) ; x⊔y= max (x,y) ; K=(⦃0,1,2⦄,⊓,⊔,x↦2-x,0,2) ; K⊨x⊓(y⊔z)=(x⊓y)⊔(x⊓z)");
    no("x⊓y= min (x,y) ; x⊔y= max (x,y) ; K=(⦃0,1,2⦄,⊓,⊔,x↦2-x,0,2) ; K⊨x⊔¬x=1", "x = 1");
}

/// 部分集合の代数: 値は集合、文は今の判定か表
#[test]
fn subsets() {
    let c = Sets::new().def(SETS);
    c.same("⦃1,2⦄∧_(P)⦃2,3⦄", "⦃1,2⦄∩⦃2,3⦄");
    c.same("⦃1⦄∨_(P)⦃2,3⦄", "⦃1,2,3⦄");
    c.same("¬_(P)⦃2⦄", "⦃1,3⦄");
    let k = kind(&format!("{SETS} ; P⊨x∧(y∨z)=(x∧y)∨(x∧z)"));
    assert!(k.contains("（真）") && k.contains("512 組"), "{k}");
    yes(&format!("{SETS} ; @forall(A∈P) A∨_(P)¬_(P)A=⦃1,2,3⦄"));
    no(&format!("{SETS} ; P⊨x∨y=x"), "x = ∅、y = {1}");
    // 差・対称差の右辺を持つ演算
    yes("P=( {cal_P} (⦃1,2⦄),∩,∪,S↦⦃1,2⦄∖S,∅,⦃1,2⦄) ; P⊨¬(x∧y)=¬x∨¬y");
    let (_, no) = laws("P=( {cal_P} (⦃1,2⦄),∩,△,()^(c),∅,⦃1,2⦄)");
    assert!(no.iter().any(|n| n.starts_with("べき等")), "{no:?}");
    // 台の集合に名前
    yes("A=⦃1,2,3,4⦄ ; P=( {cal_P} (A),∩,∪,()^(c),∅,A) ; P⊨x∨¬x=1");
    // 集合を並べた台
    assert!(kind("F=(⦃∅,⦃1⦄,⦃1,2⦄⦄,∩,∪,∅,⦃1,2⦄)").starts_with("代数 F（元 3 個"));
    error("F=(⦃∅,⦃1⦄,⦃2⦄⦄,∩,∪,∅,⦃2⦄)", "{1} ∨ {2} = {1, 2} が、F の台に入りません");
    // 札の部分集合
    let tags = "P=( {cal_P} (⦃a,b,c⦄),∩,∪,()^(c),∅,⦃a,b,c⦄)";
    assert!(kind(tags).starts_with("ブール代数 P（元 8 個"));
    assert!(kind(&format!("{tags} ; ⦃a,b⦄∧_(P)⦃b,c⦄")).starts_with("値は {b}"));
    yes(&format!("{tags} ; ⦃a⦄<=_(P)⦃a,b⦄"));
}

/// 台・表・指定値の誤り（15・18 番）は、どこかを言って止める
#[test]
fn mistakes_name_the_place() {
    error("K=(⦃1,2,3,4⦄, gcd , lcm ,1,4)", "2 ∨ 3 = 6 が、K の台に入りません");
    error("K=(⦃1,2,3,4⦄, gcd , lcm ,1,4) ; 2∧_(K)4", "2 ∨ 3 = 6");
    error("K=(⦃0,1,2⦄, min , max ,x↦2-x,0,2;⦃3⦄)", "指定値 3");
    error("K=(⦃0,1,2⦄, min , max ,x↦2-x,0,5)", "台の元ではありません");
    error("K=(⦃0,u,u,1⦄, min , max ,x↦1-x,0,1)", "同じ元 u が 2 つ");
    error("K=(⦃0,u,1⦄, min , max ,x↦1-x,0,1)", "u のスライダー");
    error(&format!("{D30} ; 6∧_(K)4"), "4 は、K の台の元ではありません");
    error(&format!("{FUZZY} ; 0.3∧_(L)1.8"), "1.8 は、L の台");
    error("x∧_(K)y", "代数 K の行がありません");
    error("K⊨x∨¬x", "代数 K の行がありません");
    error("x∨¬x⊨y", "どの代数で");
    error(&format!("{D30} ; K⊨"), "⊨ の右に");
    error("K=3 ; 1∧_(K)0", "スライダー");
    let bad = |t: &str| format!("T= {t} ; M=(⦃0,u,1⦄,T,T,0,1)");
    error(&bad("@optable(0,u,1;0,0,0,0;u,0,u,;1,0,u,1)"), "u の行・1 の列が空");
    error(&bad("@optable(0,u,1;0,0,0,0;u,0,w,u;1,0,u,1)"), "u の行・u の列の w");
    error(&bad("@optable(0,u;0,0,0;u,0,u;1,0,u)"), "元 1 の列がありません");
    error(&bad("@optable(0,u,u;0,0,0,0;u,0,u,u;1,0,u,1)"), "u が 2 つ");
    error("K=(⦃0,((2)^((1)/(2))),2⦄, min , max ,0,2)", "分数で正確に表せない");
    error("K=(⦃0,1⦄, min , max ,x↦1-x,0)", "0 と 1 に当たる元を 2 つ");
}

/// 同じ名前のスライダー・スライダーの元
#[test]
fn sliders() {
    // 式の文字は、スライダーがあっても、全部の元を動く
    let t = format!("{THREE} ; x=1 ; K⊨x∨¬x");
    no(&t, "x = 1/2");
    assert!(scene(&t).notes.iter().any(|n| n.contains("スライダーの値でなく")));
    // 元がスライダー
    yes("a=0.5 ; K=(⦃0,a,1⦄, min , max ,x↦1-x,0,1) ; K⊨¬¬x=x");
    error("a=0.4 ; K=(⦃0,a,1⦄, min , max ,x↦1-x,0,1) ; K⊨¬¬x=x", "が、K の台に入りません");
    // 代数の名前と同じスライダーがあれば、スライダーのまま
    value("K=3 ; K+1", 4.0);
    value(&format!("{D30} ; a=6 ; a∧_(K)10"), 2.0);
    error(&format!("{D30} ; a=7 ; a∧_(K)10=1 ; K⊨x∧7=7"), "7 は");
}

/// 決めていない含意（D4・17 番）: a∧z ≤ b となる最大の z。¬a∨b と違えば、そう知らせてボタンを出す（BA5）
#[test]
fn implication() {
    value(&format!("{D30} ; 6⇒_(K)10"), 10.0);
    assert!(kind(&format!("{D30} ; max ⦃z∣(z∈D)∧( gcd (6,z)∣10)⦄")).contains("max S = 10"));
    value(&format!("{D36} ; 6⇒_(K)2"), 4.0);
    let own = "a⇒_(K)b= min (1,1-a+b)";
    yes(&format!("{THREE} ; {own} ; K⊨x⇒x"));
    no(&format!("{THREE} ; {own} ; K⊨¬x∨x"), "x = 1/2");
    value(&format!("{THREE} ; {own} ; ((1)/(2))⇒_(K)0"), 0.5);
    let s = scene(&format!("{THREE} ; K⊨x⇒x"));
    assert!(s.kind.contains("（真）") && s.actions.len() == 1 && s.notes.iter().any(|n| n.contains("最大の z") && n.contains("1/2 ⇒ 0")), "{:?}", s.notes);
    // 定義の行の中でも、同じ値
    value(&format!("{D36} ; f(a,b)=a⇒_(K)b ; f(6,2)"), 4.0);
    // 台が区間の代数は、調べ尽くせないので、2 つの定義のどちらかを足すボタン
    let s = scene(&format!("{FUZZY} ; 0.8⇒_(L)0.3"));
    assert!(s.problem.is_some_and(|p| p.contains("⇒ が決まっていません")) && s.actions.len() == 2);
    value(&format!("{D30} ; f(a,b)=a⇒_(K)b ; f(6,10)"), 10.0);
}

/// 代数の名前を引数に取る文の定義（文書 31 の LF4 と 29 の表）・台としての K・部品の組み合わせ
#[test]
fn algebras_in_other_notations() {
    let b = "{Bool} (K):⇔@forall(x∈K) x∨_(K)¬_(K)x=1_(K)";
    yes(&format!("{TWO} ; {b} ; {{Bool}} (B)"));
    no("H=(⦃0,((1)/(2)),1⦄, min , max ,x↦1-x,0,1) ; {Bool} (K):⇔@forall(x∈K) x∨_(K)¬_(K)x=1_(K) ; {Bool} (H)", "x = 1/2");
    let d12 = "D=(⦃1,2,3,4,6,12⦄) ; K=(D, gcd , lcm ,x↦((12)/(x)),1,12)";
    yes(&format!("{d12} ; @forall(a∈K) @forall(b∈K) @forall(c∈K) a∧_(K)(b∨_(K)c)=(a∧_(K)b)∨_(K)(a∧_(K)c)"));
    no(&format!("{d12} ; @forall(a∈K) @exists(b∈K) (a∧_(K)b=1∧a∨_(K)b=12)"), "a = 2");
    let (c, row) = rows(&format!("{d12} ; ⦃x∣(x∈K)∧(x<=_(K)6)⦄"), true);
    c.half(10.0).same(&row, "⦃x∣x∈⦃1,2,3,6⦄⦄");
    // ほかの文とつなぐ・否定する
    yes(&format!("{THREE} ; K⊭x∨¬x"));
    no(&format!("{TWO} ; B⊭x∨¬x"), "");
    // 関数の定義の中・数列・スライダー
    value(&format!("{D30} ; f(x)=x∧_(K)10 ; f(6)"), 2.0);
    value(&format!("{FUZZY} ; T(f,x)=f(f(x)) ; g(x)=x∧_(L)0.4 ; T(g,0.7)"), 0.4);
    // 使った行の名前（代数・台の行を直したら計算し直す）
    let (c, row) = rows(&format!("{D30} ; 6∧_(K)10"), true);
    let used = c.used(&row).unwrap();
    assert!(used.contains(&"K".to_string()) && used.contains(&"D".to_string()), "{used:?}");
}

/// 演算 1 つの構造（文書 31 の LF6 と共有する読み手）
#[test]
fn structures_with_one_operation() {
    assert!(kind("G=(⦃0,1,2,3,4,5⦄,(a,b)↦ mod (a+b,6))").starts_with("可換群 G（元 6 個"));
    // 閉じていない組の行は、誤りでなく、表の図でその組を見せる（文書 31 の LF6）。使う行は誤りのまま
    let s = scene("G=(⦃0,1,2,3,4,5⦄,+)");
    assert!(s.kind.starts_with("構造 G") && s.notes.iter().any(|n| n.starts_with("× 閉じている（反例 1 + 5 = 6 が台に入りません")), "{:?}", s.notes);
    error("G=(⦃0,1,2,3,4,5⦄,+) ; @forall(a∈G) a⋆_(G)0=a", "1 + 5 = 6 が、G の台に入りません");
    assert!(kind("G=(⦃1,-1⦄,*)").starts_with("可換群 G（元 2 個"));
    let s = scene("G=(⦃0,1,2,3⦄,(a,b)↦ mod (ab,4))");
    assert!(s.kind.starts_with("構造 G") && s.notes.iter().any(|n| n.starts_with("× 逆元（反例 a = 0")), "{:?}", s.notes);
    let s = scene("G=(⦃0,1,2⦄,(a,b)↦ mod (a-b,3))");
    assert!(s.notes.iter().any(|n| n.starts_with("× 結合")) && s.notes.iter().any(|n| n.starts_with("× 交換")), "{:?}", s.notes);
}

/// 絵: 開いてすぐ、見出しつきの色の表
#[test]
fn tables_are_drawn() {
    let s = scene(TAGS);
    let c = s.cells.as_ref().expect("表の絵");
    assert_eq!((c.raster.w, c.raster.h), (3, 3));
    // 下の行 1∧0, 1∧u, 1∧1 から
    assert_eq!(c.texts[..3], ["0", "u", "1"].map(String::from));
    assert_eq!(c.texts[6..], ["0", "0", "0"].map(String::from));
    assert_eq!(s.labels.len(), 7);
    // 左上の角が原点
    assert_eq!(c.raster.rect, [0.0, 3.0, -3.0, 0.0]);
    let (c, row) = rows(TAGS, true);
    let Ok(Plot::Scene(s)) = c.set("draw=not").plot(&row) else { panic!("絵が無い") };
    let c = s.cells.as_ref().expect("¬ の表");
    assert_eq!((c.raster.w, c.raster.h, c.texts.join("")), (3, 1, "1u0".to_string()));
}

/// 同じ名前の代数の行が 2 つあれば、使うのは上の行。下の行は、自分の行の中身を答える
#[test]
fn the_first_row_of_a_name_is_used() {
    let two = format!("{D30} ; K=(⦃0,1,2⦄, min , max ,x↦2-x,0,2)");
    assert!(kind(&two).starts_with("代数 K（元 3 個"), "{}", kind(&two));
    value(&format!("{two} ; 6∧_(K)10"), 2.0);
    error(&format!("{D30} ; K=(⦃1,2,3,4⦄, gcd , lcm ,1,4)"), "2 ∨ 3 = 6 が、K の台");
}

/// 今までの読みを変えない
#[test]
fn other_rows_are_untouched() {
    assert_eq!(kind("P=(1,2)"), "P の定義（ベクトル）");
    value("A=(⦃1,2⦄) ; {count}(A)", 2.0);
    no("@forall(x∈⦃0,1,2⦄) x*x=x", "x = 2");
    // 集合の集合の個数（前は止まった）
    value("{count} (⦃X∣(X∈{cal_P} (⦃1,2,3⦄))∧(abs(X)=2)⦄)", 3.0);
    value("n=3 ; 1+{count} (⦃X∣(X∈{cal_P} (⦃1,2,3⦄))∧(abs(X)=2)⦄)", 4.0);
    value("{count} (⦃X∣(X∈{cal_P} (⦃1,2,3⦄))∧(abs(X)=5)⦄)", 0.0);
}

/// ⚙「読む代数」: 式は変えずに、添字の無い ∧・∨・¬ を代数の演算で読む
#[test]
fn rows_read_in_a_chosen_algebra() {
    let (c, row) = rows(&format!("{FUZZY} ; z=x∧¬y"), true);
    let before = c.clone().solid().shape(&row);
    assert!(before.marks.len() + before.holes.len() == 4 && before.triangles == 0, "0・1 の点のまま: {before:?}");
    c.clone().solid().set("algebra=L").same(&row, "z= min (x,1-y)");
    let (c, row) = rows(&format!("{FUZZY} ; 0.3∨0.8"), true);
    assert!((c.set("algebra=L").mesh(&row).values()[5] - 0.8).abs() < 1e-9);
    let feature = |c: &Sets, row: &str| if let Ok(Plot::Scene(s)) = c.plot(row) { s.feature } else { "なし" };
    assert_eq!(feature(&rows(&format!("{FUZZY} ; z=x∧¬y"), true).0, "z=x∧¬y"), "algebra");
    assert_eq!(feature(&rows("z=x∧¬y", true).0, "z=x∧¬y"), "");
    // 代数の行が無ければ、何も足さない
    let (c, row) = rows("z=x∧¬y", true);
    assert_eq!(c.clone().solid().shape(&row).kind, before.kind);
    let (c, row) = rows(&format!("{TAGS} ; z=x∧y"), true);
    assert!(c.set("algebra=M").error(&row).contains("添字を付けて"));
}

/// 演算表・台の行に書いたスライダーも、使ったスライダーに数える
#[test]
fn sliders_inside_tables() {
    let t = |k: f64| format!("k={k} ; T= @optable(0,1,2;0,0,0,0;1,0,k,1;2,0,1,2) ; K=(⦃0,1,2⦄,T, max ,x↦2-x,0,2)");
    assert!(laws(&t(1.0)).0.contains("べき等"));
    assert!(laws(&t(0.0)).1.iter().any(|n| n.starts_with("べき等（反例 x = 1")));
    let used = |text: &str| {
        let (_, row) = rows(text, true);
        let params: graph_core::eval::Params = [("k".to_string(), num_complex::Complex64::new(1.0, 0.0)), ("n".to_string(), num_complex::Complex64::new(12.0, 0.0))].into();
        let defs = text.split(" ; ").filter(|p| !p.starts_with("k=") && !p.starts_with("n=")).collect::<Vec<_>>().join("\n");
        let mut rows = [row];
        let _d = graph_core::generic::install(&defs, &mut rows, &params).unwrap();
        graph_core::views::look(&rows[0], &params, &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "line=true").unwrap().used_params
    };
    assert_eq!(used(&t(1.0)), ["k"]);
    assert_eq!(used(&format!("{} ; 1∧_(K)2", t(1.0))), ["k"]);
    let n = "n=12 ; D=⦃d∣(d∈ℕ)∧(d∣n)⦄ ; K=(D, gcd , lcm ,x↦((n)/(x)),1,n)";
    assert_eq!(used(n), ["n"]);
    assert_eq!(used(&format!("{n} ; K⊨x∨¬x=1")), ["n"]);
}

/// スライダーを動かしても、曲面の計算の形は変わらない
#[test]
fn sliders_do_not_change_the_program() {
    let kind_at = |v: f64| {
        let (c, row) = rows(&format!("a={v} ; {FUZZY} ; z=a∧_(L)(x∨_(L)y)"), true);
        let used = c.used(&row).unwrap();
        (c.read(&row).unwrap(), used)
    };
    assert_eq!(kind_at(0.2), kind_at(0.7));
}
