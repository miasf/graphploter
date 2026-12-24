//! 教科書の式を、専用の命令を使わずにそのまま書いた行（文書 33）。答えは手計算

#[path = "common/sets.rs"]
mod sets;
mod common;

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
        ("@supof(⦃x∣x^2<30⦄)", "sup S = √30 ≈ 5.477226 · max S は無い", "判定できません"),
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
    // 取られない最大・無い上限は、値を言わない（x + 1/x はいくらでも大きくなる。文書 33 の TS1 で、閉包の形から決まるようになった）
    assert!(s.error("@max(v; @norm(v)<1) @norm(Av)").contains("max"));
    assert!(s.error("@sup(x,y; x*y=1) (x+y)").contains("上に有界でありません"));
    // 使わなかった読み方（v を関数と見た L² ノルム）の注を付けない
    let kind = s.read("@sup(v; @lpnorm(v,2)=1) @lpnorm(Av,2)").unwrap();
    // 2 ノルムは特異値で決まるので、探した値という注も付かない（文書 33 の TS3）。1 ノルムは探す
    assert!(!kind.contains("向きを細かく分けて") && !kind.contains("積分"), "{kind}");
    let kind = s.read("@sup(v; @lpnorm(v,1)=1) @lpnorm(Av,1)").unwrap();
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
        ("y=@supof(⦃t∣sin(t)<=x⦄)", "周期的"),
        ("y=@supof(⦃t∣t+sin(t)<=x⦄)", "作れませんでした"),
        ("y=@supof(⦃t∣(t∈ℚ)∧(t^2=x)⦄)", "作れませんでした"),
    ] {
        let e = s.read(row).unwrap_err();
        assert!(e.contains(why), "{row}: {e}");
    }
}

/// 行の数の値（組なら成分ごと）
fn numbers(s: &Sets, row: &str) -> Vec<f64> {
    s.mesh(row).values().get(5..).unwrap_or_default().chunks(2).map(|v| v[0]).collect()
}

fn close(got: &[f64], want: &[f64], tol: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol), "{what}: {got:?} ≠ {want:?}");
}

/// Σ・Π の添字の i（虚数単位と同じ字）は、中の Σ・Π の条件・列の番号でも添字。範囲の無い j ≠ i は i と同じ範囲（文書 33 の TI10）
#[test]
fn inner_conditions_use_the_outer_index() {
    let s = Sets::new().set("line=true").def("X=[0,2,5]").def("Y=[1,-1,4]");
    // 3 点を通る 2 次式。x = 1 の値は 8/15·1·… の手計算で −13/15 − …（下は差分商から）
    let through = |x: f64| 1.0 - x + (8.0 / 15.0) * x * (x - 2.0);
    let term = "((x-X_(j))/(X_(i)-X_(j)))";
    for l in [
        format!("@sum(i,1,3) Y_(i) @prodset(j; 1<=j<=3,j≠i) {term}"),
        format!("@sum(i,1,3) Y_(i) @prodset(j; j≠i) {term}"),
        format!("@sumset(i; i∈⦃1,2,3⦄) Y_(i) @prodset(j; i≠j) {term}"),
    ] {
        let s = s.clone().def(&format!("L(x)={l}"));
        for x in [0.0, 1.0, 2.0, 5.0, -3.0] {
            close(&numbers(&s, &format!("L({x})")), &[through(x)], 1e-12, &l);
        }
    }
    let s = s.def(&format!("{{ell}}_(i)(x)=@prodset(j; 1<=j<=3,j≠i) {term}")).def("P(x)=@sum(i,1,3) Y_(i) {ell}_(i)(x)");
    close(&numbers(&s, "P(1)"), &[through(1.0)], 1e-12, "ℓ_i");
    // 1·(2+3) + 2·(1+3) + 3·(1+2)
    close(&numbers(&s, "@sum(i,1,3) @sumset(j; j≠i) i*j"), &[22.0], 0.0, "i ≠ j");
    // i² の i は虚数単位のまま
    close(&numbers(&s, "@sum(k,1,3) (k+i^(2))"), &[3.0], 0.0, "i²");
}

/// 値がベクトルの関数の成分 γ_1(t)・γ_2′(t) と、2 変数の関数の勾配 ∇E(x, y) = (0, 0)
#[test]
fn components_and_planar_gradients() {
    let s = Sets::new().set("line=true").def("{gamma}(t)=2(cos(t),sin(t))+(1,0)").def("E(x,y)=(x-y-1)^(2)+(x+y-5)^(2)");
    close(&numbers(&s, "{gamma}_1(0)"), &[3.0], 0.0, "γ₁(0)");
    close(&numbers(&s, "{gamma}_2'(0)"), &[2.0], 1e-15, "γ₂′(0)");
    // 半径 2 の円の面積
    close(&numbers(&s, "@int(t,0,2 pi)({gamma}_1(t) {gamma}_2'(t))"), &[4.0 * std::f64::consts::PI], 1e-12, "∮x dy");
    for zero in ["(0,0)", "0", "⟦0;0⟧"] {
        assert!(s.read(&format!("@grad E(x,y)={zero}")).is_ok(), "{zero}");
    }
    assert!(s.read("@grad (x^2+y^2+z^2)=(0,0)").is_err());
}

/// 最小二乗法を定義のとおりに: 全体の上の 2 次式の最小と、最小を取る点
#[test]
fn least_squares_by_definition() {
    // 点 (0,1), (1,2), (3,2) に y = ax + b。正規方程式 10a + 4b = 8, 4a + 3b = 5 から a = 2/7, b = 9/7。残りの 2 乗和は 2/7
    let s = Sets::new().set("line=true").def("X=[0,1,3]").def("Y=[1,2,2]").def("E(a,b)=@sum(k,1,3) (Y_(k)-a X_(k)-b)^(2)").def("A=⟦0,1;1,1;3,1⟧").def("c=⟦1;2;2⟧");
    for row in ["{argmin}_(a,b∈ℝ)E(a,b)", "{argmin}_((a,b)∈ℝ×ℝ)E(a,b)", "{argmin}_(v∈ℝ×ℝ)@norm(A v-c)", "{argmin}_(v∈ℝ×ℝ)@norm(A v-c)^(2)"] {
        let kind = s.read(row).unwrap();
        assert!(kind.contains("(2/7, 9/7)") && !kind.contains("近似"), "{row}: {kind}");
    }
    close(&numbers(&s, "@min(a,b; (a,b)∈ℝ×ℝ) E(a,b)"), &[2.0 / 7.0], 1e-14, "min E");
    close(&numbers(&s, "@min(v; v∈ℝ×ℝ) @norm(A v-c)"), &[(2.0f64 / 7.0).sqrt()], 1e-14, "min ‖Av − c‖");
    // 取る点が直線・無い・2 次式でない
    assert!(s.read("{argmin}_((a,b)∈ℝ×ℝ)(a+b-1)^(2)").unwrap().contains("1 つに決まらない"));
    assert!(s.read("{argmin}_((a,b)∈ℝ×ℝ)(a^2-b^2)").unwrap().contains("いくらでも小さく"));
    assert!(s.read("{argmax}_((a,b)∈ℝ×ℝ)(a^2+b^2)").unwrap().contains("いくらでも大きく"));
    let kind = s.read("{argmax}_((a,b)∈⦃(x,y)∣x^(2)+y^(2)<=1⦄)(a+b)").unwrap();
    assert!(kind.contains("0.7071") && kind.contains("数値の近似"), "{kind}");
}

/// 回数が文字の導関数 f^{(k)}(a)（文書 33 の TS6）。前は f(a) の k 乗と読んで、テイラー多項式の定義が黙って違う値だった
#[test]
fn derivatives_of_a_lettered_order() {
    let s = Sets::new().set("line=true").def("f(x)=sin x").def("g(x)=e^(x)").def("p(s)=s^(3)");
    let e = std::f64::consts::E;
    for (row, want) in [
        // sin の導関数の 0 での値は 0, 1, 0, −1, 0, 1
        ("@sum(k,0,5) ((f^((k))(0))/(k!))", 1.0 - 1.0 / 6.0 + 1.0 / 120.0),
        ("@sum(j,1,3) f^((j))(0)", 0.0),
        ("@sum(k,1,3) f^((k))(0) k", -2.0),
        ("@sum(n,0,1) f^((2n+1))(0) 3^(n)", -2.0),
        ("@sum(k,0,3) ((g^((k))(1))/(k!)) (2-1)^(k)", e * (1.0 + 1.0 + 0.5 + 1.0 / 6.0)),
        ("@sum(k,0,3) p^((k))(2)", 8.0 + 12.0 + 12.0 + 6.0),
        ("@sum(k,1,2) p^((k))(k)", 3.0 + 12.0),
    ] {
        close(&numbers(&s, row), &[want], 1e-13, row);
    }
    let t = s.clone().def("T(x)=@sum(k,0,5) ((f^((k))(0))/(k!)) x^(k)").slider("m", 3.0);
    close(&numbers(&t, "T(1)"), &[1.0 - 1.0 / 6.0 + 1.0 / 120.0], 1e-14, "T(1)");
    close(&numbers(&t, "f^((m))(0)"), &[-1.0], 0.0, "スライダーの回数");
    // 括弧 1 重は、今までどおり累乗。数の回数も同じ
    close(&numbers(&t, "p^(m)(2)"), &[512.0], 0.0, "累乗");
    close(&numbers(&t, "p^((2))(2)"), &[12.0], 0.0, "2 階");
    // 0 以上の整数でない回数・決まらない回数は、値を出さない
    for row in ["f^((m/2))(0)", "f^((-m))(0)", "f^((q))(0)"] {
        assert!(t.read(row).is_err(), "{row}: {:?}", t.read(row));
    }
}

/// 経験分布の条件の最小・下限（文書 33 の TS6）。前は、跳ぶ所を見落として 2 の代わりに 3 と答えた
#[test]
fn levels_of_the_empirical_distribution() {
    let s = Sets::new().set("line=true").def("L=[1,2,4,7]").def("M=[5,-1,5]").def("F(t)={ecdf}(L,t)");
    for (row, want) in [
        ("min ⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=((1)/(2)))⦄", 2.0),
        ("min ⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=0.6)⦄", 4.0),
        ("min ⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=0.75)⦄", 4.0),
        ("min ⦃s∣(s∈ℝ)∧(F(s)>=0.8)⦄", 7.0),
        ("min ⦃t∣(t∈ℝ)∧({ecdf}(M,t)>=0.5)⦄", 5.0),
        ("min ⦃t∣(t∈ℝ)∧({ecdf}(M,t)>=((1)/(3)))⦄", -1.0),
    ] {
        let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(kind.contains(&format!("min S = {}", if want < 0.0 { "−1".into() } else { want.to_string() })), "{row}: {kind}");
    }
    // 取らない下限・空の条件
    let kind = s.read("@infof(⦃t∣(t∈ℝ)∧({ecdf}(L,t)>1/2)⦄)").unwrap();
    assert!(kind.contains("inf S = 4"), "{kind}");
    s.member("⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=((1)/(2)))⦄", &[2.0, 3.0, 7.5], &[1.0, 1.999, -4.0]);
}

/// 点の漸化式・行列のべきの和と極限
#[test]
fn orbits_and_series_of_matrices() {
    let s = Sets::new().set("line=true").def("A=⟦0.5,0.1;0.2,0.3⟧").def("P=⟦0.9,0.5;0.1,0.5⟧").def("R=⟦0,-1;1,0⟧");
    close(&numbers(&s, "@sum(k,1,3) (k,k^2)"), &[6.0, 14.0], 0.0, "Σ (k, k²)");
    // (I − A)⁻¹ の 1 列目は (0.7, 0.2)/0.33
    close(&numbers(&s, "@sum(n,0,∞) A^(n) ⟦1;0⟧"), &[70.0 / 33.0, 20.0 / 33.0], 1e-14, "Σ Aⁿ");
    close(&numbers(&s, "@lim(n,∞) P^(n) ⟦1;0⟧"), &[5.0 / 6.0, 1.0 / 6.0], 1e-13, "lim Pⁿ");
    close(&numbers(&s, "@sum(n,0,∞) (1/n!) R^(n) ⟦1;0⟧"), &[1f64.cos(), 1f64.sin()], 1e-14, "e^R");
    close(&numbers(&s, "@sum(n,1,∞) (1/2^(n),1/3^(n))"), &[1.0, 0.5], 1e-14, "成分ごと");
    assert!(s.read("@lim(n,∞) R^(n)").unwrap_err().contains("収束しない"));
    // 90 度の回転の軌道 (1,0), (0,1), (−1,0), (0,−1), …
    let orbit = s.clone().def("p_0=(1,0)").def("p_(n+1)=R p_(n)");
    close(&numbers(&orbit, "p_(4001)"), &[0.0, 1.0], 0.0, "p₄₀₀₁");
    let kind = orbit.read("p_(n+1)=R p_(n)").unwrap();
    assert!(kind.contains("数列の軌道（平面の点。番号 0〜100）"), "{kind}");
}

/// 番号が数列の項の番号の ∀・min を、番号ごとに開く（マンデルブロ集合の定義）
#[test]
fn escape_sets_by_definition() {
    let c = Sets::new().set("line=true").slider("z0", 0.0).def("z_(n+1)=z_(n)^(2)+c");
    // −1 は 0 と −1 をくり返し、−2 は 2 に止まる。0.3 は 12 回目に 2 を超える
    c.member("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))<=2)⦄", &["(0,0)", "(-1,0)", "(-2,0)", "(0,1)"], &["(1,0)", "(0.3,0)", "(0.5,0.6)"]);
    let s = Sets::new().set("line=true").slider("z0", 0.0).def("z_(n+1)=z_(n)^(2)+x+i*y").def("N(x,y)=min ⦃n∣(n∈ℕ)∧(abs(z_(n))>2)⦄");
    // 隠れた座標にも引数が入る: c = 1 は 1, 2, 5
    close(&numbers(&s, "N(1,0)"), &[3.0], 0.0, "N(1,0)");
    close(&numbers(&s, "N(0,3)"), &[1.0], 0.0, "N(0,3)");
}

/// 曲線の集合の長さは ∫‖γ′‖。同じ所を 2 回通る書き方でも 1 回だけ数える
#[test]
fn length_of_curve_sets() {
    let s = Sets::new().set("line=true").def("C=⦃(t,t^(3/2))∣0<=t<=4⦄");
    let tau = 2.0 * std::f64::consts::PI;
    for (set, want) in [
        ("C", 8.0 / 27.0 * (10f64.powf(1.5) - 1.0)),
        ("⦃(cos t,sin t)∣0<=t<2 pi⦄", tau),
        ("⦃(cos t,sin t,t)∣0<=t<=2 pi⦄", tau * 2f64.sqrt()),
        ("⦃(x,y)∣y=x^(2),0<=x<=1⦄", 5f64.sqrt() / 2.0 + 2f64.asinh() / 4.0),
    ] {
        close(&numbers(&s, &format!("{{length}}({set})")), &[want], 1e-11, set);
    }
    // 2 周する書き方でも、集合の長さは 1 周分（道の長さ 4π は説明に）
    let twice = "{length}(⦃(cos t,sin t)∣0<=t<=4 pi⦄)";
    close(&numbers(&s, twice), &[tau], 1e-9, twice);
    assert!(s.read(twice).unwrap().contains("どの点も 2 回ずつ"));
}

/// 区分求積と、自然数の上の上限
#[test]
fn riemann_sums_and_suprema_over_the_naturals() {
    let s = Sets::new().set("line=true");
    for (row, want) in [
        ("@lim(n,∞) @sum(k,1,n) sqrt(k/n)/n", 2.0 / 3.0),
        ("@lim(n,∞) @sum(k,1,n) 1/sqrt(n k)", 2.0),
        ("@choicesup(n∈ℕ) (1+1/n)^(n)", std::f64::consts::E),
        ("@choicesup(n∈ℕ) n/(n+1)", 1.0),
        ("@choiceinf(n∈ℕ) 1/n", 0.0),
        ("@choicemax(n∈ℕ) n^(2)/2^(n)", 9.0 / 8.0),
        ("@choicesup(n∈ℕ) @sum(k,1,n) 1/k^(2)", std::f64::consts::PI.powi(2) / 6.0),
    ] {
        close(&numbers(&s, row), &[want], 1e-9, row);
    }
    // 発散する和を、加速で値にしない
    for row in ["1*@lim(n,∞) @sum(k,2,n) 1/(k ln(k))", "@choicemin(n∈ℕ) 1/n"] {
        assert!(s.read(row).is_err(), "{row}");
    }
}

/// fⁿ(x) を累乗と読んだことを、行の下に残す（力学系の教科書では n 回の合成）
#[test]
fn powers_of_a_call_say_how_they_were_read() {
    let s = Sets::new().set("line=true").def("f(x)=x^(2)-2");
    close(&numbers(&s, "f^(3)(1)"), &[-1.0], 0.0, "f(1)³");
    let note = s.mesh("f^(3)(1)").ellipsis_reading();
    assert!(note.contains("累乗") && note.contains(r"\circ 3"), "{note}");
    assert!(!s.mesh("sin^(2)(1)").ellipsis_reading().contains("累乗"));
}

fn truth(s: &Sets, rows: &[(&str, &str)]) {
    for (row, want) in rows {
        let kind = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
        assert!(kind.contains(want), "{row}: {kind}（{want} のはず）");
    }
}

/// 自分で書いた内積・長さを、別の関数・集合の中で使い直す（文書 33 の TI11）
#[test]
fn definitions_by_components_are_reused() {
    let s = Sets::new().set("line=true").def("q(a,b)=@sum(k,1,2) a_(k)b_(k)").def("N(w)=sqrt(q(w,w))").def("p(a,b)=(q(a,b)/q(b,b)) b").def("u=(3,4)").def("w=(5,12)").def("m=⟦6;8⟧");
    for (row, want) in [("q((1,2),(3,-1))", 1.0), ("N((3,4))", 5.0), ("N(u)", 5.0), ("N(w)", 13.0), ("N(m)", 10.0), ("q(u,(1,0))+N(u)", 8.0)] {
        close(&numbers(&s, row), &[want], 1e-15, row);
    }
    close(&numbers(&s, "p((1,2),(3,4))"), &[33.0 / 25.0, 44.0 / 25.0], 1e-15, "正射影");
    // 座標を渡せば図形に。書き換えた文が、定義の行に見えない
    assert_eq!(s.read("q((x,y),(1,1))=1").unwrap(), "陰関数");
    let t = Sets::new().set("line=true").def("T(f,x)=f(f(x))+1").def("g(x)=x^(2)");
    assert_eq!(t.read("T(g,x)=3").unwrap(), "陰関数");
}

/// ベクトルを動かす文: 固有値・核・解の有無・内積の不等式を、定義のとおりに
#[test]
fn statements_about_vectors() {
    let plane = "[-∞,∞]×[-∞,∞]";
    let s = Sets::new().set("line=true").def("A=⟦2,1;1,2⟧").def("J=⟦0,1;-1,0⟧").def("D=⟦1,2;2,4⟧").def("b=(1,1)");
    let rows: Vec<(String, &str)> = [
        ("@exists(v∈P) v≠0∧Av=3v", "（真）"),
        ("@exists(v∈P) v≠0∧Av=4v", "（偽）"),
        ("@exists(v∈P) Av=b", "（真）"),
        ("@exists(v∈P) Dv=b", "（偽）"),
        ("@exists(v∈P) v≠0∧Dv=0", "（真）"),
        ("@forall(v∈P) v*(Jv)=0", "（真）"),
        ("@forall(v∈P) @norm(Jv)=@norm(v)", "（真）"),
        ("@forall(u∈P) @forall(v∈P) abs(u*v)<=@norm(u)@norm(v)", "（真）"),
    ]
    .iter()
    .map(|(r, w)| (r.replace('P', plane), *w))
    .collect();
    truth(&s, &rows.iter().map(|(r, w)| (r.as_str(), *w)).collect::<Vec<_>>());
    // 固有値の全体 {1, 3}
    let s = s.def(&format!("S=⦃l∣(l∈ℝ)∧(@exists(v∈{plane}) v≠0∧Av=lv)⦄"));
    assert!(s.read("@maxof(S)").unwrap().contains("max S = 3"));
    assert!(s.read("@minof(S)").unwrap().contains("min S = 1"));
}

/// もう決めた集合の A = ∅ は、定義のやり直しでなく主張
#[test]
fn empty_set_claims() {
    let s = Sets::new().set("line=true").def("A=⦃x∣x^(2)<0⦄").def("B=⦃x∣x^(2)<2⦄").def("C=⦃(x,y)∣x^(2)+y^(2)<=0⦄");
    truth(&s, &[("A=∅", "（真）"), ("B=∅", "（偽）"), ("C=∅", "（偽）"), ("A≠∅", "（偽）"), ("C≠∅", "（真）。例: (0, 0)"), ("E=∅", "E の定義")]);
    // 画面は、∅ だけの行には新しい行の印を付けずに送る（印は、もとの A の行の分だけ）
    for view in ["", "@A line=true\n@B line=true", "line=true\n@A line=true"] {
        let s = Sets::new().set(view).def("A= ⦃x∣x^(2)<0⦄").def("B= ⦃x∣x^(2)<2⦄");
        truth(&s, &[("A=∅", "（真）"), ("B=∅", "（偽）")]);
        // 画面は、調べる行そのものも最後の定義として渡す
        for (row, want) in [("A=∅", "（真）"), ("B=∅", "（偽）")] {
            truth(&s.clone().def(row), &[(row, want)]);
        }
    }
}

/// 丸めた小数を正確な値と取り違えない。前は、どれも「偽」と答えた
#[test]
fn rounded_numbers_do_not_refute_statements() {
    let s = Sets::new().set("line=true");
    truth(
        &s,
        &[
            ("@forall(n∈⦃3⦄) @sum(k,1,n) 1/k=11/6", "（真）"),
            ("@forall(n∈⦃3⦄) @sum(k,1,n) 1/k=11/6+1/10^(9)", "（偽）"),
            ("@forall(n∈⦃1,2,3,4,5⦄) @sum(k,1,n) 1/(k(k+1))=n/(n+1)", "（真）"),
            ("@forall(t∈⦃2⦄) @norm((t,t))^(2)=8", "（真）"),
            ("@forall(x∈⦃0.1⦄) (x,0)*(3,0)=0.3", "（真）"),
        ],
    );
    // 数値で求めた積分・極限・無限和は、正確な値でない: 偽と言わない
    for row in ["@forall(x∈⦃1⦄) @int(t,0,x) t^(2)=1/3", "@exists(x∈ℝ) x=@lim(n,∞) (1+1/n)^(n)∧x=e", "@forall(x∈⦃1⦄) @sum(k,1,∞) x/k^(2)=pi^(2)/6", "@forall(x∈⦃1⦄) @sum(k,0,∞) x/2^(k)=2"] {
        assert!(!s.read(row).unwrap().contains("（偽）"), "{row}");
    }
}

/// 三角関数・指数関数の恒等式
#[test]
fn identities_are_decided() {
    truth(
        &Sets::new().set("line=true"),
        &[
            ("@forall(t∈ℝ) (cos t)^(2)+(sin t)^(2)=1", "（真）"),
            ("@forall(a∈ℝ) @forall(b∈ℝ) sin(a+b)=sin(a)cos(b)+cos(a)sin(b)", "（真）"),
            ("@forall(a∈ℝ) @forall(b∈ℝ) sin(a+b)=sin(a)cos(b)-cos(a)sin(b)", "（偽）"),
            ("@forall(a∈ℝ) @forall(b∈ℝ) sin(a)+sin(b)=2 sin((a+b)/2)cos((a-b)/2)", "（真）"),
            ("@forall(t∈ℝ) (sin(t/2))^(2)=(1-cos t)/2", "（真）"),
            ("@forall(t∈ℝ) sin(t+pi/3)=sin(t)/2+sqrt(3)/2 cos(t)", "（真）"),
            ("@forall(t∈ℝ) sin(t+pi/3)=sin(t)/2+sqrt(2)/2 cos(t)", "（偽）"),
            ("@forall(t∈ℝ) cos(pi/2-t)=sin(t)", "（真）"),
            ("@forall(t∈ℝ) cos(t+pi)=cos(t)", "（偽）"),
            ("@forall(t∈ℝ) (cosh t)^(2)-(sinh t)^(2)=1", "（真）"),
            ("@forall(t∈ℝ) @norm((cos t,sin t))=1", "（真）"),
            ("@forall(t∈ℝ) ⟦cos t,-sin t;sin t,cos t⟧^(T)⟦cos t,-sin t;sin t,cos t⟧=⟦1,0;0,1⟧", "（真）"),
        ],
    );
}

/// 階乗・二項係数・最大公約数は、整数のまま比べる。前は $3!=6$ の文を「偽」と答えた
#[test]
fn factorials_in_statements_are_exact() {
    let s = Sets::new().set("line=true");
    truth(
        &s,
        &[
            ("@forall(n∈⦃3⦄) n!=6", "（真）"),
            ("@forall(n∈⦃3⦄) n!=7", "（偽）"),
            ("@forall(n∈⦃20⦄) n!=2432902008176640000", "（真）"),
            ("@forall(n∈⦃10⦄) nCr(n,3)=120", "（真）"),
            ("@forall(n∈⦃12⦄) gcd(n,18)=6", "（真）"),
            ("@forall(n∈⦃3⦄) zeta(n)<1.3", "（真）"),
        ],
    );
    // 小数でしか分からない値では、等しいとも等しくないとも言わない
    let got = s.read("@forall(n∈⦃3⦄) zeta(n)=1.2020569031595942").unwrap();
    assert!(got.contains("決められません"), "{got}");
}

/// ∀・∃ で動かす点を、成分で書いた自作の関数に渡す
#[test]
fn quantified_points_go_through_definitions() {
    let plane = "∈[-∞,∞]×[-∞,∞])";
    let two = format!("@forall(p{plane} @forall(q{plane}");
    let three = format!("{two} @forall(r{plane}");
    let rows = [format!("{two} d(p,q)=d(q,p)"), format!("{three} d(p,r)<=d(p,q)+d(q,r)"), format!("@forall(p{plane} d(p,p)=0")];
    for d in ["d(p,q)=sqrt((p_1-q_1)^(2)+(p_2-q_2)^(2))", "d(p,q)=max(abs(p_1-q_1),abs(p_2-q_2))", "d(p,q)=abs(p_1-q_1)+abs(p_2-q_2)"] {
        let s = Sets::new().set("line=true").def(d);
        truth(&s, &rows.iter().map(|r| (r.as_str(), "（真）")).collect::<Vec<_>>());
    }
    let s = Sets::new().set("line=true").def("d(p,q)=(p_1-q_1)^(2)+(p_2-q_2)^(2)");
    truth(&s, &[(&rows[0], "（真）"), (&rows[1], "（偽）")]);
    // 長さから距離を作る
    let s = Sets::new().set("line=true").def("N(v)=sqrt(v_1^(2)+v_2^(2))").def("d(p,q)=N(p-q)");
    truth(&s, &[(&rows[1], "（真）"), ("d((1,2),(4,6))=5", "（真）")]);
}

/// 上限・下限・最大・最小の等式
#[test]
fn values_of_extrema_are_compared() {
    let s = Sets::new().set("line=true").def("B=⦃x∣x∈([0,4])⦄");
    truth(
        &s,
        &[
            ("@supof(B)=4", "（真）"),
            ("@supof(B)=5", "（偽）"),
            ("@supof(⦃1,2,3⦄)=3", "（真）"),
            ("6=max ⦃d∣(d∈ℕ)∧(d∣12∧d∣18)⦄", "（真）"),
            ("gcd(12,18)=max ⦃d∣(d∈ℕ)∧(d∣12∧d∣18)⦄", "（真）"),
            ("max ⦃x∣(x∈ℝ)∧(x^(2)<=2)⦄=sqrt(2)", "（真）"),
            ("max ⦃x∣(x∈ℝ)∧(x^(2)<=2)⦄=1.414", "（偽）"),
            ("@infof(⦃((1)/(n))∣n∈ℕ⦄)=0", "（真）"),
            ("@infof(⦃((1)/(n))∣n∈ℕ⦄)<@supof(⦃((1)/(n))∣n∈ℕ⦄)", "（真）"),
        ],
    );
}

/// 割り切る数は、約数だけを調べる
#[test]
fn divisors_are_listed() {
    truth(
        &Sets::new().set("line=true"),
        &[
            ("@forall(d∈ℕ) (d∣7⇒d=1∨d=7)", "（真）"),
            ("@forall(d∈ℕ) (d∣6⇒d=1∨d=6)", "（偽）"),
            ("@forall(d∈ℕ) ((@exists(k∈ℕ) 7=dk)⇒(d=1∨d=7))", "（真）"),
            ("@forall(d∈ℤ) ((@exists(k∈ℤ) 7=dk)⇒(d=1∨d=7))", "（偽）"),
            ("@exists(d∈ℕ) (d∣91∧1<d∧d<91)", "（真）"),
        ],
    );
}

/// 番号の入った和・積・漸化式は、帰納法で
#[test]
fn induction_over_the_naturals() {
    let s = Sets::new().set("line=true").def("S(n)=@sum(k,1,n) k");
    truth(
        &s,
        &[
            ("@forall(n∈ℕ) @sum(k,1,n) k=((n(n+1))/(2))", "（真）"),
            ("@forall(n∈ℕ) S(n)=((n(n+1))/(2))", "（真）"),
            ("@forall(n∈ℕ) @sum(k,1,n) k=((n(n+2))/(2))", "（偽）"),
            // 5 番目までは合う
            ("@forall(n∈ℕ) @sum(k,1,n) k=((n(n+1))/(2))+(n-1)(n-2)(n-3)(n-4)(n-5)", "（偽）"),
            ("@forall(n∈ℕ) @sum(k,1,n) 1/(k(k+1))=n/(n+1)", "（真）"),
            ("@forall(n∈ℕ) @sum(k,0,n) 2^(k)=2^(n+1)-1", "（真）"),
            ("@forall(n∈ℕ) @sum(k,1,n) k*k!=(n+1)!-1", "（真）"),
            ("@forall(n∈ℕ) @prod(k,1,n) (1+1/k)=n+1", "（真）"),
            ("@forall(r∈ℝ) @forall(n∈ℕ) (1-r)@sum(k,0,n) r^(k)=1-r^(n+1)", "（真）"),
        ],
    );
    let s = Sets::new().set("line=true").def("a_(n+1)=2a_(n)+1").slider("a1", 1.0);
    truth(&s, &[("@forall(n∈ℕ) a_(n)=2^(n)-1", "（真）"), ("@forall(n∈ℕ) a_(n)=2^(n)+1", "（偽）")]);
    let s = Sets::new().set("line=true").def("F_(n+2)=F_(n+1)+F_(n)").slider("F1", 1.0).slider("F2", 1.0);
    truth(&s, &[("@forall(n∈ℕ) @sum(k,1,n) F_(k)=F_(n+2)-1", "（真）"), ("@forall(n∈ℕ) @sum(k,1,n) F_(k)^(2)=F_(n)F_(n+1)", "（真）")]);
    // 途中の項を別に決めた数列には、規則どおりの式は成り立たない
    let s = Sets::new().set("line=true").def("a_(n+1)=2a_(n)+1").slider("a1", 1.0).slider("a3", 5.0);
    assert!(!s.read("@forall(n∈ℕ) a_(n)=2^(n)-1").unwrap().contains("（真）"));
}

/// 文の中の積分は、原始関数が分かれば正確に
#[test]
fn integrals_inside_statements() {
    truth(
        &Sets::new().set("line=true").def("F(x)=@int(t,0,x)(t^(2))"),
        &[
            ("@forall(x∈ℝ) @int(t,0,x)(t^(2))=((x^(3))/(3))", "（真）"),
            ("@forall(x∈ℝ) F(x)=((x^(3))/(3))", "（真）"),
            ("@forall(x∈ℝ) @int(t,0,x)(t^(2))=((x^(3))/(2))", "（偽）"),
            ("@forall(x∈ℝ) @int(t,0,x)(cos(2t))=sin(2x)/2", "（真）"),
            ("@forall(a∈ℝ) @forall(b∈ℝ) @int(t,a,b)(2t)=b^(2)-a^(2)", "（真）"),
            ("@forall(a∈ℝ) @int(t,0,1)(a t)=a/2", "（真）"),
        ],
    );
}

/// 番号が下付きの関数 $p_k(n,q)$
#[test]
fn indexed_functions_of_letters_like_n() {
    let s = Sets::new().set("line=true").def("p_(k)(n,q)=nCr(n,k)q^(k)(1-q)^(n-k)");
    close(&numbers(&s, "@sum(k,0,4) p_(k)(4,1/3)"), &[1.0], 1e-12, "全部の確率の和");
    close(&numbers(&s, "p_(2)(4,1/2)"), &[0.375], 1e-12, "真ん中");
}

/// 分岐図を定義だけで書く: 座標の入った漸化式の項を、番号の大きい所まで（文書 33 の TI10）。値は同じ漸化式を直に進めたもの
#[test]
fn bifurcation_by_definition() {
    let logistic = Sets::new().set("line=true").def("a_(n+1)=xa_(n)(1-a_(n))").slider("a1", 0.5);
    let square = Sets::new().set("line=true").def("a_(n+1)=a_(n)^(2)+x").slider("a0", 0.0);
    let check = |s: &Sets, row: &str, first: usize, start: f64, last: usize, step: fn(f64, f64) -> f64, calm: std::ops::Range<f64>| {
        assert!(s.read(row).unwrap().contains("番号ごとの点"), "{row}: {:?}", s.read(row));
        let points: Vec<_> = s.shape(row).points.into_iter().filter(|p| calm.contains(&p[0])).collect();
        assert!(points.len() > 200, "{row}: {} 個", points.len());
        for p in points {
            let mut a = start;
            let mut near = f64::INFINITY;
            for n in first..=last {
                if n + 5 > last {
                    near = near.min((a - p[1]).abs());
                }
                a = step(p[0], a);
            }
            assert!(near < 1e-4, "{row}: {p:?} の値は {near} 違う");
        }
    };
    // カオスになる手前（x < 3.5、-1.3 < x）で比べる
    for row in ["⦃(x,a_(n))∣x∈[0,4], n∈ℕ, 100<=n<=104⦄", "⦃(x,a_(n))∣x∈[0,4], n∈⦃100,101,102,103,104⦄⦄", "B= ⦃(x,a_(n))∣x∈[0,4], n∈⦃100,101,102,103,104⦄⦄"] {
        check(&logistic, row, 1, 0.5, 104, |x, a| x * a * (1.0 - a), 0.01..3.5);
    }
    check(&square, "⦃(x,a_(n))∣x∈[-2,0.2], n∈ℕ, 60<=n<=64⦄", 0, 0.0, 64, |x, a| a * a + x, -1.3..0.2);
    assert!(logistic.read("B= ⦃(x,a_(n))∣x∈[0,4], n∈⦃100,101,102⦄⦄").unwrap().contains("B の定義"));
    // 番号が小さい・前の項の 1 次式なら、番号ごとの曲線のまま
    assert!(logistic.read("⦃(x,a_(n))∣x∈[0,4], n∈⦃1,2,3⦄⦄").unwrap().contains("曲線の族（3 本）"));
    assert!(logistic.read("B= ⦃(x,a_(n))∣x∈[0,4], n∈⦃1,2,3⦄⦄").unwrap().contains("曲線の族（3 本）"));
    // 2D は、点を足し合わせる濃さの図（見えている範囲だけを細かく）。⚙ で 1 個ずつの点にもできる
    let layer = |s: &Sets, row: &str| match s.plot(row) {
        Ok(graph_core::equation::Plot::Scene(scene)) => scene.points[0].clone(),
        other => panic!("{row}: {:?}", other.err()),
    };
    let row = "⦃(x,a_(n))∣x∈[0,4], n∈ℕ, 101<=n<=200⦄";
    let gap = |s: &Sets| layer(s, row).density.expect("濃さの図").gap;
    let (wide, near) = (gap(&logistic.clone().half(5.0)), gap(&logistic.clone().half(1.0)));
    assert!(wide[0] > 0.0 && wide[1] == 0.0 && (near[0] * 4.0 / wide[0] - 1.0).abs() < 1e-9, "{wide:?} {near:?}");
    for s in [logistic.clone().set("dots=true"), logistic.clone().solid()] {
        assert!(layer(&s, row).density.is_none());
    }
    // 命令でも同じ図
    let command = Sets::new().def("F(x,r)=r*x*(1-x)");
    assert!(layer(&command, "@bifurcation(F,0.2,2.8,4)").density.is_some());
    // 画面は、命令の名前の後に空白を入れて送る
    assert!(layer(&command, "@bifurcation (F,0.2,2.8,4)").density.is_some());
    let power = Sets::new().set("line=true").def("a_(n+1)=xa_(n)").slider("a1", 1.0);
    assert!(power.read("⦃(x,a_(n))∣x∈[0,1], n∈ℕ, 1<=n<=40⦄").unwrap().contains("曲線の族（40 本）"));
}

/// カオスの帯の濃い筋は、山 1/2 を何回か写した曲線。拡大すると、深い（細かい）筋が見える。終わりの無い番号は、拡大で減った分の項を足す
#[test]
fn bifurcation_ridges_follow_the_zoom() {
    // 画面の真ん中（原点）を、カオスの所 r = 3.8・a = 1/2 に合わせる
    let s = Sets::new().set("line=true").def("a_(n+1)=(x+3.8)a_(n)(1-a_(n))").slider("a1", 0.3);
    let scene = |s: &Sets, row: &str| match s.plot(row) {
        Ok(graph_core::equation::Plot::Scene(scene)) => scene,
        other => panic!("{row}: {:?}", other.err()),
    };
    let ended = "⦃(x,a_(n)-1/2)∣x∈[-0.3,0.2], n∈ℕ, 200<=n<=399⦄";
    let endless = "⦃(x,a_(n)-1/2)∣x∈[-0.3,0.2], n∈ℕ, n>=200⦄";
    // 線の点は、山を何回か写した曲線か、落ち着いた枝の上。いちばん浅い曲線の回数と、枝の点の数を返す
    let shallowest = |scene: &graph_core::scene::Scene| {
        let line = &scene.lines[0];
        assert!(line.density.is_some() && line.values.len() * 3 == line.points.len());
        let (mut least, mut branch, mut ridge) = (99, 0, 0);
        for p in line.points.chunks(3).filter(|p| p[0].is_finite()) {
            let f = |a: f64| (p[0] + 3.8) * a * (1.0 - a);
            let mut a = 0.5;
            let found = (1..=64).find(|_| {
                a = f(a);
                (a - 0.5 - p[1]).abs() < 1e-9
            });
            if let Some(k) = found {
                ridge += 1;
                least = least.min(k);
            } else {
                let mut a = 0.3;
                (0..4000).for_each(|_| a = f(a));
                let off = (0..64).map(|_| { a = f(a); (a - 0.5 - p[1]).abs() }).fold(f64::INFINITY, f64::min);
                assert!(off < 5e-3, "{p:?} は枝から {off} 離れている");
                branch += 1;
            }
        }
        assert!(ridge > 30, "{ridge} 点");
        (least, branch)
    };
    let (wide, near) = (scene(&s.clone().half(0.4), ended), scene(&s.clone().half(0.002), ended));
    let (a, b) = (shallowest(&wide), shallowest(&near));
    // 拡大した所には、広い図では見分けられない、8 回写した曲線が見える
    assert!(a.0 <= 3 && a.1 > 100 && b.0 == 8, "広い {a:?}・拡大 {b:?}");
    assert!(scene(&s.clone().half(0.4).set("ridges=false"), ended).lines.is_empty());
    // 点の数
    let count = |half: f64, row: &str| scene(&s.clone().half(half), row).points[0].points.len();
    // 終わりの無い番号は、枝が分かれる所の、落ち着く途中の点を描かない（減るのはその近くの列だけ）
    let (all, kept) = (count(0.6, ended), count(0.6, endless));
    assert!(kept <= all && kept > all / 20 * 19, "{all} → {kept}");
    assert!(count(0.01, endless) > 5 * count(0.01, ended));
    assert!(s.read(endless).unwrap().contains("から先の"));
    // 枝が分かれる所（r = 1+√6、a = (r+1+√2)/(2r)）は、落ち着くのが遅いだけでカオスではないので、筋を引かない。線は枝だけ
    let split = Sets::new().set("line=true").def("a_(n+1)=(x+3.4495)a_(n)(1-a_(n))").slider("a1", 0.3).half(0.01);
    let line = &scene(&split, "⦃(x,a_(n)-0.8499)∣x∈[-0.1,0.1], n∈ℕ, 200<=n<=399⦄").lines[0];
    let lights: Vec<f64> = line.points.chunks(3).zip(&line.values).filter(|(p, _)| p[0].is_finite()).map(|(_, v)| *v as f64).collect();
    assert!(lights.len() > 100 && lights.iter().all(|v| (v - 0.4).abs() < 1e-6), "{} 点", lights.len());
    // 分岐図でない集合の終わりの無い番号は、今までどおり
    assert!(!s.read("⦃(x,n*x)∣x∈[0,4], n∈ℕ, n>=3⦄").unwrap().contains("から先の"));
}

/// 名前の集合の冪は、同じ集合どうしの直積（新しい行の指数の前の空白が印。保存した行の要素ごとの 2 乗は変えない）
#[test]
fn powers_of_named_sets_are_products() {
    let s = Sets::new().set("line=true").def("A=(⦃1,2⦄)").def("I=⦃x∣x∈([0,1])⦄").def("M=⟦1,2;3,4⟧");
    s.same("A^( 2)", "⦃1,2⦄×⦃1,2⦄");
    s.same("A^( 2)", "A×A");
    s.same("I^( 2)", "[0,1]×[0,1]");
    s.same("A^(2)∩I^(2)", "⦃(1,1)⦄");
    assert_eq!(s.shape("A^( 2)").points.len(), 4);
    truth(&s, &[("(1,2)∈A^(2)", "（真）"), ("(1,3)∈A^(2)", "（偽）"), ("(0.5,2)∈I^(2)", "（偽）"), ("(1,2,1)∈A^(3)", "（真）"), ("A^( 2)=A×A", "（真）"), ("A^( 2)=⦃(1,1),(2,2)⦄", "（偽）")]);
    truth(&s.clone().def("E=(⦃3⦄)"), &[("A×E=E×A", "（偽）")]);
    close(&numbers(&s, "abs(A^( 2))"), &[4.0], 0.0, "要素の数");
    // 続けて名前を付ける
    let b = s.clone().def("B=A^( 2)");
    truth(&b, &[("(2,1)∈B", "（真）"), ("(2,3)∈B", "（偽）")]);
    // 直積に付けた名前（集合の記号の無い行）も、ほかの行で使える
    let q = s.clone().def("Q=[0,1]×[0,2]").def("P=A×Q").def("c=a×b").def("a=(1,2,3)").def("b=(0,1,0)");
    truth(&q, &[("(0.5,1.5)∈Q", "（真）"), ("(1.5,0.5)∈Q", "（偽）"), ("(2,0,1)∈P", "（真）"), ("(3,0,1)∈P", "（偽）")]);
    q.same("Q∩⦃(x,y)∣y<=1⦄", "[0,1]×[0,1]");
    // 行の順によらない・数の組どうしの × は外積のまま
    truth(&s.clone().def("P=A×Q").def("Q=[0,1]×[0,2]"), &[("(2,0,1)∈P", "（真）"), ("(3,0,1)∈P", "（偽）")]);
    close(&numbers(&Sets::new().def("c=(1,2)×(3,4)"), "c"), &[-2.0], 1e-15, "平面の外積");
    close(&numbers(&q, "c"), &[-3.0, 0.0, 1.0], 1e-15, "外積");
    // 行列の 2 乗は行列の積のまま
    truth(&s, &[("@det(M^( 2))=4", "（真）")]);
    // 印の無い（保存した）行は、要素ごとの 2 乗のまま
    assert_eq!(s.shape("A^(2)").xs(), vec![1.0, 4.0]);
}

/// 行の並び（␞ でつなぐ。最後が見る行）を読む。数だけの定義はスライダー
fn sheet_of(rows: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = rows.split('␞').collect();
    let row = parts.pop().unwrap_or_default().to_string();
    let s = parts.into_iter().fold(Sets::new().set("line=true"), |s, p| match p.split_once('=').and_then(|(n, v)| Some((n.trim().replace('_', ""), v.trim().parse::<f64>().ok()?))) {
        Some((n, v)) if n.chars().all(|c| c.is_ascii_alphanumeric()) => s.slider(&n, v),
        _ => s.def(p),
    });
    (s, row)
}

/// 描いた頂点の全部（計算エンジンの頂点と、機能の絵の線・点・面）
fn vertices(s: &Sets, row: &str) -> Vec<[f64; 2]> {
    let mut m = s.mesh(row);
    let mut out: Vec<[f64; 2]> = Vec::new();
    for v in [m.positions(), m.take_outline(), m.take_extra(), m.take_marks()] {
        out.extend(v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]));
    }
    if let Ok(graph_core::equation::Plot::Scene(scene)) = s.plot(row) {
        for layer in scene.lines.iter().chain(&scene.points).chain(&scene.fills) {
            out.extend(layer.points.chunks_exact(3).map(|p| [p[0], p[1]]));
        }
    }
    out
}

/// 対の 1 つの行が、答えのとおりか
fn agrees(rows: &str, by: &str, near: f64, want: &str, out: &str) -> Result<(), String> {
    let (s, row) = sheet_of(rows);
    let kind = s.read(&row)?;
    let points = |t: &str| -> Vec<[f64; 2]> { t.split_whitespace().map(|p| p.split_once(',').expect("答えの点")).map(|(x, y)| [x.parse().expect("数"), y.parse().expect("数")]).collect() };
    match by {
        "値" => {
            let want: Vec<f64> = want.split_whitespace().map(|v| v.parse().expect("答えの数")).collect();
            let mut got = numbers(&s, &row);
            // 1 点の集合・最小の行は、描いた点で答える
            if let (true, [p]) = (got.is_empty(), s.shape(&row).points.as_slice()) {
                got = p[..want.len().min(3)].to_vec();
            }
            // 描いた点の座標は 32 ビット
            let slack = if numbers(&s, &row).is_empty() { near.max(1e-6) } else { near };
            let ok = got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| (a - b).abs() <= slack * b.abs().max(1.0));
            if ok { Ok(()) } else { Err(format!("{got:?}（{kind}）")) }
        }
        "点" => {
            let all = vertices(&s, &row);
            let hit = |p: &[f64; 2]| all.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) <= near);
            if let Some(p) = points(want).iter().find(|p| !hit(p)) {
                return Err(format!("{p:?} を通らない（{kind}。頂点 {} 個）", all.len()));
            }
            points(out).iter().find(|p| hit(p)).map_or(Ok(()), |p| Err(format!("{p:?} を通る（{kind}）")))
        }
        "文" => {
            let text = format!("{kind} {}", s.shape(&row).kind);
            want.split_whitespace().find(|w| !text.contains(*w)).map_or(Ok(()), |w| Err(format!("「{w}」が無い: {text}")))
        }
        _ => Err(format!("比べ方 {by} が無い")),
    }
}

/// 独自の関数と、定義だけで書いた行の対（文書 33 の TS6）。表は web の `views/definitionPairs.ts`、文は `data/definition_pairs.txt`
/// （`definitionPairs.test.ts` が作る）。「定義を開く」（TS7）で書き替えた行も、ここで同じ答えかを見る。少し違う定義の行は、違う答えになること。
/// 1 つだけ見る: `PAIR=mid cargo nextest run --cargo-profile fasttest definition_pairs --no-capture`
#[test]
fn definition_pairs_agree() {
    let only = std::env::var("PAIR").ok();
    let table: Vec<Vec<&str>> = include_str!("data/definition_pairs.txt").lines().map(|l| l.split('\t').collect()).collect();
    assert!(table.len() >= 90, "例が {} 個しか無い", table.len());
    let rows: Vec<&Vec<&str>> = table.iter().filter(|r| only.as_deref().is_none_or(|n| n == r[0])).collect();
    let wrong = common::in_parallel(&rows, || (), |_, r| {
        let [name, by, state, near, want, out, short, long, other] = r[..] else { panic!("欄の数が違う: {r:?}") };
        let near: f64 = near.parse().expect("幅");
        let mut bad = Vec::new();
        if by == "図" {
            let shape = |rows: &str| {
                let (s, row) = sheet_of(rows);
                s.read(&row).map(|_| s.shape(&row))
            };
            match (shape(short), shape(long), shape(other)) {
                (Ok(a), Ok(b), c) => {
                    if a.is_empty() {
                        bad.push("短い行の図が空".to_string());
                    }
                    if let Some(what) = a.differs(&b) {
                        bad.push(format!("図の{what}が違う\n      {a:?}\n      {b:?}"));
                    }
                    if c.is_ok_and(|c| a.differs(&c).is_none()) {
                        bad.push("違う定義も同じ図".into());
                    }
                }
                (a, b, _) => bad.push(format!("誤り: {:?} {:?}", a.err(), b.err())),
            }
        } else {
            for (side, rows) in [("短い", short), ("定義", long)] {
                if let Err(e) = agrees(rows, by, near, want, out) {
                    bad.push(format!("{side}の行 {}: {e}", rows.replace('␞', " ; ")));
                }
            }
            if state == "通る" && agrees(other, by, near, want, out).is_ok() {
                bad.push(format!("違う定義も同じ答え: {other}"));
            }
        }
        let text = format!("{name}: {}", bad.join("\n    "));
        if state == "まだ" {
            println!("まだ: {text}");
            return None;
        }
        (!bad.is_empty()).then_some(text)
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "合わない対 {} 個:\n{}", wrong.len(), wrong.join("\n"));
}
