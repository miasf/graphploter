//! 教科書の式を、専用の命令を使わずにそのまま書いた行（文書 33）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use sets::Sets;

/// 大きな数が打ち消し合う和: 厳密値も、行の数の値も（f64 のままでは 0 になる）
#[test]
fn cancelled_sums_keep_their_value() {
    for (row, value) in [
        ("3^(50)+2-3^(50)", 2.0),
        ("7-10^(30)+10^(30)", 7.0),
        ("sqrt(5^(40)+9-5^(40))", 3.0),
        ("(10^(18)+1)^(2)-10^(36)-2*10^(18)", 1.0),
        ("0.1+0.2-0.3", 0.0),
    ] {
        let r = evaluate(row, &Params::new());
        assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: {:?}", r.outcome);
        assert_eq!(r.approx.map(|v| v.0), Some(value), "{row}");
        let shown = Sets::new().mesh(row).values();
        // 形・個数・長さ・数値か・全部の個数の後に、実部と虚部
        assert_eq!(shown[5..], [value, 0.0], "{row}");
    }
}

/// 極形式の大きさと e が、つながって別の命令にならない
#[test]
fn polar_forms_do_not_glue_commands() {
    let r = graph_core::exact_eval("ln(-1)", "", "", &[], "", 0.0);
    assert_eq!(r.polar(), r"\pi e^{\frac{\pi}{2}i}");
}

/// 文の中の集合の相等（文書 33 の TI2）: S ≠ ∅ は「S の要素がある」、S = T は互いに含む
#[test]
fn sets_are_compared_inside_statements() {
    let s = Sets::new().set("line=true").def("A=⦃x∣x∈(1,3]⦄").def("B=⦃0,2⦄");
    for (row, truth) in [
        ("@exists(r) (r>0∧(r,2*r)∩A=∅)", true),
        ("@forall(r) (r>0⇒(r,2*r)∩A≠∅)", false),
        ("@forall(r) (0<r<3⇒(0,r)∖B≠∅)", true),
        ("@exists(r) (r>0∧(2-r,2+r)∩B=⦃2⦄)", true),
        ("@forall(r) (r>0⇒(2-r,2+r)∩B=⦃2⦄)", false),
        ("@exists(r) (r>0∧∅≠A∩(5-r,5))", true),
    ] {
        let kind = s.mesh(row).kind();
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {kind}");
    }
    // 境界の定義: どの近くにも A の点と A でない点がある
    let near = "⦃x∣@forall(r) (r>0⇒((x-r,x+r)∩A≠∅∧(x-r,x+r)∖A≠∅))⦄";
    let edge = s.shape(near);
    assert_eq!((edge.xs(), edge.kind.contains("近似")), (vec![1.0, 3.0], false), "{}", edge.kind);
    // 集積点: 自分以外の B の点が近くにいつもある（有限集合には無い）
    assert!(s.shape("⦃x∣@forall(r) (r>0⇒((x-r,x+r)∩B)∖⦃x⦄≠∅)⦄").is_empty());
    // 集合どうしでない A ∩ x = 2 は、今までどおり「A に入り、x = 2」の縦線
    let line = s.shape("A∩x=2");
    assert!(line.ends.len() == 2 && line.ends.iter().all(|p| (p[0] - 2.0).abs() < 1e-5), "{line:?}");
    assert!(s.shape("A∩x=0").is_empty());
}

/// 右辺に ∃・∀ のある定義の行は、文（S と右辺が等しいか）でなく定義。行の絵も出る
#[test]
fn definitions_with_quantifiers_stay_definitions() {
    let s = Sets::new().set("line=true").slider("c", 4.0);
    for (name, set) in [
        ("S", "⦃x∣@exists(y) (x-1)^(2)+y^(2)<=4⦄"),
        ("E", "⦃x∣@exists(p∈(-sqrt(c),sqrt(c))) x=p^(2)⦄"),
        ("U", "⦃x∣@forall(t) (0<t<1⇒x>t)⦄"),
        ("F(n)", "⦃x∣@exists(k∈⦃1,2⦄) abs(x-k)<n/8⦄"),
    ] {
        let row = format!("{name}={set}");
        let kind = s.clone().def(&row).mesh(&row).kind();
        assert!(kind.starts_with(&format!("{name} の定義")), "{row}: {kind}");
    }
    let s = s.def("S=⦃x∣@exists(y) (x-1)^(2)+y^(2)<=4⦄");
    assert!(!s.shape("S=⦃x∣@exists(y) (x-1)^(2)+y^(2)<=4⦄").is_empty());
    s.same("S", "⦃x∣-1<=x<=3⦄");
}

/// 上限・下限は、表示の箱（±5）によらない（文書 33 の TI3）。箱の外まで続くだけの集合を「有界でない」と言わない
#[test]
fn bounds_do_not_depend_on_the_view() {
    let s = Sets::new();
    for (row, said, not) in [
        ("@supof(⦃x∣2<=x<=70⦄)", "sup S = 70 · max S = 70", "無い"),
        ("@infof(⦃x^2-8*x∣x∈ℝ⦄)", "inf S = −16 · min S = −16", "無い"),
        ("@supof(⦃x∣x^2<30⦄)", "sup S = 5.477226 · max S は無い", "判定できません"),
        ("@supof(⦃x∣0<x<1∨200<x<200.5⦄)", "sup S = 200.5 · max S は無い", "判定できません"),
        ("@supof(⦃x∣x>=7⦄)", "sup S は無い（上に有界でない）", "="),
        ("@supof(⦃x∣x^2+1<0⦄)", "sup S は無い（空集合）", "="),
        // 番号で並ぶ値: 入らない上限
        ("@supof(⦃3-2/n∣n∈ℕ⦄)", "sup S = 3 · max S は無い", "判定できません"),
        ("@infof(⦃cos(x)∣x∈ℝ⦄)", "inf S = −1", "無い"),
        ("@supof(ℤ∩[0,44.5])", "sup S = 44 · max S = 44", "無い"),
        // 平面の集合の影
        ("@supof(⦃x∣(x,y)∈⦃(x,y)∣4*x^2+y^2<=1⦄⦄)", "sup S = 0.5 · max S = 0.5", "無い"),
    ] {
        let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let kind = kind.split_once('·').map_or(kind.as_str(), |k| k.1);
        assert!(kind.contains(said) && !kind.contains(not), "{row}: {kind}");
    }
    // 値として: 影の幅
    let s = Sets::new().def("D=⦃(x,y)∣x^2+9*y^2<=36⦄");
    assert_eq!(s.mesh("@supof(⦃x∣(x,y)∈D⦄)-@infof(⦃x∣(x,y)∈D⦄)").values()[5..], [12.0, 0.0]);
    // 行の変数が条件に残るとき、要素と取り違えない
    // 範囲が無くても、式の計算で決まる（TI9 の試験）
    // t の範囲を書けば、点ごとに求めて描く: 0 ≤ x ≤ 4 で √x、その先は 2
    let (curve, known) = (s.shape("y=@supof(⦃t∣t∈[0,2]∧t^2<=x⦄)"), s.shape("y=min(sqrt(x),2)"));
    assert!(curve.solid > 5.0 && (curve.solid - known.solid).abs() < 0.05, "{curve:?}\n{known:?}");
}

/// 式の集合を動く量化は、中の番号を動かした文と同じ
#[test]
fn elements_of_image_sets() {
    let s = Sets::new();
    for (row, truth) in [
        ("@forall(s∈⦃3-2/n∣n∈ℕ⦄) s<3", true),
        ("@forall(s∈⦃3-2/n∣n∈ℕ⦄) s<2.99", false),
        ("@forall(s) (s∈⦃t^2∣t∈ℝ⦄⇔s>=0)", true),
        ("@exists(n) (n∈⦃2*n∣n∈[0,1]⦄∧@forall(m∈⦃n+k∣k∈[0,1]⦄) m>=2)", true),
        ("@exists(s∈⦃t^2∣t∈[0,2]⦄) s>4", false),
    ] {
        let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {kind}");
        // 番号の値を、要素の値と言わない
        assert!(!kind.contains("s = "), "{row}: {kind}");
    }
}

/// 点を返す自作の関数を、重ねて使う（文書 33 の TI5）。名前や重みを替えても同じ
#[test]
fn point_valued_functions_compose() {
    let s = Sets::new().set("line=true").def("A=(0,0)").def("B=(4,2)").def("D=(1,5)").def("M(U,V)=(U+V)/2").def("H(P,Q,t)=(1-t)*P+t*Q").def("T(P,Q,R)=(P+Q+R)/3").def("C=M(A,B)");
    for (row, [x, y]) in [
        ("M(A,B)", [2.0, 1.0]),
        ("M(M(A,B),B)", [3.0, 1.5]),
        ("M(C,B)", [3.0, 1.5]),
        ("M(B,M(B,A))", [3.0, 1.5]),
        ("M(M(M(A,B),B),B)", [3.5, 1.75]),
        ("H(H(A,B,1/2),B,1/2)", [3.0, 1.5]),
        ("T(A,M(A,B),D)", [1.0, 2.0]),
        ("H(M(A,D),D,1/3)", [2.0 / 3.0, 10.0 / 3.0]),
        ("2*M(M(A,B),B)-B", [2.0, 1.0]),
    ] {
        let got = s.shape(row).points;
        assert!(matches!(got.as_slice(), [p] if (p[0] - x).abs() < 1e-5 && (p[1] - y).abs() < 1e-5), "{row}: {got:?}");
    }
    // 三角形の重心は、中線を 2 : 1 に分ける点
    s.same("H(A,M(B,D),2/3)", "T(A,B,D)");
}

/// 条件を下付きにした上限・最大（文書 33 の TI4）: sup_{条件} E は sup{E ∣ 条件}。ベクトルの成分の数は、行列か ℝⁿ から決まる
#[test]
fn extrema_over_conditions() {
    let s = Sets::new()
        .set("line=true")
        .def("A=⟦1,2;0,1⟧")
        .def("B=⟦2,0,0;0,0,5;0,3,0⟧")
        .def("K=⟦5,2;2,2⟧")
        .slider("a", 3.0);
    let root = 2f64.sqrt();
    let far = |row: &str, want: f64| {
        let got = s.mesh(row).values()[5];
        assert!((got - want).abs() < 1e-9 * (1.0 + want.abs()), "{row}: {got}（期待 {want}）");
    };
    // 作用素ノルム: 最大と最小の特異値は √2 + 1 と √2 − 1
    for v in ["v", "u", "p"] {
        far(&format!("@sup({v}; @norm({v})=1) @norm(A{v})"), root + 1.0);
        far(&format!("@inf({v}; @norm({v})=1) @norm(A{v})"), root - 1.0);
        far(&format!("@sup({v}; {v}≠0) (@norm(A{v}))/(@norm({v}))"), root + 1.0);
    }
    far("@max(v; @norm(v)<=1) @norm(Av)", root + 1.0);
    far("@sup(v; @norm(v)<1) @norm(Av)", root + 1.0);
    far("(@sup(v; @norm(v)=1) @norm(Av))/(@inf(v; @norm(v)=1) @norm(Av))", 3.0 + 2.0 * root);
    // 1 ノルムは列の絶対値の和の最大、最大値ノルムは行の
    far("@sup(v; @lpnorm(v,1)=1) @lpnorm(Av,1)", 3.0);
    far("@max(v; @norm(v)=1) @norm(Bv)", 5.0);
    far("@min(v; @norm(v)=1) @norm(Bv)", 2.0);
    far("@max(v; v∈[-∞,∞]×[-∞,∞], @norm(v)=1) @norm(Av)", root + 1.0);
    // 2 次形式の最大は、いちばん大きい固有値
    far("@max(x,y; x^2+y^2=1) (5x^2+4x*y+2y^2)", 6.0);
    far("@max(v; @norm(v)=1) @dot(v,K*v)", 6.0);
    // 円・直線・4 次の曲線・球面・動く名前はスライダーと別
    far("@max(x,y; x^2+y^2=1) (x*y)", 0.5);
    far("@min(x,y; x^2+y^2=1) x", -1.0);
    far("@max(x,y; x+y=1) (x*y)", 0.25);
    far("@max(x,y; a*x+y=6) (x*y)", 3.0);
    far("@max(x,y; x^4+y^4=1) (x+y)", 2f64.powf(0.75));
    far("@max(x,y,z; x^2+y^2+z^2=1) (x*y*z)", 3f64.powf(-1.5));
    far("@min(x,y; x*y=1,x>0) (x+y)", 2.0);
    far("@max(x,y; 0<=x<=1,0<=y<=2) (x+y-x*y)", 2.0);
    // 1 つの文字・整数・自然数
    far("@max(t; t^2<=4) (t^3)", 8.0);
    far("@max(k∈ℤ∩[1,3]) k^2", 9.0);
    far("@max(i∈⦃1,4,2⦄) i^2", 16.0);
    far("@sup(n∈ℕ) (1-1/n)", 1.0);
    // 定義の集合で書いた形も同じ
    far("@supof(⦃@norm(Av)∣v∈ℝ^2,@norm(v)=1⦄)+0", root + 1.0);
    // 取られない最大・決まらない上限は、値を言わない
    assert!(s.error("@max(v; @norm(v)<1) @norm(Av)").contains("max"));
    assert!(s.error("@sup(x,y; x*y=1) (x+y)").contains("決められません"));
    // 使わなかった読み方（v を関数と見た L² ノルム）の注を付けない
    let kind = s.read("@sup(v; @lpnorm(v,2)=1) @lpnorm(Av,2)").unwrap();
    assert!(kind.contains("向きを細かく分けて") && !kind.contains("積分"), "{kind}");
    // 閉じ忘れの括弧は、落ちずに誤りにする
    s.error("max ⦃@norm(Av) abs(∣v∈ℝ^2, @norm(v) =1⦄");
    // 有界でない・条件に合う点が無い: 探した値を答えにしない
    for row in ["@sup(t; t>=7) t", "@sup(x,y; x>=0,y>=0) (x+y)", "@max(x,y; x^2+y^2<0) (x+y)", "@sup(v; @norm(v)>=1) @norm(Av)"] {
        s.error(row);
    }
}

/// 式で書いたスライダー（a = π/3）は、厳密値の道では小数でなく式のまま（文書 33 の TI6）
#[test]
fn sliders_written_as_formulas_stay_exact() {
    let exact = |source: &str, defs: &str, rows: &[(&str, f64)]| {
        let names: Vec<&str> = rows.iter().map(|(r, _)| r.split('=').next().unwrap()).collect();
        let values: Vec<f64> = rows.iter().flat_map(|(_, v)| [*v, 0.0]).collect();
        let written: Vec<&str> = rows.iter().map(|(r, _)| *r).collect();
        let r = graph_core::exact_eval(source, defs, &names.join(","), &values, &written.join("\n"), 0.0);
        assert_eq!(r.status(), 1, "{source}: {} {}", r.latex(), r.reason());
        r.latex()
    };
    let third = ("a=pi/3", std::f64::consts::FRAC_PI_3);
    for (source, want) in [
        ("cos(a)", r"\frac{1}{2}"),
        ("sin(2a)", r"\frac{\sqrt{3}}{2}"),
        ("a^2", r"\frac{\pi^{2}}{9}"),
        ("@int(x,0,a) sin(x)", r"\frac{1}{2}"),
        ("@lim(x,a) (sin(x)-sin(a))/(x-a)", r"\frac{1}{2}"),
        ("f(a)", r"\frac{3}{4}"),
    ] {
        assert_eq!(exact(source, "f(x)=sin(x)^2", &[third]), want, "{source}");
    }
    // ほかのスライダーを使う式・分数・根号
    let root = 2f64.sqrt();
    assert_eq!(exact("b*a", "", &[("a=sqrt(2)", root), ("b=3a", 3.0 * root)]), "6");
    assert_eq!(exact("3k", "", &[("k=1/3", 1.0 / 3.0)]), "1");
    // 動かした後（値が式と違う）は、今の値
    assert_eq!(exact("2a", "", &[("a=pi/3", 0.25)]), "0.5");
}

/// べき級数の収束する範囲（文書 33 の TI8）: 範囲は項の比の極限から、端は別に。絵は範囲の中だけ
#[test]
fn power_series_say_where_they_converge() {
    let s = Sets::new().slider("a", 0.5).def("g(t)=@sum(n,0,∞) t^n");
    for (row, range) in [
        ("y=@sum(n,0,∞) x^n", "−1 < x < 1。"),
        ("y=@sum(k,1,∞) x^k/k", "−1 ≤ x < 1。"),
        ("y=@sum(k,1,∞) (-1)^k x^k/k", "−1 < x ≤ 1。"),
        ("y=@sum(n,1,∞) x^n/n^3", "−1 ≤ x ≤ 1。"),
        ("y=@sum(n,1,∞) x^n/sqrt(n)", "−1 ≤ x < 1。"),
        ("y=@sum(n,0,∞) (x-3)^n/2^n", "1 < x < 5。"),
        ("y=@sum(n,0,∞) x^(2n)/3^n", "−√3 < x < √3。"),
        ("y=@sum(n,0,∞) ((2n)!)/((n!)^2) x^n", "−1/4 ≤ x < 1/4。"),
        ("y=@sum(n,1,∞) x^(-n)", "x < −1, 1 < x。"),
        ("y=@sum(n,0,∞) x^n/(n!)", "すべての x"),
        ("y=@sum(n,0,∞) (a*x)^n", "−2 < x < 2。"),
        ("y=g(x)", "−1 < 引数 < 1。"),
    ] {
        let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(kind.contains(&format!("収束する範囲は {range}")) && !kind.contains("まだ収束していない"), "{row}: {kind}");
    }
    assert!(s.read("y=@sum(n,0,∞) (n!) x^n").unwrap().contains("x = 0 だけ"));
    // 値の無い項（n = 0 で 1/0）があれば、範囲を言わない
    assert!(!s.read("y=@sum(n,0,∞) x^n/n").is_ok_and(|k| k.contains("収束する範囲")));
    // 絵は、範囲の中だけの閉じた形と同じ（√(1 − x²) を掛けた 0 で、範囲の外を消す）
    for (row, known) in [
        ("y=@sum(n,0,∞) x^n", "y=1/(1-x)+0*sqrt(1-x^2)"),
        ("y=@sum(k,1,∞) x^k/k", "y=-ln(1-x)+0*sqrt(1-x^2)"),
        ("y=@sum(k,1,∞) k*x^k", "y=x/(1-x)^2+0*sqrt(1-x^2)"),
        ("y=@sum(n,0,∞) (a*x)^n", "y=1/(1-x/2)+0*sqrt(4-x^2)"),
        ("y=@sum(n,0,∞) (-1)^n x^n/(n!)", "y=exp(-x)"),
        ("y=g(x)", "y=1/(1-x)+0*sqrt(1-x^2)"),
        // 負の大きな x でも桁落ちしない（部分和だと x = −9 で 10⁻¹³ ほど、広い範囲では絵が乱れる）
        ("y=@sum(n,0,∞) x^n/(n!)", "y=exp(x)"),
    ] {
        let (a, b) = (s.shape(row), s.shape(known));
        assert!(b.solid > 3.0 && (a.solid - b.solid).abs() < 0.02 * b.solid, "{row}: {} と {}", a.solid, b.solid);
    }
}

/// 条件に行の文字が残る上限・下限（文書 33 の TI9）: 範囲を書かなくても、値は文字の式になる。絵は、手で書いた式と同じ
#[test]
fn bounds_that_depend_on_the_row_letters() {
    let s = Sets::new().slider("a", 2.0).def("f(x)=@supof(⦃t∣t^2<=x⦄)").def("g(u)=u^2");
    for (row, known) in [
        ("y=@supof(⦃t∣t^2<=x⦄)", "y=sqrt(x)"),
        ("y=@infof(⦃t∣(t∈ℝ)∧(t^2<=x)⦄)", "y=-sqrt(x)"),
        ("y=max ⦃t∣t^2<=x⦄", "y=sqrt(x)"),
        ("y=@supof(⦃t∣g(t)<=x⦄)", "y=sqrt(x)"),
        ("y=f(x)", "y=sqrt(x)"),
        ("y=f(x-1)+1", "y=sqrt(x-1)+1"),
        ("y=@supof(⦃t∣t^2<a*x⦄)", "y=sqrt(2x)"),
        ("y=@supof(⦃t∣t^2+2t<=x⦄)", "y=sqrt(x+1)-1"),
        ("y=@supof(⦃t∣e^(t)<=x⦄)", "y=ln(x)"),
        ("y=@infof(⦃t∣2^(t)>=x⦄)", "y=ln(x)/ln(2)"),
        ("y=@supof(⦃t∣ln(t)<=x⦄)", "y=exp(x)"),
        ("y=@supof(⦃t∣t^3<=x⦄)", "y=surd(x,3)"),
        ("y=@supof(⦃t∣t^4<=x⦄)", "y=sqrt(sqrt(x))"),
        ("y=@supof(⦃t∣t<=sin(x), t<=cos(x)⦄)", "y=min(sin(x),cos(x))"),
        ("y=@infof(⦃t∣t>=x, t>=x^2⦄)", "y=max(x,x^2)"),
        ("y=@supof(⦃t∣abs(t)+abs(x)<=2⦄)", "y=2-abs(x)+0*sqrt(4-x^2)"),
        ("y=@supof(⦃t∣(t∈ℚ)∧(t^2<x)⦄)", "y=sqrt(x)"),
        ("y=@supof(⦃t∣@forall(s,0,1) (t<=s^2+x*s)⦄)", "y=min(max(-x/2,0),1)^2+x*min(max(-x/2,0),1)"),
        ("y=@max(t,-1,1) (x*t-t^2)", "y=x*min(max(x/2,-1),1)-min(max(x/2,-1),1)^2"),
        ("y=@supof(⦃n∣(n∈ℤ)∧(n<=x)⦄)", "y=floor(x)"),
        ("y=max ⦃n∣(n∈ℤ)∧(2n<x)⦄", "y=ceil(x/2)-1"),
        ("y=@infof(⦃n∣(n∈ℤ)∧(n>x)⦄)", "y=floor(x)+1"),
        ("y=@supof(⦃n∣(n∈ℕ)∧(n^2<=x)⦄)", "y=floor(sqrt(x))+0*sqrt(x-1)"),
    ] {
        s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let (a, b) = (s.shape(row), s.shape(known));
        assert!(b.solid > 2.0 && (a.solid - b.solid).abs() < 0.02 * b.solid, "{row}: {} と {known}: {}", a.solid, b.solid);
    }
    for (row, text) in [
        ("y=@supof(⦃t∣t^2<=x⦄)", "上限は √x（x ≥ 0）"),
        ("y=@supof(⦃t∣t^2<=x⦄)", "x < 0 では集合が空"),
        ("y=@supof(⦃t∣t^2<=a*x⦄)", "上限は √(ax)（ax ≥ 0）"),
        ("y=@infof(⦃t∣e^(t)>=x⦄)", "x ≤ 0 では下に有界でない"),
        ("y=@max(t,-1,1) (x*t-t^2)", "x²/4（x ≥ −2 かつ x ≤ 2）"),
    ] {
        let kind = s.read(row).unwrap();
        assert!(kind.contains(text), "{row}: {kind}");
    }
    // 無いものは、無いと言う。作れないときは、違う値を出さずに断る
    for (row, why) in [
        ("y=@supof(⦃t∣t>=x⦄)", "上に有界でない"),
        ("y=max ⦃t∣t<x⦄", "最大の元がありません"),
        ("y=@supof(⦃t∣t<x, t>x⦄)", "空なので"),
        ("y=@supof(⦃t∣sin(t)<=x⦄)", "作れませんでした"),
        ("y=@supof(⦃t∣(t∈ℚ)∧(t^2=x)⦄)", "作れませんでした"),
    ] {
        let e = s.read(row).unwrap_err();
        assert!(e.contains(why), "{row}: {e}");
    }
}
