//! 多値・t ノルム・含意・双対・α 切断・関係の合成・確率の区間（文書 32 の BA7）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー、`!tnorm=true` は ⚙ の値。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        if let Some(s) = p.strip_prefix('!') {
            c = c.set(s);
            continue;
        }
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

/// 新しい行・保存した行のどちらでも、この値（NaN は値なし）。最大・最小だけの行は、数直線の点で答える
#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let kind = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        let got = match c.mesh(&row).values().get(5) {
            Some(v) => *v,
            None => c.shape(&row).points.first().unwrap_or_else(|| panic!("{text}: 値が無い（{kind}）"))[0],
        };
        assert!((got - want).abs() < 1e-7 || got.is_nan() && want.is_nan(), "{text} = {got}（答え {want}）");
    }
}

/// 行列 `name` の成分（`cols` 列。行の順）
#[track_caller]
fn entries(text: &str, name: &str, cols: usize, want: &[f64]) {
    for (k, w) in want.iter().enumerate() {
        value(&format!("{text} ; {name}_({},{})", k / cols + 1, k % cols + 1), *w);
    }
}

#[track_caller]
fn truth(text: &str, want: bool) -> String {
    let (c, row) = rows(text, true);
    let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{text}: {k}");
    k
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

#[track_caller]
fn scene(text: &str) -> Scene {
    let (c, row) = rows(text, true);
    match c.plot(&row).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Plot::Scene(s) => *s,
        p => panic!("{text}: 機能の絵でない（{}）", p.kind_label()),
    }
}

/// ⚙「[0, 1] の演算として見る」で足した注
#[track_caller]
fn notes(text: &str) -> String {
    let (c, row) = rows(text, true);
    let c = c.set("tnorm=true");
    c.over(&row).unwrap_or_else(|| panic!("{text}: 重ねた絵が無い")).notes.join("\n")
}

/// `z = …` の行の、点 (x, y) での値
#[track_caller]
fn surface(text: &str, at: &[(f64, f64, f64)]) {
    let (c, row) = rows(text, true);
    let c = c.solid();
    let Plot::Explicit { axis: 2, prog, .. } = c.plot(&row).unwrap_or_else(|e| panic!("{text}: {e}")) else { panic!("{text}: z = f(x, y) でない") };
    for (x, y, want) in at {
        let mut out = [0.0];
        prog.eval_batch_real(&[&[*x], &[*y]], &mut out);
        assert!((out[0] - want).abs() < 1e-7 || out[0].is_nan() && want.is_nan(), "{text}: ({x}, {y}) で {}（答え {want}）", out[0]);
    }
}

/// 2 つの行が、同じ絵
#[track_caller]
fn same(a: &str, b: &str) {
    let shape = |t: &str| {
        let (c, row) = rows(t, true);
        c.shape(&row)
    };
    let (p, q) = (shape(a), shape(b));
    assert!(!p.is_empty(), "{a}: 空の絵");
    assert!(p.differs(&q).is_none(), "{a} と {b}: {:?} が違う", p.differs(&q));
}

const LUK: &str = "T(x,y)=max(0,x+y-1)";
const MIN: &str = "T(x,y)=min(x,y)";
const PRODUCT: &str = "T(x,y)=x*y";
/// 境目で跳ぶ「かつ」。左から連続なので、最大の元がある
const NILPOTENT: &str = "T(x,y)= @cases(min (x,y), x+y>1; 0, x+y<=1)";
/// ≥ に替えると、最大の元の無い所ができる
const OPEN: &str = "T(x,y)= @cases(min (x,y), x+y>=1; 0, x+y<1)";
const FIVE: &str = "C=⦃0,1/4,1/2,3/4,1⦄";

// ---------------------------------------------------------------------------
// luk と双対
// ---------------------------------------------------------------------------

#[test]
fn luk_is_its_definition() {
    value("{luk}(0.6,0.6)", 0.2);
    value("{luk}(0.5,0.5)", 0.0);
    value("{luk}(0.3,0.4)", 0.0);
    value("a=0.9 ; {luk}(a,0.75)", 0.65);
    value("1-{luk}({luk}(0.9,0.8),0.6)", 0.7);
    truth("{luk}(0.6,0.6)=0.2", true);
    truth("{luk}(0.6,0.6)=0.36", false);
    truth("@forall(x,0,1) {luk}(x,1)=x", true);
    truth("@forall(x,0,1) {luk}(x,x)=x", false);
    surface("z={luk}(x,y)", &[(0.6, 0.6, 0.2), (1.0, 1.0, 1.0), (0.2, 0.3, 0.0)]);
    error("{luk}(0.3)", "2 つ");
    // 同じ名前の関数の行があれば、そちら
    value("{luk}(x,y)=x+y ; {luk}(0.6,0.6)", 1.2);
}

#[test]
fn duals() {
    value(&format!("{LUK} ; S=T^(∗) ; S(0.3,0.4)"), 0.7);
    value(&format!("{LUK} ; S=T^(∗) ; S(0.7,0.4)"), 1.0);
    value(&format!("{PRODUCT} ; T^(∗)(0.5,0.5)"), 0.75);
    value(&format!("{MIN} ; S(a,b)=T^(∗)(a,b) ; S(0.3,0.8)"), 0.8);
    value("{luk} ^(∗)(0.3,0.4)", 0.7);
    // 名前・式が違っても同じ。双対の双対は元に戻る
    value("H(p,q)=p*q^2 ; H^(∗)(0.5,0.25)", 1.0 - 0.5 * 0.5625);
    value(&format!("{LUK} ; S=T^(∗) ; S^(∗)(0.6,0.6)"), 0.2);
    truth(&format!("{LUK} ; S=T^(∗) ; @forall(x,0,1) @forall(y,0,1) S(x,y)=min(1,x+y)"), true);
    truth(&format!("{LUK} ; S=T^(∗) ; @forall(x,0,1) @forall(y,0,1) S(x,y)=x+y-x*y"), false);
    truth(&format!("{PRODUCT} ; @forall(x,0,1) @forall(y,0,1) T^(∗)(x,y)=x+y-x*y"), true);
    same(&format!("{LUK} ; S=T^(∗)"), &format!("{LUK} ; S(x,y)=1-T(1-x,1-y)"));
    same(&format!("{LUK} ; z=T^(∗)(x,y)"), &format!("{LUK} ; z=1-T(1-x,1-y)"));
}

/// 2 変数の関数でないものの * は、双対に読まない
#[test]
fn stars_of_other_things_are_unchanged() {
    // 行列の A* は随伴（共役転置。文書 37 の LN0）
    entries("A=⟦1,2;3,4⟧ ; B=A^(∗)", "B", 2, &[1.0, 3.0, 2.0, 4.0]);
    entries("T=⟦1,2;3,4⟧ ; B=T^(∗)", "B", 2, &[1.0, 3.0, 2.0, 4.0]);
    // 複素の成分は共役も取る: A = (1+i, 2; 3i, 4) の A* は (1−i, −3i; 2, 4)。A* − 手で書いた行列は 0
    entries("A=⟦1+i,2;3i,4⟧ ; B=A^(∗)-⟦1-i,-3i;2,4⟧", "B", 2, &[0.0; 4]);
    // 引数 2 つの関数の共役 ψ*(x, t)。|ψ|² は 1、実数の ψ なら ψ*ψ = ψ²
    value("psi(x,t)=e^(i*(x-t)) ; psi^(∗)(1,0.5)*psi(1,0.5)", 1.0);
    value("psi(x,t)=x+t ; psi^(∗)(1,0.5)*psi(1,0.5)", 2.25);
    value("F(x,y)=x+i*y ; F^(∗)(1,2)*F(1,2)", 5.0);
    // 双対と読んだ行は、そう書く
    let (c, row) = rows(&format!("{LUK} ; T^(∗)(0.3,0.4)"), true);
    assert!(c.read(&row).unwrap().contains("T* は、双対"));
    let (c, row) = rows("psi(x,t)=x+t ; psi^(∗)(1,0.5)", true);
    assert!(!c.read(&row).unwrap().contains("双対"));
}

/// 代数の行の ∨ に、双対をそのまま書ける。luk と双対は補元だけ、積と双対はどれも成り立たない
#[test]
fn algebras_with_t_norms() {
    let luk = scene(&format!("{LUK} ; S=T^(∗) ; L=([0,1],T,S,x↦1-x,0,1)")).notes.join("\n");
    let line = |all: &str, name: &str| all.lines().find(|l| l.contains(name)).unwrap_or_else(|| panic!("{name} が無い: {all}")).to_string();
    assert!(line(&luk, "補元").starts_with('○'), "{luk}");
    for law in ["べき等", "吸収", "分配"] {
        assert!(line(&luk, law).starts_with('×'), "{law}: {luk}");
    }
    let product = scene(&format!("{PRODUCT} ; L=([0,1],T,T^(∗),x↦1-x,0,1)")).notes.join("\n");
    for law in ["べき等", "吸収", "分配", "補元"] {
        assert!(line(&product, law).starts_with('×'), "{law}: {product}");
    }
    let same = scene("L=([0,1],{luk},{luk} ^(∗),x↦1-x,0,1)").notes.join("\n");
    assert!(line(&same, "補元").starts_with('○'), "{same}");
}

// ---------------------------------------------------------------------------
// 含意
// ---------------------------------------------------------------------------

#[test]
fn implications_are_the_largest_element() {
    for (t, want) in [(LUK, 0.5), (MIN, 0.3), (PRODUCT, 0.375), (NILPOTENT, 0.3)] {
        value(&format!("{t} ; 0.8⇒_(T)0.3"), want);
        value(&format!("{t} ;  max ⦃z∣(z∈[0,1])∧(T(0.8,z)<=0.3)⦄"), want);
        // 前提が結論以下なら 1
        value(&format!("{t} ; 0.3⇒_(T)0.8"), 1.0);
        value(&format!("{t} ; 0⇒_(T)0"), 1.0);
        value(&format!("{t} ; 1⇒_(T)0.4"), 0.4);
    }
    value(&format!("{LUK} ; a=0.9 ; (a⇒_(T)0.4)+1"), 1.5);
    value("0.8⇒_(min)0.3", 0.3);
    value("0.8⇒_({luk})0.3", 0.5);
    // 自分で決めた名前と式
    value("H(p,q)=p*q/(2-p-q+p*q) ; 0.8⇒_(H)0.3", 18.0 / 43.0);
    value("T_1(x,y)=x*y ; 0.8⇒_(T_1)0.3", 0.375);
    value(&format!("{LUK} ; I(a,b)=a⇒_(T)b ; I(0.8,0.3)"), 0.5);
}

/// 含意の行を自分で書けば、その式
#[test]
fn written_implications_win() {
    value(&format!("{LUK} ; a⇒_(T)b=min(1,1-a+b) ; 0.8⇒_(T)0.3"), 0.5);
    value(&format!("{LUK} ; a⇒_(T)b= max ⦃z∣(z∈[0,1])∧(T(a,z)<=b)⦄ ; 0.8⇒_(T)0.3"), 0.5);
    value(&format!("{LUK} ; a⇒_(T)b=max(1-a,b) ; 0.8⇒_(T)0.3"), 0.3);
}

#[test]
fn implications_as_surfaces() {
    let at = |f: fn(f64, f64) -> f64| [(0.8, 0.3), (0.5, 0.5), (0.25, 0.75), (0.9, 0.1)].map(|(x, y)| (x, y, f(x, y)));
    surface(&format!("{LUK} ; z=x⇒_(T)y"), &at(|a, c| (1.0 - a + c).min(1.0)));
    surface(&format!("{MIN} ; z=x⇒_(T)y"), &at(|a, c| if a <= c { 1.0 } else { c }));
    surface(&format!("{PRODUCT} ; z=x⇒_(T)y"), &at(|a, c| if a <= c { 1.0 } else { c / a }));
    for t in [LUK, MIN, PRODUCT, NILPOTENT] {
        same(&format!("{t} ; z=x⇒_(T)y"), &format!("{t} ; z= max ⦃t∣(t∈[0,1])∧(T(x,t)<=y)⦄"));
        same(&format!("{t} ; x⇒_(T)y"), &format!("{t} ; z=x⇒_(T)y"));
    }
}

/// ほかの式・集合・曲線・文の中の含意
#[test]
fn implications_inside_other_rows() {
    // 1 − x + y = 1/2 の直線（x − y = 1/2。定義の行と読まない）
    for row in ["(x⇒_(T)y)=0.5", "0.5=x⇒_(T)y"] {
        let (c, row) = rows(&format!("{LUK} ; {row}"), true);
        assert!(!c.read(&row).unwrap().contains("定義"), "{row}");
    }
    same(&format!("{LUK} ; ⦃(x,y)∣(x⇒_(T)y)>=0.5⦄"), &format!("{LUK} ; I(p,q)=p⇒_(T)q ; ⦃(x,y)∣I(x,y)>=0.5⦄"));
    // 0.8 ⇒ x = min(1, 0.2 + x)。0 ≤ x ≤ 0.8 で
    same(&format!("{LUK} ; y=0.8⇒_(T)x,0<=x<=0.7"), "y=0.2+x,0<=x<=0.7");
    // ⇒ は右から: 0.8 ⇒ (0.3 ⇒ 0.1) = 0.8 ⇒ 0.8 = 1、(0.8 ⇒ 0.3) ⇒ 0.1 = 0.5 ⇒ 0.1 = 0.6
    value(&format!("{LUK} ; 0.8⇒_(T)0.3⇒_(T)0.1"), 1.0);
    value(&format!("{LUK} ; (0.8⇒_(T)0.3)⇒_(T)0.1"), 0.6);
    truth(&format!("{LUK} ; 0.8⇒_(T)0.3=0.5"), true);
    truth(&format!("{LUK} ; 0.8⇒_(T)0.3=0.4"), false);
    truth(&format!("{LUK} ; @forall(a,0,1) @forall(c,0,1) (a⇒_(T)c)=min(1,1-a+c)"), true);
    truth(&format!("{MIN} ; @forall(a,0,1) @forall(c,0,1) (a⇒_(T)c)=min(1,1-a+c)"), false);
}

/// 最大の元が無い T: 上限はあるが、最大と言わない
#[test]
fn the_largest_element_may_be_missing() {
    // T(0.7, z) ≤ 0.2 は z < 0.3
    for row in ["0.7⇒_(T)0.2", " max ⦃z∣(z∈[0,1])∧(T(0.7,z)<=0.2)⦄"] {
        let (c, row) = rows(&format!("{OPEN} ; {row}"), true);
        let k = c.read(&row).unwrap();
        assert!(k.contains("sup S = 0.3") && k.contains("max S は無い"), "{k}");
    }
    // 曲面でも、描かない所を言う
    let (c, row) = rows(&format!("{OPEN} ; z=x⇒_(T)y"), true);
    assert!(c.read(&row).unwrap().contains("最大の元が無い"));
    surface(&format!("{OPEN} ; z=x⇒_(T)y"), &[(0.7, 0.2, f64::NAN), (0.7, 0.8, 1.0)]);
    // ほかの式の中では値なし
    value(&format!("{OPEN} ; 1+(0.7⇒_(T)0.2)"), f64::NAN);
    value(&format!("{OPEN} ;  @supof(⦃z∣(z∈[0,1])∧(T(0.7,z)<=0.2)⦄)"), 0.3);
    // > なら z = 0.3 が入る
    value(&format!("{NILPOTENT} ; 0.7⇒_(T)0.2"), 0.3);
    // 結論が大きければ、OPEN でも最大がある
    value(&format!("{OPEN} ; 0.7⇒_(T)0.8"), 1.0);
}

/// 随伴 T(a,b) ≤ c ⟺ b ≤ (a ⇒ c)
#[test]
fn adjoint_pairs() {
    let all = |t: &str, right: &str| format!("{t} ; {FIVE} ; {right}@forall(a∈C) @forall(b∈C) @forall(c∈C) T(a,b)<=c⇔b<=");
    for (t, imp) in [(LUK, "min(1,1-a+c)"), (LUK, "(a⇒_(T)c)"), (MIN, "(a⇒_(T)c)"), (PRODUCT, "(a⇒_(T)c)")] {
        let k = truth(&format!("{}{imp}", all(t, "")), true);
        // 含意の記号を使えば、全部の組で確かめたと言う（式だけの文は、文書 31 の判定が先に答える。積の含意 c/a は a = 0 で割るので、それも判定が答える）
        assert!(k.contains("125 組の全部") || !imp.contains('⇒') || t == PRODUCT, "{k}");
    }
    // min の含意を混ぜると、最初の反例は a = b = 1/4, c = 0
    let godel = "J(x,y)= @cases(1, x<=y; y, x>y) ; ";
    let k = truth(&format!("{}J(a,c)", all(LUK, godel)), false);
    assert!(k.contains("a = 1/4") && k.contains("b = 1/4") && k.contains("c = 0"), "{k}");
    truth(&format!("{}min(1,1-a+c)", all(MIN, "")), false);
}

// ---------------------------------------------------------------------------
// t ノルムの条件（⚙）
// ---------------------------------------------------------------------------

#[test]
fn conditions_of_t_norms() {
    for t in [LUK, MIN, PRODUCT] {
        let n = notes(t);
        assert!(n.contains("○ 交換・結合・単調・単位元 1"), "{t}: {n}");
        assert!(n.contains("「かつ」の真理値表と同じ") && n.contains("t ノルム（"), "{t}: {n}");
    }
    // 平均: 結合しない・1 が単位元でない。交換と単調は成り立つ
    let n = notes("A(x,y)=(x+y)/2");
    assert!(n.contains("× 結合: A(A(") && n.contains("× 単位元 1") && n.contains("○ 交換・単調"), "{n}");
    // x y²: 交換しない。反例はちょうどの数で
    let n = notes("z=x*y^2");
    assert!(n.contains("× 交換: T(1/2, 1) = 1/2、T(1, 1/2) = 1/4"), "{n}");
    // |x − y| は単調でない
    assert!(notes("z=abs(x-y)").contains("× 単調"), "{}", notes("z=abs(x-y)"));
    // 双対は「または」
    let n = notes(&format!("{LUK} ; S=T^(∗)"));
    assert!(n.contains("「または」の真理値表と同じ") && n.contains("× 単位元 1") && n.contains("t コノルム（") && !n.contains("t ノルム（"), "{n}");
    assert!(!notes("z=abs(x-y)").contains("t コノルム"));
}

/// 調べただけのものを「成り立つ」と言わない
#[test]
fn tried_is_not_proved() {
    // sin(πxy/2) は交換だけが式から分かる。どの条件も、○ か × か「調べた n 組では」のどれか
    let n = notes("z=sin(pi*x*y/2)");
    for word in ["交換", "結合", "単調", "単位元 1"] {
        let l = n.lines().find(|l| l.starts_with(['○', '×', '？']) && l.contains(word)).unwrap_or_else(|| panic!("{word} の答えが無い: {n}"));
        assert!(!l.starts_with('？') || l.contains("組では成り立つ（全部ではない）") || l.contains("調べられません"), "{l}");
    }
    // 根号: 分数で計算できない組も、丸めのある計算で反例を見つける
    let n = notes("z=(x*y)^(1/2)");
    assert!(n.contains("× 結合"), "{n}");
}

/// ⚙ を入れても、角のほかは今までの絵。2 変数の関数でない行には何もしない
#[test]
fn the_setting_only_adds() {
    let (c, row) = rows(LUK, true);
    let on = c.clone().set("tnorm=true");
    let over = on.over(&row).unwrap();
    assert_eq!(over.points.iter().map(|l| l.len()).sum::<usize>(), 4);
    assert!(over.points.iter().flat_map(|l| &l.tags).any(|t| t == "(1, 1): 1"));
    assert_eq!(over.actions.iter().filter(|a| a.label.contains("行を足す")).count(), 2);
    for other in ["y=x^2", "x^2+y^2=1", "z=x*y*q ; q", "3"] {
        let (c, row) = rows(other, true);
        assert!(c.set("tnorm=true").over(&row).is_none(), "{other}");
    }
}

// ---------------------------------------------------------------------------
// 関係の合成
// ---------------------------------------------------------------------------

const R: &str = "R= ⟦0.4,0.9;0.7,0.2⟧";
const S: &str = "S= ⟦0.6,0.3;0.5,0.8⟧";

#[test]
fn compositions() {
    let q = |row: &str| format!("{R} ; {S} ; {row}");
    // (max, min): 0.5 0.8 / 0.6 0.3
    for def in ["Q=R∘_(max , min)S", "Q_(ij)= @choicemax(k) min (R_(ik),S_(kj))", "Q_(i,j)= @max(k∈ℤ∩[1,2]) min (R_(i,k),S_(k,j))", "Q_(mn)= @choicemax(p) min (S_(pn),R_(mp))"] {
        entries(&q(def), "Q", 2, &[0.5, 0.8, 0.6, 0.3]);
        same(&q("R∘_(max , min)S"), &q(def));
    }
    // (max, ·): 0.45 0.72 / 0.42 0.21
    entries(&q("Q=R∘_(max ,*)S"), "Q", 2, &[0.45, 0.72, 0.42, 0.21]);
    entries(&q("Q_(ij)= @choicemax(k) R_(ik)S_(kj)"), "Q", 2, &[0.45, 0.72, 0.42, 0.21]);
    // (max, max(0, x+y−1)): 0.9+0.5−1 = 0.4・0.9+0.8−1 = 0.7・0.7+0.6−1 = 0.3・0
    entries(&q(&format!("{LUK} ; Q=R∘_(max ,T)S")), "Q", 2, &[0.4, 0.7, 0.3, 0.0]);
    // (min, max): 0.6 0.4 / 0.5 0.7
    entries(&q("Q=R∘_(min , max)S"), "Q", 2, &[0.6, 0.4, 0.5, 0.7]);
    // 順を入れ替えた (max, min): 0.4 0.6 / 0.7 0.5
    entries(&q("Q=S∘_(max , min)R"), "Q", 2, &[0.4, 0.6, 0.7, 0.5]);
    // 3 つ続けた合成は、括弧の付け方によらない: 0.7 0.5 / 0.4 0.6
    entries(&q("Q=R∘_(max , min)S∘_(max , min)R"), "Q", 2, &[0.7, 0.5, 0.4, 0.6]);
    entries(&q("Q=R∘_(max , min)(S∘_(max , min)R)"), "Q", 2, &[0.7, 0.5, 0.4, 0.6]);
    // 正方でない表・組・スライダー: max(0.2, 0.4, 0.3)・max(0, 0.5, 0.6)
    entries("a=0.5 ; Q= ⟦0.2,a,1⟧∘_(max , min)⟦1,0;0.4,1;0.3,0.6⟧", "Q", 2, &[0.4, 0.6]);
    entries(&q("Q=(0.3,0.8)∘_(max , min)S"), "Q", 2, &[0.5, 0.8]);
}

#[test]
fn compositions_say_what_is_wrong() {
    error(&format!("{R} ; R∘_(max , min) ⟦1,0,0;0,1,0;0,0,1⟧"), "そろえてください");
    error(&format!("{R} ; {S} ; Q_(i,j)= @max(k∈ℤ∩[1,3]) min (R_(i,k),S_(k,j))"), "範囲");
    error("b=2 ; b∘_(max , min) ⟦1,0;0,1⟧", "行列");
    error("0.8⇒_(K)0.3", "K(x, y) = …");
}

/// 通る道
#[test]
fn paths_of_a_composition() {
    let s = scene(&format!("{R} ; {S} ; Q=R∘_(max , min)S"));
    assert!(s.kind.contains("関係の合成 R ∘ S（2 行 2 列、真ん中 2 個）"), "{}", s.kind);
    let f = s.frames.as_ref().expect("コマが無い");
    assert_eq!((f.times.len(), f.at), (4, 0));
    assert!(f.texts[0].contains("k = 1 は 0.4 と 0.6 で 0.4") && f.texts[0].contains("いちばん大きいのは 0.5（k = 2）"), "{}", f.texts[0]);
    assert!(f.texts[2].contains("いちばん大きいのは 0.6（k = 1）"), "{}", f.texts[2]);
    // 右下のマスをたたく（表の左上は (3, −3)）
    let s = scene(&format!("{R} ; {S} ; !rcX=4.5 ; !rcY=-4.5 ; Q=R∘_(max , min)S"));
    assert_eq!(s.frames.unwrap().at, 3);
    // 同じ値の道は全部
    let s = scene(" ⟦0.5,0.5⟧∘_(max , min) ⟦0.9;0.7⟧");
    assert!(s.notes.iter().any(|n| n.contains("いちばん大きいのは 0.5（k = 1, 2）")), "{:?}", s.notes);
}

// ---------------------------------------------------------------------------
// α 切断・確率の区間
// ---------------------------------------------------------------------------

#[test]
fn cuts_of_a_membership_function() {
    let hill = "mu(x)=max(0,1-abs(x))";
    let cut = |a: &str| format!("{hill} ; ⦃x∣mu(x)>={a}⦄");
    same(&cut("0.5"), "⦃x∣-0.5<=x<=0.5⦄");
    same(&cut("0.25"), "⦃x∣-0.75<=x<=0.75⦄");
    same(&cut("1"), "⦃0⦄");
    same(&format!("{hill} ; ⦃x∣mu(x)>0.5⦄"), "⦃x∣-0.5<x<0.5⦄");
    same(&format!("{hill} ; a=0.5 ; ⦃x∣mu(x)>=a⦄"), "⦃x∣-0.5<=x<=0.5⦄");
    let (c, row) = rows(&cut("1.5"), true);
    assert!(c.shape(&row).is_empty());
    // 高く切るほど小さい
    truth(&format!("{hill} ; A=⦃x∣mu(x)>=0.5⦄ ; B=⦃x∣mu(x)>=0.25⦄ ; A⊆B"), true);
    truth(&format!("{hill} ; A=⦃x∣mu(x)>=0.5⦄ ; B=⦃x∣mu(x)>=0.25⦄ ; B⊆A"), false);
}

/// 2 つの事象の交の確率の下と上は、4 つの部分（t・p−t・q−t・1−p−q+t）がどれも 0 以上になる t の範囲
#[test]
fn bounds_of_an_intersection() {
    let range = "(t∈[0,1])∧(t<=0.8)∧(t<=0.5)∧(0.8+0.5-t<=1)";
    value(&format!(" max ⦃t∣{range}⦄"), 0.5);
    value(&format!(" min ⦃t∣{range}⦄"), 0.3);
    same(&format!("⦃t∣{range}⦄"), "⦃t∣0.3<=t<=0.5⦄");
    let any = "(t∈[0,1])∧(t<=x)∧(t<=y)∧(x+y-t<=1)";
    let at = [(0.8, 0.5), (0.3, 0.4), (0.9, 0.9), (0.5, 0.5)];
    surface(&format!("z= max ⦃t∣{any}⦄"), &at.map(|(p, q)| (p, q, f64::min(p, q))));
    surface(&format!("z= min ⦃t∣{any}⦄"), &at.map(|(p, q)| (p, q, f64::max(0.0, p + q - 1.0))));
    // 和は 1 − 下と上の双対: [0.8, 1]
    value(&format!("{MIN} ; T^(∗)(0.8,0.5)"), 0.8);
    value(&format!("{LUK} ; T^(∗)(0.8,0.5)"), 1.0);
    truth("@forall(p,0,1) @forall(q,0,1) (max(0,p+q-1)<=p*q∧p*q<=min(p,q))", true);
    truth("@forall(p,0,1) @forall(q,0,1) max(0,p+q-1)=p*q", false);
}

// ---------------------------------------------------------------------------
// スライダー
// ---------------------------------------------------------------------------

/// 2 つの「かつ」の間の族: a = 0 で max(0, x+y−1)、a = 1 で積。動かしても GLSL は 1 通り
#[test]
fn a_family_between_two_operations() {
    let family = "T(x,y)=max(0,(1-a)*(x+y-1)+a*x*y)";
    let at = |a: f64, row: &str| format!("a={a} ; {family} ; {row}");
    value(&at(0.0, "T(0.6,0.6)"), 0.2);
    value(&at(1.0, "T(0.6,0.6)"), 0.36);
    value(&at(0.5, "T(0.6,0.6)"), 0.28);
    value(&at(0.0, "0.8⇒_(T)0.3"), 0.5);
    value(&at(1.0, "0.8⇒_(T)0.3"), 0.375);
    for row in ["z=T(x,y)", "z=x⇒_(T)y", "z=T^(∗)(x,y)"] {
        let shaders: std::collections::BTreeSet<String> = [0.0, 0.25, 0.5, 1.0].iter().map(|a| {
            let (c, row) = rows(&at(*a, row), true);
            c.mesh(&row).gpu2d_glsl()
        }).collect();
        assert_eq!(shaders.len(), 1, "{row} の GLSL がスライダーで変わる");
    }
}

/// 使った行を数える（T を直したら、含意も双対も計算し直す）
#[test]
fn used_rows_are_noted() {
    for (text, want) in [
        (format!("{LUK} ; 0.8⇒_(T)0.3"), "T"),
        (format!("{LUK} ; T^(∗)(0.8,0.3)"), "T"),
        (format!("{R} ; {S} ; Q=R∘_(max , min)S"), "S"),
        (format!("{R} ; {S} ; {LUK} ; R∘_(max ,T)S"), "T"),
    ] {
        let (c, row) = rows(&text, true);
        let used = c.used(&row).unwrap();
        assert!(used.iter().any(|n| n == want), "{text}: {used:?}");
    }
}
