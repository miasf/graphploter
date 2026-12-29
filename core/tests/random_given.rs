//! 自分で決めた密度・確率の行 $f_{X,Y}(x,y)=x+y$・$p_X(k)=\frac k{10}$ で決まる乱数。答えは手計算（横に書いた）。
//! 行の文は、画面から届くもの（`latexToText` の出力）。正しい主張と、1 か所変えた間違いの主張を対に置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::exact::Outcome;
use graph_core::scene::Scene;
use sets::Sets;

const PAIR: &str = "f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1";
const LINE: &str = "f_(X)(x)= @cases(2x,0<=x<=1)";
const DICE: &str = "p_(X)(k)=((k)/(10)), k=[1,2,3,4]";

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| match d.strip_prefix('$').and_then(|d| d.split_once('=')) {
        Some((n, v)) => s.slider(n, v.parse().unwrap()),
        None => s.def(d),
    })
}

#[track_caller]
fn read(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| panic!("{defs:?} {row}: 誤り {e}"))
}

#[track_caller]
fn refused(defs: &[&str], row: &str, why: &str) {
    match sheet(defs).read(row) {
        Err(e) => assert!(e.contains(why), "{defs:?} {row}: {e}"),
        Ok(k) => panic!("{defs:?} {row}: 答えた {k}"),
    }
}

/// 「値 …」の行の値（標本からの ± の値なら落とす）
#[track_caller]
fn value(defs: &[&str], row: &str, want: f64) {
    let got = read(defs, row);
    assert!(!got.contains('±') && !got.contains("標本 "), "{defs:?} {row}: 標本から {got}");
    let v = got.strip_prefix("値 ").unwrap_or_else(|| panic!("{defs:?} {row}: {got}")).split('（').next().unwrap().replace('−', "-");
    let v: f64 = v.trim().parse().unwrap_or_else(|_| panic!("{defs:?} {row}: {got}"));
    assert!((v - want).abs() <= 2e-5 * want.abs().max(1e-3), "{defs:?} {row}: {got}（期待 {want}）");
}

#[track_caller]
fn scene(defs: &[&str], row: &str) -> Scene {
    let s = sheet(defs);
    match s.plot(row).unwrap_or_else(|e| panic!("{defs:?} {row}: 誤り {e}")) {
        Plot::Scene(own) => *own,
        _ => s.over(row).unwrap_or_else(|| panic!("{defs:?} {row}: 絵が無い")),
    }
}

/// 種類の文と注をつないだもの
#[track_caller]
fn told(defs: &[&str], row: &str, want: &str) {
    let s = sheet(defs);
    let kind = s.read(row).unwrap_or_else(|e| panic!("{defs:?} {row}: 誤り {e}"));
    let notes = s.over(row).map_or(String::new(), |s| s.notes.join("・"));
    let own = if let Ok(Plot::Scene(s)) = s.plot(row) { s.notes.join("・") } else { String::new() };
    let all = format!("{kind}・{notes}・{own}");
    assert!(all.contains(want), "{defs:?} {row}: {all}（期待 {want}）");
}

/// 両辺の値を並べる行の、同じ・違う
#[track_caller]
fn sides(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, same) in rows {
        let notes = scene(defs, row).notes.join("・");
        assert!(notes.contains(if *same { "同じ値" } else { "違う値" }), "{defs:?} {row}: {notes}");
    }
}

/// 厳密値の欄
#[track_caller]
fn exact(defs: &[&str], row: &str, want: &str) {
    let params = graph_core::eval::Params::new();
    let mut own = [row.to_string()];
    let all: Vec<&str> = defs.iter().copied().chain([row]).collect();
    let _defs = graph_core::generic::install(&all.join("\n"), &mut own, &params).expect("定義");
    let got = graph_core::exact::evaluate(&own[0], &params);
    assert!(matches!(got.outcome, Outcome::Found(_)) && got.latex == want, "{defs:?} {row}: {} {:?}", got.latex, got.outcome);
}

/// 曲線の高さ（x の近くの点の y）
#[track_caller]
fn height(defs: &[&str], row: &str, at: &[(f64, f64)]) {
    let p: Vec<(f64, f64)> = sheet(defs).mesh(row).positions().chunks(3).map(|p| (f64::from(p[0]), f64::from(p[1]))).filter(|p| p.0.is_finite() && p.1.is_finite()).collect();
    for (x, y) in at {
        let near = p.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())).unwrap_or_else(|| panic!("{row}: 点が無い"));
        assert!((near.0 - x).abs() < 0.05 && (near.1 - y).abs() < 0.06, "{defs:?} {row}: x = {x} で {near:?}（期待 {y}）");
    }
}

/// 決める行: 全体の積分が 1 か。1 でなければ、何倍すればよいかを言い、使う行は断る
#[test]
fn the_whole_must_be_one() {
    told(&[PAIR], PAIR, "全体の積分は 1");
    told(&[LINE], LINE, "全体の積分は 1");
    told(&[DICE], DICE, "確率の合計は 1");
    // ∫₀²∫₀² (x + y) = 8
    let wide = "f_(X,Y)(x,y)=x+y,0<=x<=2,0<=y<=2";
    told(&[wide], wide, "全体の積分が 8 です");
    told(&[wide], wide, "1/8 倍すれば密度になります");
    refused(&[wide], "E[X]", "1/8 倍すれば密度になります");
    told(&["f_(X)(x)= @cases(x^(2),0<=x<=3)"], "f_(X)(x)= @cases(x^(2),0<=x<=3)", "全体の積分が 9 です");
    // 範囲が無い x + y
    told(&["f_(X,Y)(x,y)=x+y"], "f_(X,Y)(x,y)=x+y", "有限になりません");
    // 1/10 + … + 5/10 = 3/2
    let five = "p_(X)(k)=((k)/(10)), k=[1,2,3,4,5]";
    told(&[five], five, "2/3 倍すれば確率の分布になります");
    refused(&[five], "@prob(@cases(1,X=1;0))", "確率の合計が 3/2 です");
    refused(&["f_(X)(x)= @cases(x-((1)/(4)),0<=x<=1)"], "E[X]", "値が負の所があります");
    refused(&["p_(X)(k)=((k)/(3)), k=[-1,1,3]"], "E[X]", "値が負の所があります");
}

/// 同時密度 x + y の、周辺・確率・平均・共分散・条件つき
#[test]
fn a_joint_density() {
    let d = [PAIR];
    value(&d, "f_(X)(((1)/(4)))", 0.75);
    value(&d, "f_(X)(2)", 0.0);
    value(&d, "@prob(@cases(1,X+Y<=1;0))", 1.0 / 3.0);
    value(&d, "E[XY]", 1.0 / 3.0);
    // E[X] = ∫x(x + 1/2) = 7/12、E[X²] = 1/4 + 1/6 = 5/12
    value(&d, "E[X]", 7.0 / 12.0);
    value(&d, "{Var} (X)", 5.0 / 12.0 - 49.0 / 144.0);
    value(&d, "{Cov} (X,Y)", -1.0 / 144.0);
    // −(1/144)/(11/144)
    value(&d, "{rho} (X,Y)", -1.0 / 11.0);
    value(&d, "f_(Y∣X)(1∣0)", 2.0);
    // E[|X − Y|] = ∫∫|x − y|(x + y) = 2∫₀¹(∫₀ˣ x² − y² dy)dx = 1/3
    value(&d, "E[abs(X-Y)]", 1.0 / 3.0);
    // E[max(X,Y)] = (E[X] + E[Y] + E|X − Y|)/2 = 3/4
    value(&d, "E[max(X,Y)]", 0.75);
    // P(X ≤ 1/2, Y ≤ 1/2) = 1/8、P(Y ≤ 1/2) = 3/8
    value(&d, "@prob(@cases(1,X<=((1)/(2));0),@cases(1,Y<=((1)/(2));0))", 1.0 / 3.0);
    // E[Y ∣ X ≤ 1/2] = ∫₀^{1/2}∫ y(x + y) = 1/16 + 1/6 = 11/48、÷ 3/8
    value(&d, "E[Y∣X<=((1)/(2))]", 11.0 / 18.0);
    // f_{X+Y}(z) = z·z（0 ≤ z ≤ 1）、z(2 − z)（1 ≤ z ≤ 2）
    value(&d, "f_(X+Y)(((1)/(2)))", 0.25);
    value(&d, "f_(X+Y)(((3)/(2)))", 0.75);
    // f_{X²}(v) = (√v + 1/2)/(2√v)
    value(&d, "f_(X^(2))(((1)/(4)))", 1.0);
    // 続いた値の 1 つの値の条件は、条件つきの密度で（2026-12-29 から）: ∫y(1 + y)dy ÷ 3/2 = 5/9。密度が 0 の値なら断る
    value(&d, "E[Y∣X=1]", 5.0 / 9.0);
    refused(&d, "E[Y∣X=2]", "決まりません");
    refused(&d, "f_(X,X+0)(1,1)", "密度がありません");
}

#[test]
fn exact_values() {
    for (row, want) in [("E[XY]", r"\frac{1}{3}"), ("{Cov} (X,Y)", r"-\frac{1}{144}"), ("@prob(@cases(1,X+Y<=1;0))", r"\frac{1}{3}")] {
        exact(&[PAIR], row, want);
    }
    exact(&[LINE], "E[X]", r"\frac{2}{3}");
    exact(&[LINE], "@prob(@cases(1,X>((1)/(2));0))", r"\frac{3}{4}");
    exact(&[DICE], "E[X]", "3");
    exact(&[DICE], "@prob(@cases(1,mod (X,2)=0;0))", r"\frac{3}{5}");
}

/// 式のまま残る答え（注の式と、曲線の高さ）
#[test]
fn formulas_that_keep_a_letter() {
    told(&[PAIR], "f_(X)(x)", "x + 1/2（0 ≤ x ≤ 1）");
    height(&[PAIR], "f_(X)(x)", &[(0.5, 1.0), (0.25, 0.75), (1.5, 0.0)]);
    told(&[PAIR], "@prob(@cases(1,X+Y<=t;0))", "(1/3)t³（0 ≤ t ≤ 1）");
    told(&[LINE], "F_(X)(t)", "t²（0 ≤ t ≤ 1）、1（t ≥ 1）");
    height(&[LINE], "F_(X)(t)", &[(0.5, 0.25), (2.0, 1.0), (-1.0, 0.0)]);
    let square = [LINE, "Y=X^(2)"];
    height(&square, "f_(Y)(y)", &[(0.25, 1.0), (0.75, 1.0), (1.5, 0.0), (-0.5, 0.0)]);
    value(&square, "f_(Y)(((1)/(2)))", 1.0);
    // G(2) = (2 + 8 + 24 + 64)/10
    height(&[DICE], "G_(X)(s)", &[(1.0, 1.0), (0.5, 0.0125 * 4.0 + 0.05 + 0.0375 + 0.025)]);
    value(&[DICE], "G_(X)(2)", 9.8);
    height(&[DICE], "E[s^(X)]", &[(1.0, 1.0), (0.0, 0.0)]);
    value(&[DICE], "M_(X)(0)", 1.0);
    // 条件つきの密度 (x + y)/(x + 1/2)
    let slice = "z=f_(Y∣X)(y∣x)";
    read(&[PAIR], slice);
    told(&[PAIR], "f_(Y∣X)(y∣x)", "(y + x)/(x + 1/2)");
    // E[Y ∣ X = x] = (x/2 + 1/3)/(x + 1/2)
    height(&[PAIR], "E[Y∣X=x]", &[(0.02, 0.66), (0.5, 0.5833), (0.98, 0.556)]);
    // 正規分布の組なら 1 + (x − 0)·½
    height(&["(X,Y)∼N((0,1), ⟦2,1;1,2⟧ )"], "y=E[Y∣X=x]", &[(0.0, 1.0), (2.0, 2.0)]);
    told(&square, "f_(Y)(y)", "式にすると 1（0 ≤ y ≤ 1）");
    // 母関数の定義の式を書いた行と、記号の行が同じ曲線（宣言した一様な値でも）
    for row in ["G_(X)(s)", "E[s^(X)]"] {
        height(&["X∼U⦃1,2,3,4⦄"], row, &[(1.0, 1.0), (0.5, 0.2344)]);
    }
    value(&[PAIR], "f_(Y∣X)(((1)/(2))∣1)", 1.0);
}

/// 密度を自分で決めた 1 つの乱数
#[test]
fn one_density() {
    value(&[LINE], "E[X]", 2.0 / 3.0);
    value(&[LINE], "@prob(@cases(1,X>((1)/(2));0))", 0.75);
    value(&[LINE], "@lebint(ℝ; {dx}; x)(xf_(X)(x))", 2.0 / 3.0);
    value(&[LINE], "@int(x,-∞,∞)(x^(2)f_(X)(x))", 0.5);
    // 2/4 − 4/9
    value(&[LINE], "{Var} (X)", 1.0 / 18.0);
    // 指数分布 3e^{−3x}
    let e = ["f_(T)(t)= @cases(3e^(-3t),t>=0)"];
    value(&e, "E[T]", 1.0 / 3.0);
    value(&e, "@prob(@cases(1,T>1;0))", (-3f64).exp());
    // M(1) = 3/2
    value(&e, "E[e^(T)]", 1.5);
    // 正規分布・コーシー分布
    let bell = ["f_(X)(x)=((1)/(sqrt(2 pi)))e^(-x^(2)/2)"];
    value(&bell, "E[X^(2)]", 1.0);
    value(&bell, "F_(X)(0)", 0.5);
    refused(&["f_(X)(x)=((1)/( pi (1+x^(2))))"], "E[X]", "有限");
    // 三角形の密度 x・2 − x
    let tent = ["f_(X)(x)= @cases(x, 0<=x<=1; 2-x, 1<x<=2; 0)"];
    value(&tent, "E[X]", 1.0);
    value(&tent, "{Var} (X)", 1.0 / 6.0);
    // 指示関数で書いた範囲
    value(&["f_(X)(x)=2x @indicator( @cases(1, 0<=x<=1; 0) )"], "E[X]", 2.0 / 3.0);
    // 分布関数 x² から
    value(&["F_(X)(x)= @cases(x^(2),0<=x<=1)"], "E[X]", 2.0 / 3.0);
}

/// 範囲の形: 三角形・無限の範囲・円
#[test]
fn regions_of_other_shapes() {
    let half = ["f_(X,Y)(x,y)=2, 0<x<y<1"];
    // f_X = 2(1 − x)、E[X] = 1/3、E[Y] = 2/3、Cov = 1/4 − 2/9
    value(&half, "f_(X)(((1)/(4)))", 1.5);
    value(&half, "{Cov} (X,Y)", 1.0 / 36.0);
    value(&half, "@prob(@cases(1,Y>2X;0))", 0.5);
    let far = ["f_(U,V)(u,v)=2e^(-u-2v),u>0,v>0"];
    value(&far, "E[U]", 1.0);
    value(&far, "E[V]", 0.5);
    value(&far, "{Cov} (U,V)", 0.0);
    // P(U < V) = 1/(1 + 2)
    value(&far, "@prob(@cases(1,U<V;0))", 1.0 / 3.0);
    let disc = ["f_(X,Y)(x,y)=((1)/( pi )),x^(2)+y^(2)<=1"];
    told(&disc, disc[0], "全体の積分は 1");
    // f_X(0) = 2/π、E[X²] = 1/4、P(X² + Y² ≤ 1/4) = 1/4
    value(&disc, "f_(X)(0)", 2.0 / std::f64::consts::PI);
    value(&disc, "E[X^(2)]", 0.25);
    value(&disc, "@prob(@cases(1,X^(2)+Y^(2)<=((1)/(4));0))", 0.25);
    // 3 つの名前: 0 ≤ x ≤ y ≤ z ≤ 1 の 6。順序統計量の平均 1/4・1/2・3/4
    let three = ["f_(X,Y,Z)(x,y,z)=6, 0<=x<=y<=z<=1"];
    value(&three, "E[X]", 0.25);
    value(&three, "E[Z-X]", 0.5);
    value(&three, "f_(Y)(((1)/(2)))", 1.5);
}

/// とびとびの値
#[test]
fn own_masses() {
    value(&[DICE], "E[X]", 3.0);
    value(&[DICE], "@prob(@cases(1,mod (X,2)=0;0))", 0.6);
    value(&[DICE], "@sumset(k; ⊤) kp_(X)(k)", 3.0);
    value(&[DICE], "@sum(k,1,4) kp_(X)(k)", 3.0);
    value(&[DICE], "{Var} (X)", 1.0);
    value(&[DICE], "p_(X)(3)", 0.3);
    value(&[DICE], "p_(X)(5)", 0.0);
    value(&[DICE], "F_(X)(2)", 0.3);
    value(&["@prob(@cases(1,X=k;0)) =((k)/(10)), k=[1,2,3,4]"], "E[X]", 3.0);
    // (1/2)^k（k ≥ 1）
    let half = ["p_(N)(n)=((1)/(2^(n))) (n=1,2,…)"];
    value(&half, "E[N]", 2.0);
    value(&half, "@prob(@cases(1,N>3;0))", 0.125);
    // ポアソン分布 e⁻² 2ᵏ/k!
    let few = ["p_(X)(k)=((e^(-2)2^(k))/(k!)), k=[0,1,2,…]"];
    value(&few, "E[X]", 2.0);
    value(&few, "{Var} (X)", 2.0);
    refused(&["p_(X)(k)=((1)/(k^(2))), k=[1,2,…]"], "E[X]", "確率の");
    // 二項分布 B(4, 1/2) を式で
    let bin = ["@prob(@cases(1,X=k;0)) = nCr(4,k) ((1)/(16)),0<=k<=4"];
    value(&bin, "E[X]", 2.0);
    value(&bin, "{Var} (X)", 1.0);
    // 組: (j + k)/21（j = 1, 2, 3、k = 1, 2）。E[X] = Σj(2j + 3)/21 = 46/21、E[XY] = (5 + 5·…)/21 = 24/7
    let two = ["p_(X,Y)(j,k)=((j+k)/(21)), j∈⦃1,2,3⦄, k∈⦃1,2⦄"];
    value(&two, "E[X]", 46.0 / 21.0);
    value(&two, "E[XY]", 72.0 / 21.0);
    value(&two, "p_(X)(2)", 7.0 / 21.0);
    value(&two, "@prob(@cases(1,X=Y;0))", 6.0 / 21.0);
    // P(Y = 2 ∣ X = 1) = 3/5
    value(&two, "@prob(@cases(1,Y=2;0),@cases(1,X=1;0))", 0.6);
}

/// 定義の積分・和の式と、平均の記号が同じ値。1 か所変えると違う値
#[test]
fn definitions_agree() {
    // 画面では、行そのものも式の一覧に入る
    for row in ["E[X]= @int(x,-∞,∞)(xf_(X)(x))", "{Var} (X)= @int(x,0,1)((x-((2)/(3)))^(2)f_(X)(x))"] {
        sides(&[LINE, row], &[(row, true)]);
        sides(&["f_(X)(x)= @cases(3x^(2),0<=x<=1)", "E[X]= @int(x,0,1)(f_(X)(x))"], &[("E[X]= @int(x,0,1)(f_(X)(x))", false)]);
    }
    sides(&[LINE], &[("E[X]= @int(x,0,1)(x f_(X)(x))", true), ("E[X]= @int(x,0,1)(x^(2) f_(X)(x))", false), ("E[X]=((2)/(3))", true), ("E[X]=((1)/(2))", false)]);
    sides(&[DICE], &[("E[X^(2)]= @sum(k,1,4)(k^(2)p_(X)(k))", true), ("E[X^(2)]=9", false), ("{Var} (X)=E[X^(2)]-E[X]^(2)", true), ("{Var} (X)=E[X^(2)]", false)]);
    sides(&[PAIR], &[("{Cov} (X,Y)=E[XY]-E[X]E[Y]", true), ("E[XY]=E[X]E[Y]", false), ("@int(y,0,1)(f_(X,Y)(((1)/(2)),y))=f_(X)(((1)/(2)))", true), ("@int(y,0,1)(f_(X,Y)(((1)/(2)),y))=f_(X)(1)", false)]);
}

/// 独立か
#[test]
fn independence() {
    let judged = |d: &str, row: &str, yes: bool| {
        let got = read(&[d], row);
        assert!(got.contains(if yes { "（真）" } else { "（偽）" }), "{d} {row}: {got}");
    };
    judged(PAIR, "X⟂Y", false);
    judged("f_(X,Y)(x,y)=4xy,0<=x<=1,0<=y<=1", "X⟂Y", true);
    judged("f_(U,V)(u,v)=2e^(-u-2v),u>0,v>0", "U⟂V", true);
    // 範囲が三角形なら、式が積でも独立でない
    judged("f_(X,Y)(x,y)=8xy, 0<x<y<1", "X⟂Y", false);
    judged("p_(X,Y)(j,k)=((jk)/(18)), j∈⦃1,2,3⦄, k∈⦃1,2⦄", "X⟂Y", true);
    judged("p_(X,Y)(j,k)=((j+k)/(21)), j∈⦃1,2,3⦄, k∈⦃1,2⦄", "X⟂Y", false);
}

/// 同じ名前の分布を 2 通りに決めた図: 書いた順によらず、食い違えば断る
#[test]
fn clashing_laws() {
    let (u, f) = ("X∼U(0,1)", "f_(X)(x)=2x");
    for d in [[u, f], [f, u]] {
        refused(&d, f, "食い違っています");
        refused(&d, "E[X]", "食い違っています");
        refused(&d, "f_(X)(((1)/(2)))", "食い違っています");
    }
    // 合っていれば、今までどおり
    let ok = ["X∼U(0,1)", "f_(X)(x)=1,0<=x<=1"];
    told(&ok, ok[1], "同じ式です（真）");
    told(&["X∼U(0,1)", "f_(X)(x)=1"], "f_(X)(x)=1", "値のある範囲では同じ");
    refused(&["X∼U(0,1)", "f_(X)(x)=2"], "f_(X)(x)=2", "食い違っています");
    // 名前のある分布の確率の式
    let bin = ["X∼ {Bin} (4,((1)/(2)))", "@prob(@cases(1,X=k;0)) = nCr(4,k) ((1)/(16)),0<=k<=4"];
    told(&bin, bin[1], "同じ値です");
    refused(&[bin[0], "@prob(@cases(1,X=k;0)) =((k)/(10)),0<=k<=4"], "E[X]", "食い違っています");
    value(&ok, "E[X]", 0.5);
    let bell = ["X∼N(0,1)", "f_(X)(x)=((1)/(sqrt(2 pi)))e^(-x^(2)/2)"];
    told(&bell, bell[1], "同じ値です");
    refused(&["X∼N(0,1)", "f_(X)(x)=((1)/(sqrt(2 pi)))e^(-x^(2))"], "E[X]", "食い違っています");
    let two = [LINE, "f_(X)(x)= @cases(3x^(2),0<=x<=1)"];
    refused(&two, "E[X]", "食い違っています");
    // 同時密度と、周辺の密度の行
    let side = [PAIR, "f_(X)(x)=x+((1)/(2)),0<=x<=1"];
    told(&side, side[1], "同じ式です（真）");
    refused(&[PAIR, "f_(X)(x)= @cases(2x,0<=x<=1)"], "@prob(@cases(1,X+Y<=1;0))", "食い違っています");
    let made = ["X∼U(0,1)", "Y=X^(2)", "f_(Y)(y)=((1)/(2 sqrt(y))),0<y<1"];
    told(&made, made[2], "同じ値です");
}

/// 残った文字の式の主張（正しいもの・1 か所変えた間違い）
#[test]
fn claims_with_letters() {
    let judged = |d: &str, rows: &[(&str, bool)]| {
        for (row, yes) in rows {
            let got = read(&[d], row);
            assert!(if *yes { got.contains("等しい") } else { got.contains("（偽）") }, "{d} {row}: {got}");
        }
    };
    judged(PAIR, &[("f_(Y∣X)(y∣x)=((x+y)/(x+((1)/(2))))", true), ("f_(Y∣X)(y∣x)=((x+y)/(y+((1)/(2))))", false)]);
    judged(PAIR, &[("E[Y∣X=x]=((3x+2)/(6x+3))", true), ("E[Y∣X=x]=((3x+2)/(6x+4))", false)]);
    judged(DICE, &[("G_(X)(s)=((s+2s^(2)+3s^(3)+4s^(4))/(10))", true), ("G_(X)(s)=((s+2s^(2)+3s^(3)+4s^(5))/(10))", false)]);
    judged("X∼U⦃1,2⦄", &[("M_(X)(t)=((e^(t)+e^(2t))/(2))", true), ("M_(X)(t)=((e^(t)+e^(3t))/(2))", false)]);
    // 主張の行があっても、ほかの行の読みは変わらない
    let with = [PAIR, "f_(Y∣X)(y∣x)=((x+y)/(x+((1)/(2))))"];
    value(&with, "f_(X)(((1)/(4)))", 0.75);
    assert!(read(&with, with[1]).contains("等しい"));
    let with = [DICE, "G_(X)(s)=((s+2s^(2)+3s^(3)+4s^(4))/(10))"];
    value(&with, "G_(X)(2)", 9.8);
    assert!(read(&with, with[1]).contains("等しい"));
    // 標本からの平均とは比べない（正しい式を「偽」と言わない）
    refused(&["X∼ {Weibull} (2,1)"], "M_(X)(t)=e^(t)", "決められません");
    // 式で書ける分布（random/generating.rs）は、比べて答える
    judged("X∼N(0,1)", &[("M_(X)(t)=e^(t^(2)/2)", true), ("M_(X)(t)=e^(t^(2))", false)]);
    // 分布関数の定義の積分
    told(&[LINE], "F_(X)(x)= @int(t,-∞,x)(f_(X)(t))", "同じ値です");
    refused(&[LINE], "F_(X)(x)= @int(t,0,x)(t f_(X)(t))", "食い違っています");
}

/// 母関数と平均の法則を、定義の式のまま書いた行（真と、1 か所変えた偽）
#[test]
fn moment_laws_as_written() {
    let judged = |d: &[&str], rows: &[(&str, bool)]| {
        for (row, yes) in rows {
            let got = read(d, row);
            assert!(if *yes { got.contains("等しい") || got.contains("（真）") } else { got.contains("（偽）") }, "{d:?} {row}: {got}");
        }
    };
    judged(&["X∼N(0,1)"], &[("E[e^(tX)]=e^(((t^(2))/(2)))", true), ("E[e^(tX)]=e^(t^(2))", false), ("E[e^(sX)]=e^(((s^(2))/(2)))", true)]);
    judged(&["X∼N(1,4)"], &[("E[e^(tX)]=e^(t+2t^(2))", true), ("E[e^(tX)]=e^(t+t^(2))", false)]);
    // 独立な乱数の積の平均。名前の無い分布の形を変えても同じ
    judged(&["X∼N(1,1)", "Y∼N(2,1)"], &[("E[XY]=E[X]E[Y]", true), ("E[X^(2)Y]=E[X^(2)]E[Y]", true), ("E[XY]=E[X]+E[Y]", false), ("E[X^(2)Y]=E[X]^(2)E[Y]", false)]);
    judged(&["U∼B(1,1/2)", "V∼B(1,1/2)"], &[("E[UV]=E[U]E[V]", true), ("E[UV]=E[U]", false)]);
    // 同じ乱数の積は分けられない
    judged(&["X∼N(1,1)"], &[("E[X^(2)]=E[X]^(2)", false)]);
}

/// 分数のままにできない同時密度（標準正規分布 2 つの積）
#[test]
fn a_bell_in_the_plane() {
    let d = ["f_(X,Y)(x,y)=((1)/(2 pi))e^(-(x^(2)+y^(2))/2)"];
    // 1 − e^{−1/2}
    value(&d, "@prob(@cases(1,X^(2)+Y^(2)<=1;0))", 1.0 - (-0.5f64).exp());
    value(&d, "E[X^(2)Y^(2)]", 1.0);
    value(&d, "@prob(@cases(1,X<=0;0))", 0.5);
    // Φ(1/√2)
    value(&d, "@prob(@cases(1,X+Y<=1;0))", 0.760_249_9);
    value(&d, "f_(X)(0)", 1.0 / (2.0 * std::f64::consts::PI).sqrt());
    assert!(read(&d, "X⟂Y").contains("（真）"));
    // 相関 1/2 の組: Cov = 1/2
    let tilted = ["f_(X,Y)(x,y)=((1)/( pi sqrt(3)))e^(-(2/3)(x^(2)-xy+y^(2)))"];
    value(&tilted, "{Cov} (X,Y)", 0.5);
    assert!(read(&tilted, "X⟂Y").contains("（偽）"));
    value(&tilted, "f_(Y∣X)(1∣2)", 1.0 / (1.5 * std::f64::consts::PI).sqrt());
    // 定数の違う式は、密度でない
    refused(&["f_(X,Y)(x,y)=((1)/( pi ))e^(-(x^(2)+y^(2))/2)"], "E[X]", "約 0.5 倍すれば密度");
    // 平均 1・分散 4
    value(&["f_(X)(x)=((1)/(2 sqrt(2 pi)))e^(-(x-1)^(2)/8)"], "{Var} (X)", 4.0);
    value(&["f_(X,Y)(x,y)=2e^(-x-2y),x>0,y>0"], "@prob(@cases(1,XY<=0;0))", 0.0);
}

/// 画面では、読む行はほかの行と別に届く（ほかの行だけが定義の一覧に入る）。どの行から見ても、X を決めるのは同じ行
#[test]
fn the_same_law_from_every_row() {
    let rows = [LINE, "F_(X)(x)= @int(t,-∞,x)(f_(X)(t))", "E[X]= @int(x,-∞,∞)(xf_(X)(x))"];
    let others = |k: usize| rows.iter().enumerate().filter(|r| r.0 != k).map(|r| *r.1).collect::<Vec<_>>();
    told(&others(0), rows[0], "全体の積分は 1");
    told(&others(1), rows[1], "同じ値です");
    sides(&others(2), &[(rows[2], true)]);
    // 分布関数の行が上にあっても、密度の行で決める
    let both = ["F_(X)(x)= @cases(x^(2),0<=x<=1)", LINE];
    told(&both[..1], both[1], "X の密度。全体の積分は 1");
    told(&both[1..], both[0], "同じ");
    // 互いに使い合う行は、断る
    let loops = ["f_(X)(x)= @cases(2x E[Y],0<=x<=1)", "f_(Y)(y)= @cases(2y E[X],0<=y<=1)"];
    refused(&loops, "E[X]", "自分自身を使っています");
}

/// 等高線は、範囲の中の線だけ
#[test]
fn level_lines() {
    // 面は範囲の中だけで、縁まで（真上から見た正方形）
    let g = sheet(&[]).solid().shape(PAIR);
    assert!((g.area - 3f64.sqrt()).abs() < 0.02, "{}", g.area);
    let g = sheet(&[PAIR]).def("f_(X,Y)(x,y)=1").shape("f_(X,Y)(x,y)=1");
    assert!((g.solid - 2f64.sqrt()).abs() < 0.02, "{g:?}");
    // 範囲の無い x + y でも、線は描く
    read(&["f_(X,Y)(x,y)=x+y", "f_(X,Y)(x,y)=1"], "f_(X,Y)(x,y)=1");
}

/// 似た書き方の、今までの読み
#[test]
fn other_functions_are_kept() {
    value_plain(&["f_(n)(x)=x^(n)"], "f_2(3)", 9.0);
    value_plain(&["f(x)=2x"], "f(3)", 6.0);
    value_plain(&["f(x)=2x", LINE], "f(3)", 6.0);
    value(&["f_(n)(x)=x^(n)", "X∼U(0,1)"], "E[X]", 0.5);
    let own = ["f_(n)(x)=((x)/(n))"];
    assert!(read(&own, "y=f_3(x)").starts_with('y'));
}

#[track_caller]
fn value_plain(defs: &[&str], row: &str, want: f64) {
    let params = graph_core::eval::Params::new();
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut own, &params).expect("定義");
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
    assert!((v - want).abs() < 1e-12, "{defs:?} {row}: {v}");
}

/// 決めていない定数は、全体が 1 になる値を言う。スライダーで決めれば使える
#[test]
fn an_unknown_constant() {
    let d = "f_(X)(x)=cx (0<=x<=1)";
    refused(&[d], "E[X]", "1 になるのは c = 2");
    value(&["$c=2", d], "E[X]", 2.0 / 3.0);
    refused(&["$c=3", d], "E[X]", "2/3 倍すれば密度になります");
}

/// 標本: 組の成分は同じ標本から引く（X ≤ Y の範囲の外に出ない）
#[test]
fn samples_follow_the_law() {
    let half = ["f_(X,Y)(x,y)=8xy, 0<x<y<1"];
    let s = scene(&half, "(X,Y)");
    let points: Vec<[f64; 2]> = s.points.iter().flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect();
    assert!(points.len() >= 900);
    assert!(points.iter().all(|p| p[0] <= p[1] + 1e-9 && p[1] <= 1.0 + 1e-9), "範囲の外の点");
    // E[X] = 8/15、E[Y] = 4/5
    let mean = |k: usize| points.iter().map(|p| p[k]).sum::<f64>() / points.len() as f64;
    assert!((mean(0) - 8.0 / 15.0).abs() < 0.03 && (mean(1) - 0.8).abs() < 0.03, "{} {}", mean(0), mean(1));
    value(&half, "E[X]", 8.0 / 15.0);
}

/// 一様・指数・正規・コーシー分布の、2 次までの条件と絶対値の確率は、厳密値で比べる。真偽の対
#[test]
fn interval_chances_are_compared_exactly() {
    for (law, event, value, truth) in [
        ("U(-1,1)", "X^(2)<=((1)/(4))", "((1)/(2))", true),
        ("U(-1,1)", "X^(2)<=((1)/(4))", "((1)/(4))", false),
        ("U(-1,3)", "X^(2)-2X<=0", "((1)/(2))", true),
        ("U(-1,3)", "X^(2)-2X>=0", "((1)/(2))", true),
        ("U(0,1)", "X<=((1)/(3))", "((1)/(3))", true),
        ("U(0,1)", "X^(2)<=((1)/(2))", "((1)/(sqrt(2)))", true),
        ("U(-1,1)", "abs(X)<=((1)/(2))", "((1)/(2))", true),
        ("U(-1,1)", "abs(X)>((3)/(4))", "((1)/(2))", false),
        ("U(0,4)", "abs(X-1)<=2", "((3)/(4))", true),
        ("Exp(2)", "X>1", "e^(-2)", true),
        ("Exp(2)", "X^(2)<=1", "1-e^(-2)", true),
        ("Exp(2)", "X^(2)<=1", "e^(-2)", false),
        ("N(0,1)", "X>=0", "((1)/(2))", true),
        ("N(0,1)", "X>=0", "((1)/(3))", false),
        ("N(1,4)", "X<=1", "((1)/(2))", true),
        ("N(0,1)", "abs(X)<=1", " erf (((1)/(sqrt(2))))", true),
        ("N(0,1)", "abs(X)<=1", " erf (1)", false),
        ("N(1,4)", "abs(X-1)<=2", " erf (((1)/(sqrt(2))))", true),
        ("Cauchy(0,1)", "abs(X)<=1", "((1)/(2))", true),
        ("Cauchy(0,1)", "X<=1", "((3)/(4))", true),
        ("Cauchy(0,1)", "X<=1", "((2)/(3))", false),
    ] {
        let (law, row) = (format!("X∼{law}"), format!("@prob(@cases(1,{event};0)) ={value}"));
        let text = read(&[law.as_str()], &row);
        assert!(text.contains(if truth { "（真）" } else { "（偽）" }), "{law}, {row}: {text}");
    }
}
