//! 値の決まる写像を条件で定義する行（文書 36 の RG5。`core/src/implicit_maps.rs`）。答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(condition_maps)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Act, Scene};
use graph_core::views::{look, Look};
use num_complex::Complex64;

/// 行の集まり（` ; ` 区切り）と、スライダー
struct Page {
    rows: Vec<String>,
    params: Params,
}

fn page(rows: &str) -> Page {
    Page { rows: rows.split(" ; ").map(|r| r.trim().to_string()).collect(), params: Params::new() }
}

impl Page {
    fn with(mut self, name: &str, v: f64) -> Page {
        self.params.insert(name.into(), Complex64::new(v, 0.0));
        self
    }

    /// 画面と同じ入口で読む
    fn try_look(&self, row: &str) -> Result<Look, String> {
        let mut r = [row.to_string()];
        let _d = graph_core::generic::install(&self.rows.join("\n"), &mut r, &self.params)?;
        look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")
    }

    #[track_caller]
    fn look(&self, row: &str) -> Look {
        self.try_look(row).unwrap_or_else(|e| panic!("{row}: {e}"))
    }

    /// 初めの行（写像を決める行）の種類の文
    #[track_caller]
    fn kind(&self) -> String {
        self.look(&self.rows[0]).kind
    }

    #[track_caller]
    fn scene(&self, row: &str) -> Scene {
        let l = self.look(row);
        match (l.over, l.plot) {
            (Some(s), _) => s,
            (None, Plot::Scene(s)) => *s,
            _ => panic!("{row} は絵でない"),
        }
    }

    /// 厳密値（LaTeX）。出なければ理由
    fn try_exact(&self, row: &str) -> Result<String, String> {
        let names: Vec<String> = self.params.keys().cloned().collect();
        let values: Vec<f64> = names.iter().flat_map(|n| [self.params[n].re, 0.0]).collect();
        let r = graph_core::exact_eval(row, &self.rows.join("\n"), &names.join(","), &values, "", 0.0);
        if r.status() == 1 { Ok(r.latex().replace("\\left", "").replace("\\right", "")) } else { Err(r.reason()) }
    }

    #[track_caller]
    fn exact(&self, row: &str) -> String {
        // 描く道でも読める
        self.look(row);
        self.try_exact(row).unwrap_or_else(|e| panic!("{row} の厳密値が出ない: {e}"))
    }

    /// 数の値
    #[track_caller]
    fn number(&self, row: &str) -> f64 {
        let mut r = [row.to_string()];
        let _d = graph_core::generic::install(&self.rows.join("\n"), &mut r, &self.params).unwrap_or_else(|e| panic!("{row}: {e}"));
        let e = graph_core::parser::parse_with(&r[0], &graph_core::expand::names()).unwrap_or_else(|e| panic!("{row}: {}", e.message));
        let e = graph_core::expand::expand(&e, &self.params).unwrap_or_else(|e| panic!("{row}: {e}"));
        let p = graph_core::eval::Program::compile_with(&e, &[], &self.params).unwrap_or_else(|e| panic!("{row}: {e}"));
        let mut out = [Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        out[0].re
    }

    #[track_caller]
    fn near(&self, row: &str, want: f64) {
        let v = self.number(row);
        assert!((v - want).abs() <= 1e-10 * (1.0 + want.abs()), "{row} = {v}（正しくは {want}）");
    }

    #[track_caller]
    fn refuses(&self, row: &str, why: &str) {
        match self.try_look(row) {
            Err(e) => assert!(e.contains(why), "{row}: {e}"),
            Ok(l) => assert!(l.kind.contains(why), "{row}: {}", l.kind),
        }
    }
}

const ONE: &str = "ちょうど 1 つ";

/// 書き方と、名前・文字を変えた写像: どれも 1 つに決まる
#[test]
fn unique_maps_in_every_way_of_writing() {
    for (row, call, want) in [
        ("y=g(x):⇔y^(3)+y=x", "g(10)", 2.0),
        ("g(x)=y:⇔y^(3)+y=x", "g(10)", 2.0),
        ("g(x):=@unique(y) y^(3)+y=x", "g(10)", 2.0),
        ("m=F(t):⇔t=m^(3)+m", "F(-10)", -2.0),
        ("y=g_1(x):⇔2y+1=x", "g_1(7)", 3.0),
        ("y={nsd} (x):⇔y^(3)+y=x", "{nsd}(30)", 3.0),
        ("y=g(x):⇔y+e^(y)=x", "g(1)", 0.0),
        ("y=g(x):⇔y^(5)+2y=x+1", "g(2)", 1.0),
        ("y=g(x):⇔y^(3)=x", "g(-8)", -2.0),
        ("y=g(a,b):⇔2y=a+b", "g(1,4)", 2.5),
        ("y=g(a,b):⇔y^(3)+y=a+b", "g(6,4)", 2.0),
        ("y=g(a,b,c):⇔3y-a=b+c", "g(1,2,6)", 3.0),
        ("y=g(x):⇔(x>=0∧y=x)∨(x<0∧y=-x)", "g(-3)", 3.0),
        ("y=g(x):⇔(x>=0∧y=x^(2))∨(x<0∧y=2x)", "g(-3)", -6.0),
        ("y=g(x):⇔-y^(3)-y=x", "g(10)", -2.0),
        ("y=g(x):⇔y- sin(y)/2=x", "g(0)", 0.0),
    ] {
        let p = page(row);
        assert!(p.kind().contains(ONE) && p.kind().contains("どの"), "{row}: {}", p.kind());
        p.near(call, want);
    }
}

/// 値のある所が一部だけ
#[test]
fn maps_on_a_part_of_the_line() {
    for (row, place, call, want, outside) in [
        ("y=h(x):⇔y>=0∧y^(2)=x", "x ≥ 0", "h(9)", 3.0, "h(-1)"),
        ("y=h(x):⇔y<=0∧y^(2)=x", "x ≥ 0", "h(9)", -3.0, "h(-4)"),
        ("h(x):=@unique(y,0,∞) y^(2)=x", "x ≥ 0", "h(16)", 4.0, "h(-1)"),
        ("y=h(x):⇔(y^(2)=x∧y>0)∧(x>0)", "x > 0", "h(4)", 2.0, "h(0)"),
        ("y=L(x):⇔e^(y)=x", "x > 0", "L(1)", 0.0, "L(-2)"),
        ("y=h(x):⇔y=x^(2)∧x∈[0,1]", "0 ≤ x ≤ 1", "h(1/2)", 0.25, "h(2)"),
        ("y=h(x):⇔y>=0∧y^(3)+y=x", "x ≥ 0", "h(10)", 2.0, "h(-10)"),
        ("y=h(x):⇔y>=1∧y^(3)+y=x", "x ≥ 2", "h(10)", 2.0, "h(0)"),
        ("y=q(x):⇔ln(x)=y", "x > 0", "q(1)", 0.0, "q(0)"),
    ] {
        let p = page(row);
        assert!(p.kind().contains(ONE) && p.kind().contains(place), "{row}: {}", p.kind());
        p.near(call, want);
        p.refuses(outside, "値はありません");
    }
    // 対数の入った単調な式は、どの x でも
    let p = page("y=g(x):⇔ln(y)+y=x");
    assert!(p.kind().contains("どの x"), "{}", p.kind());
    p.near("g(1)", 1.0);
}

/// 2 つ以上ある: 値を選ばず、例と候補を出す
#[test]
fn many_valued_conditions_are_not_maps() {
    for (row, example, call, list) in [
        ("y=k(x):⇔y^(2)=x", "x = 4 のとき y は −2、2", "k(9)", "−3、3"),
        ("y=k(x):⇔y^(3)-y=x", "x = 0 のとき y は −1、0、1", "k(0)", "−1、0、1"),
        ("s=k(t):⇔s^(2)=t^(2)", "s は", "k(3)", "−3、3"),
        ("y=k(x):⇔y>=x∧y<=x+1∧y^(2)=x^(2)", "", "k(-1/2)", ""),
        ("y=k(x):⇔abs(y)=x", "x = 4 のとき y は −4、4", "k(1)", "−1、1"),
        ("y=k(x):⇔ sin(y)=x", "2 つ以上", "k(0)", "0"),
    ] {
        let p = page(row);
        let kind = p.kind();
        assert!(kind.contains("1 つに決まりません") && kind.contains(example), "{row}: {kind}");
        assert!(p.look(call).kind.contains(list), "{row} の {call}: {}", p.look(call).kind);
        p.refuses(&format!("{call}+1"), "1 つに決まりません");
        // グラフは、候補の枝を薄く
        let s = p.scene("y=k(x)");
        assert!(s.lines.iter().any(|l| l.points.len() > 30), "{row}: 枝が無い");
    }
}

/// 足すと 1 つに決まる条件のボタン
#[test]
fn buttons_make_it_unique() {
    let labels = |row: &str| -> Vec<String> { page(row).scene(row).actions.into_iter().map(|a| a.label).collect() };
    assert_eq!(labels("y=k(x):⇔y^(2)=x"), ["y ≥ 0 を足す", "y ≤ 0 を足す"]);
    assert_eq!(labels("m=k(x):⇔m^(2)=x+1"), ["m ≥ 0 を足す", "m ≤ 0 を足す"]);
    assert_eq!(labels("y=k(x):⇔ cos(y)=x"), ["0 ≤ y ≤ π を足す"], "{}", page("y=k(x):⇔ cos(y)=x").kind());
    assert!(labels("y=k(x):⇔y^(3)-y=x").is_empty());
    let s = page("y=k(x):⇔y^(2)=x").scene("y=k(x):⇔y^(2)=x");
    assert_eq!(s.actions[0].what, Act::Append("\\land y\\ge 0".into()));
}

/// 決まった写像は、ふつうの関数と同じに使える
#[test]
fn used_like_any_function() {
    let p = page("y=g(x):⇔y^(3)+y=x");
    assert_eq!(p.exact("g(10)"), "2");
    assert_eq!(p.exact("g(g(10)*5)"), "2");
    assert_eq!(p.exact("g(5/8)"), "\\frac{1}{2}");
    // 合成・積分（∫₀² g = 2·1 − ∫₀¹ (y³+y) dy = 5/4）・微分（1/(3y²+1)）
    p.near("g(g(30)+7)", 2.0);
    p.near("@int(x,0,2) g(x)", 1.25);
    p.near("g'(10)", 1.0 / 13.0);
    p.near("@sum(k,1,2) g(k*(k^2+1))", 3.0);
    assert!(p.look("@forall(x) g(x)^(3)+g(x)=x").kind.contains("（真）"));
    assert!(p.look("@forall(x∈[0,∞)) g(x)>=0").kind.contains("（真）"), "{}", p.look("@forall(x∈[0,∞)) g(x)>=0").kind);
    assert!(p.look("@forall(x) g(x)>=0").kind.contains("（偽）"), "{}", p.look("@forall(x) g(x)>=0").kind);
    assert!(!p.look("@forall(x) @forall(y) x<y⇒g(x)<g(y)").kind.contains("（偽）"));
    assert!(p.look("@exists(x) g(x)=3").kind.contains("（真）"));
    assert!(p.look("@forall(x) g(x)=x").kind.contains("（偽）"));
    p.look("y=g(x)");
    p.look("y=g'(x)");
    p.look("⦃x∣g(x)>1⦄");
    let h = page("y=h(x):⇔y>=0∧y^(2)=x");
    assert_eq!(h.exact("h(2)"), "\\sqrt{2}");
    assert_eq!(h.exact("@int(x,0,4) h(x)"), "\\frac{16}{3}");
    assert!(h.scene(&h.rows[0]).notes.iter().any(|n| n.contains("\\sqrt{x}")), "{:?}", h.scene(&h.rows[0]).notes);
    // 写像を使う写像
    let two = page("y=f(x):⇔2y=x ; y=g(x):⇔y^(3)+y=f(x)");
    two.near("g(20)", 2.0);
}

/// スライダーで動く条件: 値は引数の式と同じ桁まで。決まり方も変わる
#[test]
fn sliders_move_the_condition() {
    let row = "y=g(x):⇔y^(3)+a*y=x";
    for (a, call, want) in [(1.0, "g(10)", 2.0), (0.0, "g(8)", 2.0), (2.0, "g(12)", 2.0)] {
        let p = page(row).with("a", a);
        assert!(p.kind().contains(ONE), "a = {a}: {}", p.kind());
        p.near(call, want);
        assert!(p.look(call).used_params.contains(&"a".to_string()));
    }
    let p = page(row).with("a", -1.0);
    assert!(p.kind().contains("1 つに決まりません"), "{}", p.kind());
    // 楕円の軌道の式 E − e sin E = M: 0 ≤ e < 1 なら 1 つ
    let kepler = "y=k(x):⇔y-a* sin(y)=x";
    for a in [0.0, 0.3, 0.9] {
        let p = page(kepler).with("a", a);
        assert!(p.kind().contains("どの x"), "a = {a}: {}", p.kind());
        let v = p.number("k(1)");
        assert!((v - a * v.sin() - 1.0).abs() < 1e-13, "{v}");
    }
    assert!(page(kepler).with("a", 2.0).kind().contains("1 つに決まりません"));
}

/// 整数の値の写像と、短い名前の対
#[test]
fn integer_valued_maps_agree_with_the_short_names() {
    let gcd = page("d=g(a,b):⇔d∣a∧d∣b∧ @forall(e∈ℕ) e∣a∧e∣b⇒e<=d");
    let lcm = page("m=l(a,b):⇔m∈ℕ∧a∣m∧b∣m∧ @forall(k∈ℕ) a∣k∧b∣k⇒m<=k");
    for (a, b) in [(12, 18), (18, 12), (7, 5), (100, 75), (6, 6), (1, 9)] {
        gcd.near(&format!("g({a},{b})-gcd({a},{b})"), 0.0);
        lcm.near(&format!("l({a},{b})-lcm({a},{b})"), 0.0);
    }
    assert_eq!(gcd.exact("g(12,18)"), "6");
    assert_eq!(gcd.exact("@sum(k,1,6) g(k,6)"), "15");
    assert!(gcd.kind().contains("整数の値") && gcd.kind().contains(ONE) && gcd.kind().contains("調べた"), "{}", gcd.kind());
    let floor = page("n=f(x):⇔n∈ℤ∧n<=x<n+1");
    for x in ["7/2", "-7/2", "3", "0"] {
        floor.near(&format!("f({x})-floor({x})"), 0.0);
    }
    assert!(floor.kind().contains(ONE), "{}", floor.kind());
    let rem = page("r=R(a,b):⇔r∈ℤ∧(@exists(q∈ℤ) (a=b*q+r))∧0<=r<b");
    for (a, b) in [(17, 5), (20, 4), (3, 8)] {
        rem.near(&format!("R({a},{b})-mod({a},{b})"), 0.0);
    }
    // 2 つ以上・無い
    let divisor = page("d=t(a):⇔d∈ℕ∧d∣a");
    assert!(divisor.kind().contains("1 つに決まりません"), "{}", divisor.kind());
    let half = page("n=p(a):⇔n∈ℤ∧2n=a");
    assert!(half.kind().contains("無い"), "{}", half.kind());
    half.near("p(8)", 4.0);
    half.refuses("p(7)", "値はありません");
    // 条件を書き違えた最大公約数（最小の公約数）は、1
    page("d=g(a,b):⇔d∈ℕ∧d∣a∧d∣b∧ @forall(e∈ℕ) e∣a∧e∣b⇒d<=e").near("g(12,18)", 1.0);
}

/// 集合を渡す写像と、短い名前の対
#[test]
fn maps_of_sets_agree_with_the_short_names() {
    let sup = page("m=s(A):⇔ @forall(x∈A) (x<=m)∧ @forall(u) @forall(x∈A) (x<=u)⇒m<=u");
    let inf = page("m=b(A):⇔(@forall(x∈A) (x>=m))∧ @forall(u) @forall(x∈A) (x>=u)⇒m>=u");
    for (set, top, low) in [("[0,1)", 1.0, 0.0), ("(-2,3]", 3.0, -2.0), ("⦃1,3,2⦄", 3.0, 1.0), ("[0,1]∪[5,6)", 6.0, 0.0), ("⦃x∣x^(2)<2⦄", 2f64.sqrt(), -2f64.sqrt())] {
        sup.near(&format!("s({set})"), top);
        inf.near(&format!("b({set})"), low);
        sup.near(&format!("s({set})-@supof({set})"), 0.0);
        inf.near(&format!("b({set})-@infof({set})"), 0.0);
    }
    let named = page("m=s(A):⇔ @forall(x∈A) (x<=m)∧ @forall(u) @forall(x∈A) (x<=u)⇒m<=u ; B=⦃x∣0<x<5⦄ ; A=[0,2]");
    named.near("s(B)", 5.0);
    named.near("s(A)", 2.0);
    sup.refuses("s([0,∞))", "値はありません");
    // 上界であるだけなら 1 つに決まらない。最大値は、開いた端では無い
    page("m=s(A):⇔ @forall(x∈A) x<=m").refuses("s([0,1])", "1 つに決まりません");
    let max = page("m=s(A):⇔m∈A∧ @forall(x∈A) x<=m");
    max.near("s([0,1])", 1.0);
    max.refuses("s([0,1))", "値はありません");
}

/// 点・行列を渡す写像と、短い名前の対
#[test]
fn maps_of_points_and_matrices() {
    let mid = page("P=c(A,B):⇔ @norm(P-A) = @norm(P-B) ∧ @norm(P-A) + @norm(P-B) = @norm(A-B)");
    assert_eq!(mid.exact("c((0,0),(4,2))"), "(2,1)");
    let plain = page("P=c(A,B):⇔P-A=B-P ; A=(1,1) ; C=(3,5)");
    assert_eq!(plain.exact("c(A,C)"), "(2,3)");
    // 同じ距離だけなら、直線の上の全部
    page("P=c(A,B):⇔ @norm(P-A) = @norm(P-B)").refuses("c((0,0),(4,2))", "値を求められません");
    // 外心: 3 点から同じ距離
    let circum = page("P=c(A,B,C):⇔ @norm(P-A) = @norm(P-B) ∧ @norm(P-B) = @norm(P-C)");
    assert_eq!(circum.exact("c((0,0),(4,0),(0,2))"), "(2,1)");
    circum.refuses("c((0,0),(1,0),(2,0))", "値はありません");
    let inv = page("B=v(A):⇔AB=I∧BA=I");
    for m in ["⟦1,2;3,4⟧", "⟦2,1;1,1⟧", "⟦1,0,1;0,2,0;1,0,2⟧"] {
        assert_eq!(inv.exact(&format!("v({m})")), page("x=0").exact(&format!("@inv({m})")), "{m}");
    }
    inv.refuses("v(⟦1,2;2,4⟧)", "値はありません");
    // 跡と行列式（値は数）
    let det = page("d=D(A):⇔d*I=A*A");
    assert_eq!(det.exact("D(⟦0,2;2,0⟧)"), "4");
    det.refuses("D(⟦1,2;3,4⟧)", "値はありません");
    // 点が動けば値も動く
    let moving = page("P=c(A,B):⇔P-A=B-P ; A=(k,0)").with("k", 4.0);
    assert_eq!(moving.exact("c(A,(0,2))"), "(2,1)");
    assert!(moving.look("c(A,(0,2))").used_params.contains(&"k".to_string()));
}

/// 真偽の定義と、名前の重なりは今までどおり
#[test]
fn truth_definitions_keep_their_reading() {
    let p = page("P(x):⇔x>3 ; R(x,y):⇔3∣x-y");
    assert!(p.look("P(5)").kind.contains("（真）"));
    assert!(p.look("P(1)").kind.contains("（偽）"));
    assert!(p.look("R(7,1)").kind.contains("（真）"));
    page("P(x):⇔@unique(y) y^(2)=x").look("P(0)");
    page("y=g(x):⇔y^(3)+y=x ; g(x)=x+1").refuses("y=g(x):⇔y^(3)+y=x", "ほかの行で定義しています");
    // 条件の行と真偽の定義を一緒に
    let q = page("P(x,y):⇔y^(3)+y=x ; y=g(x):⇔P(x,y)");
    q.near("g(10)", 2.0);
    page("y=g(x):⇔y^(3)+b*y=x").refuses("y=g(x):⇔y^(3)+b*y=x", "b が決まっていません");
    page("y=g(x):⇔x>0").refuses("y=g(x):⇔x>0", "条件に出てきません");
}

/// 縦線の判定の絵
#[test]
fn the_vertical_line_counts_the_values() {
    let one = page("y=g(x):⇔y^(3)+y=x").scene("y=g(x):⇔y^(3)+y=x");
    let f = one.frames.as_ref().expect("▶ が無い");
    assert!(f.texts.iter().all(|t| t.starts_with("g(")), "{:?}", f.texts);
    assert_eq!(one.handles.len(), 1);
    let two = page("y=k(x):⇔y^(2)=x").scene("y=k(x):⇔y^(2)=x");
    let f = two.frames.as_ref().expect("▶ が無い");
    assert!(f.texts.iter().any(|t| t.contains("y が 2 個")) && f.texts.iter().any(|t| t.contains("y が無い")), "{:?}", f.texts);
    // 文字が x・y でなくても
    let s = page("m=k(t):⇔m^(2)=t").scene("m=k(t):⇔m^(2)=t");
    assert!(s.labels[0].text.contains("t = ") && s.labels[0].text.contains("m が"), "{}", s.labels[0].text);
}
