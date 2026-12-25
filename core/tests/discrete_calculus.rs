//! とびとびの微積分・q 解析・分数階の微積分（文書 41 の CG4）。文は `latexToText` の出力（LaTeX からの読みは web/src/lib/discreteText.test.ts）。
//! 答えは手計算。短い記号ごとに、教科書の定義のまま書いた行と同じ値になる対のテストを置く（文書 41 の D8）

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::eval::Params;
use std::f64::consts::{E, PI};
use view::Sheet;

/// 行（`$a=0.5` はスライダー）の最後の値と、厳密値の道の LaTeX・読み方の文
struct Out {
    value: Result<f64, String>,
    exact: String,
    reading: String,
}

fn split<'a>(rows: &[&'a str]) -> (Vec<&'a str>, Vec<(&'a str, f64)>) {
    let mut own = Vec::new();
    let mut params = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => params.push((n, v.parse().unwrap())),
            None => own.push(*r),
        }
    }
    (own, params)
}

fn run(rows: &[&str]) -> Out {
    let (rows, ps) = split(rows);
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let _ = graph_core::ellipsis::take_readings();
    let value = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0);
    let reading = graph_core::ellipsis::take_readings().into_iter().map(|r| r.latex).collect::<Vec<_>>().join("\n");
    Out { value, exact: graph_core::exact::evaluate(&own[0], &params).latex, reading }
}

fn near(rows: &[&str], want: f64, tol: f64) {
    let v = run(rows).value.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() <= tol * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

/// 値と厳密値
fn is(rows: &[&str], want: f64, exact: &str) {
    near(rows, want, 1e-9);
    assert_eq!(run(rows).exact, exact, "{rows:?}");
}

/// 2 つの行（短い記号と、定義のまま）が同じ値
fn pair(defs: &[&str], short: &str, long: &str, tol: f64) {
    let with = |r: &str| defs.iter().copied().chain([r]).map(String::from).collect::<Vec<_>>();
    let value = |r: &str| {
        let rows = with(r);
        run(&rows.iter().map(String::as_str).collect::<Vec<_>>()).value.unwrap_or_else(|e| panic!("{defs:?} {r}: {e}"))
    };
    let (a, b) = (value(short), value(long));
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{defs:?}: {short} = {a}、{long} = {b}");
}

fn look(rows: &[&str]) -> Result<String, String> {
    let (rows, ps) = split(rows);
    let mut s = Sheet::new(&rows);
    for (n, v) in ps {
        s = s.param(n, v);
    }
    s.read(rows.len() - 1).map(|l| l.kind)
}

fn kind(rows: &[&str]) -> String {
    look(rows).unwrap_or_else(|e| panic!("{rows:?}: {e}"))
}

fn truth(rows: &[&str], want: bool) {
    let k = kind(rows);
    assert!(k.starts_with(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

fn refused(rows: &[&str], word: &str) {
    match run(rows).value {
        Ok(v) => panic!("{rows:?} が {v} になった"),
        Err(e) => assert!(e.contains(word), "{rows:?}: {e}"),
    }
}

// ---- 1. Δ の見分け ----

#[test]
fn delta_is_a_difference_for_an_index_and_the_laplacian_for_coordinates() {
    // 番号の関数・数列（漸化式も）
    is(&["f(n)=n^(2)", "@lap f(3)"], 7.0, "7");
    is(&["g(m)=3m-1", "@lap g(10)"], 3.0, "3");
    is(&["a_(n)=n^(3)", "@lap a_5"], 91.0, "91");
    near(&["b_(n+1)=2b_(n)+1,b_0=1", "@lap b_4"], 32.0, 1e-12);
    // 座標の関数は、今までどおりラプラシアン（引数の名前が x なら、点の値でも）
    is(&["f(x)=x^(3)", "@lap f(2)"], 12.0, "12");
    is(&["u(x,y)=x^(3)y", "@lap u(2,5)"], 60.0, "60");
    assert_eq!(run(&["f(x,y)=x^(2)y", "@lap f(x,y)"]).exact, "2y");
    // どちらに読んだかを書く
    assert!(run(&["f(n)=n^(2)", "@lap f(3)"]).reading.contains("差分"));
    assert!(run(&["f(x,y)=x^(2)y", "@lap f(x,y)"]).reading.contains("ラプラシアン"));
    // Δ²u は、2 回のラプラシアン（点は後で入れる）
    is(&["u(x,y)=x^(4)", "@findiff(2) u(1,1)"], 24.0, "24");
    // 幅の名前 Δx・Δn は変えない
    assert!(!run(&["@lap x"]).reading.contains("差分"));
    assert!(!run(&["@lap n"]).reading.contains("差分"));
    // 今まで差分だった Σ の中の値は変わらない（x_k・t_k の幅も）
    is(&["x_(n)=n^(2)", "@sum(k,1,3) x_(k) @lap x_(k)"], 86.0, "86");
    // 格子の値 u_{i,j} は差分に読まない
    assert!(!run(&["@lap u_(m,n)"]).reading.contains("差分"));
    // 勾配降下の ∇f(p_n) は、点での勾配のまま（1 変数でも）
    is(&["f(x,y)=((x^(2))/(4))+y^(2)", "p_0=(-4,2)", "p_(n+1)=p_(n)-0.5 @grad f(p_(n))", "p_1*(1,0)"], -3.0, "");
    assert!(!run(&["f(x)=x^(2)", "@grad f(p_(n))"]).reading.contains("差分"));
    // 2 変数の関数の、番号の文字の点での勾配も
    assert!(!run(&["f(x,y)=x^(2)y", "@grad f(m,n)"]).reading.contains("差分"));
    assert!(run(&["f(n,k)=n^(2)k", "@lap f(n,3)"]).reading.contains("差分"));
    assert!(kind(&["f(x,y)=x^(2)y+y^(2)", "V(p)=@grad f(p)", "V((1,2))"]).contains("点"));
    // ブール関数の偏微分の方程式は、文字の等式に読まない
    assert!(kind(&["D_(x)f=¬y∧¬z"]).contains("解 f は 16 個"));
    // 番号が 2 つあれば、どちらか決めずに断る
    refused(&["@lap (n^(2)k)"], "2 つ");
}

#[test]
fn index_identities_hold_for_letters() {
    truth(&["f(n)=n^(2)", "@lap f(n)=2n+1"], true);
    truth(&["f(n)=n^(2)", "@lap f(n)=2n"], false);
    truth(&["@lap m^(3)=3m^(2)+3m+1"], true);
    truth(&["@lap m^(3)=3m^(2)+3m"], false);
    truth(&["@grad n^(2)=2n-1"], true);
    truth(&["@grad n^(2)=2n+1"], false);
    truth(&["@findiff(2) n^(3)=6n+6"], true);
    truth(&["@findiff(2) n^(3)=6n"], false);
}

// ---- 2. 差分の計算 ----

#[test]
fn powers_of_the_difference() {
    is(&["a_(n)=n^(3)", "@findiff(2) a_5"], 36.0, "36");
    is(&["a_(n)=n^(3)", "@grad a_5"], 61.0, "61");
    is(&["a_(n)=n^(3)", "@backdiff(2) a_5"], 24.0, "24");
    is(&["f(x)=x^(4)", "@findiff(4) f(0)"], 24.0, "24");
    is(&["f(x)=x^(4)", "@findiff(5) f(3)"], 0.0, "0");
    is(&["f(x)=2^(x)", "@findiff(0) f(3)"], 8.0, "8");
    // 階数がスライダー
    near(&["$p=3", "f(x)=2^(x)", "@findiff(p) f(1)"], 2.0, 1e-9);
    refused(&["f(x)=x^(2)", "@findiff(1/2) f(1)"], "0 以上の整数");
    // 定義のまま
    pair(&["f(n)=n^(4)-n"], "@findiff(3) f(2)", "@sum(j,0,3) (-1)^(3-j) nCr(3,j) f(2+j)", 1e-12);
    pair(&["f(n)=1/(n+1)"], "@grad f(4)", "f(4)-f(3)", 1e-12);
}

#[test]
fn the_shift_letter_yields_to_a_slider_and_a_matrix() {
    is(&["a_(n)=n^(3)", "Ea_4"], 125.0, "125");
    is(&["a_(n)=n^(3)", "E^(2)a_4"], 216.0, "216");
    is(&["c_(k)=k^(2)+1", "Ec_(k)=c_(k+1)", "Ec_2"], 10.0, "10");
    near(&["$E=3", "a_(n)=n^(3)", "Ea_4"], 192.0, 1e-12);
    // 数列でなければ、ずらしに読まない
    refused(&["Ex"], "E");
}

#[test]
fn telescoping_with_letters() {
    for f in ["k^(2)", "2^(k)", " sin (k)", "((1)/(k^(2)+1))"] {
        let def = format!("f(k)={f}");
        truth(&[&def, "@sum(k,a,b-1) @lap f(k)=f(b)-f(a)"], true);
        truth(&[&def, "@sum(k,a,b-1) (f(k+1)-f(k))=f(b)-f(a)"], true);
        truth(&[&def, "@sum(k,a,b-1) @lap f(k)=f(b)-f(a+1)"], false);
        truth(&[&def, "@sum(k,a,b) @lap f(k)=f(b)-f(a)"], false);
    }
    // 端の文字が逆の順の名前でも、空の和を反例にしない
    truth(&["f(k)=k^(3)", "@sum(k,n,m) @lap f(k)=f(m+1)-f(n)"], true);
    // 別の文字
    truth(&["g(j)=j^(2)", "@sum(j,p,r-1) @lap g(j)=g(r)-g(p)"], true);
}

#[test]
fn summation_by_parts() {
    // Σ f Δg = [fg] − Σ Δf·Eg。Δf(k)g(k) の Δ は f だけに掛かる
    let defs = ["f(k)=k^(2)", "g(k)=2^(k)"];
    is(&[defs[0], defs[1], "@sum(k,1,4) @lap f(k)g(k)"], 226.0, "226");
    truth(&[defs[0], defs[1], "@sum(k,1,4) f(k) @lap g(k)=f(5)g(5)-f(1)g(1)- @sum(k,1,4) g(k+1) @lap f(k)"], true);
    truth(&[defs[0], defs[1], "@sum(k,1,4) f(k) @lap g(k)=f(5)g(5)-f(1)g(1)- @sum(k,1,4) g(k) @lap f(k)"], false);
}

#[test]
fn falling_and_rising_powers() {
    is(&["7^(@under(3))"], 210.0, "210");
    is(&["2^(@over(3))"], 24.0, "24");
    is(&["5^(@under(0))"], 1.0, "1");
    is(&["3^(@under(5))"], 0.0, "0");
    // x^{\underline{-2}} = 1/((x+1)(x+2))
    is(&["2^(@under(-2))"], 1.0 / 12.0, r"\frac{1}{12}");
    is(&["((1)/(2))^(@under(2))"], -0.25, r"-\frac{1}{4}");
    truth(&["n^(@under(3))=n(n-1)(n-2)"], true);
    truth(&["n^(@under(3))=n(n-1)(n+2)"], false);
    truth(&["@lap n^(@under(3))=3n^(@under(2))"], true);
    truth(&["@lap n^(@under(3))=3n^(2)"], false);
}

#[test]
fn newton_interpolation() {
    let f = "f(x)=x^(3)-2x+1";
    let at = |x: f64| x.powi(3) - 2.0 * x + 1.0;
    let sum = |n: usize| format!("p(x)= @sum(k,0,{n}) nCr(x,k) @findiff(k) f(0)");
    for x in [0.5, 2.0, -1.5, 7.0] {
        near(&[f, &sum(3), &format!("p({x})")], at(x), 1e-9);
    }
    // 次数が足りなければ、途中の点で違う（0, 1, 2 では合う）
    near(&[f, &sum(2), "p(2)"], at(2.0), 1e-9);
    let v = run(&[f, &sum(2), "p(5)"]).value.unwrap();
    assert!((v - at(5.0)).abs() > 1.0, "{v}");
}

// ---- 3. 番号の式での成分 ----

#[test]
fn components_by_an_index_expression() {
    let w = "w=(1,4,9,16)";
    is(&[w, "@sum(i,1,3) w_(i+1)"], 29.0, "29");
    is(&[w, "@sum(k,1,3) (w_(k+1)-w_(k))^(2)"], 83.0, "83");
    is(&["{vec_v}=(2,3,5)", "@sum(m,0,2) {vec_v}_(3-m)"], 10.0, "10");
    is(&["$k=2", w, "w_(k+1)"], 9.0, "9");
    refused(&[w, "@sum(k,1,4) w_(k+1)"], "5 番目の成分はありません");
    refused(&[w, "w_(1-1)"], "0 番目の成分はありません");
}

// ---- 4. 時間尺度 ----

#[test]
fn integrals_on_time_scales() {
    let t = "{vec_T}=⦃1,2,4,8⦄";
    is(&[t, "@tsint(t,\"{vec_T}\")(t)"], 21.0, "21");
    is(&[t, "@tsint(t,2,8)(t)"], 20.0, "20");
    is(&[t, "@tsint(t,8,2)(t)"], -20.0, "-20");
    is(&[t, "@tsint(s,\"{vec_T}∩[1,4]\")(s)"], 5.0, "5");
    is(&["{vec_T}=⦃3,0,((1)/(2))⦄", "@tsint(t,\"{vec_T}\")(t^(2))"], 0.625, r"\frac{5}{8}");
    is(&["@tsint(t,\"⟨1,3,7⟩\")(t)"], 14.0, "14");
    refused(&[t, "@tsint(t,2,7)(t)"], "点ではありません");
    is(&["{vec_T}=((1)/(2))ℤ", "@tsint(t,0,3)(t^(2))"], 6.875, r"\frac{55}{8}");
    is(&["{vec_T}=3ℤ", "@tsint(t,-3,9)(t)"], 18.0, "18");
    is(&["$h=0.25", "{vec_T}=hℤ", "@tsint(t,0,1)(t)"], 0.375, "0.375");
    is(&["{vec_T}=2^(ℕ)", "@tsint(t,2,16)(t)"], 84.0, "84");
    is(&["{vec_T}=2^(ℕ)", "@tsint(t,\"{vec_T}\")(((1)/(t^(2))))"], 1.0, "1");
    is(&["{vec_T}=2^((ℤ∩[0,∞)))", "@tsint(t,1,8)(t)"], 21.0, "21");
    is(&["{vec_T}=[0,1]∪⦃2,3⦄", "@tsint(t,\"{vec_T}\")(t)"], 3.5, r"\frac{7}{2}");
    is(&["{vec_T}=[0,2]∪[3,4]", "@tsint(t,\"{vec_T}\")(t)"], 7.5, r"\frac{15}{2}");
    // 0 に集まる点: Σ_{k≥1} 2^{-(k+1)}·2^{-(k+1)} = 1/12
    is(&["{vec_T}=((1)/(2))^(ℕ)∪⦃0⦄", "@tsint(t,0,((1)/(2)))(t)"], 1.0 / 12.0, r"\frac{1}{12}");
}

#[test]
fn the_real_line_and_the_integers_are_the_usual_calculi() {
    let f = "f(t)=t^(3)-t";
    pair(&[f, "{vec_T}=ℝ"], "@tsint(t,1,4)(f(t))", "@int(t,1,4)(f(t))", 1e-12);
    pair(&[f, "{vec_T}=ℤ"], "@tsint(t,1,4)(f(t))", "@sum(t,1,3) f(t)", 1e-12);
    pair(&[f, "{vec_T}=ℝ"], "f^({Delta})(2)", "f'(2)", 1e-12);
    pair(&[f, "{vec_T}=ℤ"], "f^({Delta})(2)", "f(3)-f(2)", 1e-12);
    truth(&["{vec_T}=ℤ", "@tsint(t,a,b)(2t)=b^(2)-b-a^(2)+a"], true);
    truth(&["{vec_T}=ℤ", "@tsint(t,a,b)(2t)=b^(2)-a^(2)"], false);
    truth(&["f(t)=t^(2)", "{vec_T}=ℤ", "f^({Delta})(t)=2t+1"], true);
    truth(&["f(t)=t^(2)", "{vec_T}=ℤ", "f^({Delta})(t)=2t"], false);
    truth(&["f(t)=t^(2)", "{vec_T}=ℝ", "f^({Delta})(t)=2t"], true);
}

#[test]
fn derivatives_on_time_scales() {
    let f = "f(t)=t^(2)";
    is(&[f, "{vec_T}=⦃1,2,4,8⦄", "f^({Delta})(2)"], 6.0, "6");
    refused(&[f, "{vec_T}=⦃1,2,4,8⦄", "f^({Delta})(8)"], "いちばん右");
    refused(&[f, "{vec_T}=⦃1,2,4,8⦄", "f^({Delta})(3)"], "点ではありません");
    is(&[f, "{vec_T}=((1)/(2))ℤ", "f^({Delta})(1)"], 2.5, r"\frac{5}{2}");
    is(&[f, "{vec_T}=2^(ℕ)", "f^({Delta})(4)"], 12.0, "12");
    let mixed = "{vec_T}=[0,2]∪[3,4]";
    is(&[f, mixed, "f^({Delta})(1)"], 2.0, "2");
    is(&[f, mixed, "f^({Delta})(2)"], 5.0, "5");
    is(&[f, mixed, "f^({Delta})(4)"], 8.0, "8");
    // 値だけの行も、画面の道で読める（分割 Δ の行を求めない）
    assert!(look(&[f, "{vec_T}=⦃1,2,4,8⦄", "f^({Delta})(2)"]).is_ok());
    // 定義のまま
    for p in ["1", "2", "3"] {
        let t = "{vec_T}=⦃1,2,3,7⦄";
        pair(&[f, t], &format!("f^({{Delta}})({p})"), &format!("((f(sigma({p}))-f({p}))/(mu({p})))"), 1e-12);
    }
    refused(&[f, "f^({Delta})(1)"], "時間尺度 𝕋 を決める行がありません");
}

#[test]
fn only_closed_sets_are_time_scales() {
    refused(&["{vec_T}=(0,1)", "@tsint(t,\"{vec_T}\")(t)"], "閉じた集合");
    refused(&["{vec_T}=[0,1)∪⦃2⦄", "@tsint(t,\"{vec_T}\")(t)"], "閉じた集合");
    refused(&["{vec_T}=((1)/(2))^(ℕ)", "@tsint(t,((1)/(4)),((1)/(2)))(t)"], "閉じた集合");
    is(&["{vec_T}=((1)/(2))^(ℕ)∪⦃0⦄", "@tsint(t,((1)/(4)),((1)/(2)))(t)"], 1.0 / 16.0, r"\frac{1}{16}");
}

#[test]
fn a_time_scale_row_shows_its_points() {
    let s = Sheet::new(&["{vec_T}=[0,1]∪⦃2,3⦄"]).scene(0);
    assert!(s.kind.contains("時間尺度"), "{}", s.kind);
    for row in ["{vec_T}=((1)/(2))ℤ", "{vec_T}=2^(ℕ)", "{vec_T}=((1)/(2))^(ℕ)∪⦃0⦄"] {
        assert!(kind(&[row]).contains("時間尺度"), "{row}");
    }
    // 有限集合の行は、今までの図
    assert!(kind(&["{vec_T}=⦃1,2,4,8⦄"]).contains("有限集合"));
    // 新しく打った行（集合の行の印のある読み）でも、ベクトルの書き間違いとして断らない
    let typed = Sheet::new(&["{vec_T}=⦃1,2,4,8⦄"]).set("line", "true").kind(0);
    assert!(typed.contains("有限集合"), "{typed}");
}

// ---- 5. q ----

#[test]
fn q_derivatives() {
    let f = "f(x)=x^(3)";
    is(&["$q=2", f, "D_(q)f(1)"], 7.0, "7");
    is(&["$q=1", f, "D_(q)f(2)"], 12.0, "12");
    is(&["g(x)=x^(2)", "D_(1/2)g(4)"], 6.0, "6");
    near(&["$q=1", "f(x)= sin x", "D_(q)f(0)"], 1.0, 1e-12);
    // 0 での値は f′(0)
    near(&["$q=0.5", "f(x)=e^(3x)", "D_(q)f(0)"], 3.0, 1e-12);
    pair(&["$q=0.7", "f(x)= sin x"], "D_(q)f(2)", "((f(2q)-f(2))/((q-1)2))", 1e-12);
    truth(&[f, "D_(q)f(x)=(1+q+q^(2))x^(2)"], true);
    truth(&[f, "D_(q)f(x)=(1+q)x^(2)"], false);
    // 積の微分は、片方の点が q 倍にずれる
    let g = "g(x)=x^(2)+1";
    truth(&[f, g, "D_(q)(f(x)g(x))=f(qx)D_(q)g(x)+g(x)D_(q)f(x)"], true);
    truth(&[f, g, "D_(q)(f(x)g(x))=f(x)D_(q)g(x)+g(x)D_(q)f(x)"], false);
    // q → 1
    is(&["f(x)= sin x", "@lim(q,1) D_(q)f(2)"], 2f64.cos(), r"\cos 2");
    // 数の添字は、今までどおり引数の番号
    near(&["f(x,y)=xy^(2)", "@pdiff(2) f(1,3)"], 6.0, 1e-12);
}

#[test]
fn q_numbers() {
    is(&["$q=2", "@class(5,q)"], 31.0, "31");
    is(&["$q=1", "@class(5,q)"], 5.0, "5");
    is(&["$q=2", "@class(4,q)!"], 315.0, "315");
    is(&["$q=1", "@class(4,q)!"], 24.0, "24");
    is(&["@qnum(4,1/2)"], 1.875, r"\frac{15}{8}");
    is(&["$q=2", "@qbinom(4,2,q)"], 35.0, "35");
    is(&["$q=1", "@qbinom(7,3,q)"], 35.0, "35");
    truth(&["@qnum(3,q)=1+q+q^(2)"], true);
    truth(&["@qnum(3,q)=1+q+q^(3)"], false);
    truth(&["@class(n+1,q)=q @class(n,q)+1"], true);
    truth(&["@class(n+1,q)=q @class(n,q)+2"], false);
    // 決めた関係の名前なら、今までどおり同値類
    assert!(kind(&["R=⦃(x,y)∣x-y∈ℤ⦄", "@class(((1)/(2)),R)"]).contains("類"));
}

#[test]
fn jackson_integrals() {
    is(&["$q=0.5", "@qint(x,q,0,1)(x)"], 2.0 / 3.0, r"\frac{2}{3}");
    is(&["@qint(x,1/2,0,2)(x^(2))"], 32.0 / 7.0, r"\frac{32}{7}");
    is(&["@qint(x,1/2,1,2)(x)"], 2.0, "2");
    is(&["@qint(t,1/4,0,1)(sqrt(t))"], 6.0 / 7.0, r"\frac{6}{7}");
    truth(&["@qint(x,q,0,1)(x)=((1)/(1+q))"], true);
    truth(&["@qint(x,q,0,1)(x)=((1)/(2))"], false);
    truth(&["@qint(x,q,0,a)(x^(2))=((a^(3))/(1+q+q^(2)))"], true);
    // 定義のまま
    pair(&["$q=0.5"], "@qint(x,q,0,2)(e^(x))", "(1-q)2 @sum(k,0,∞) q^(k)e^(2q^(k))", 1e-10);
    pair(&["$q=0.8"], "@qint(x,q,0,1)(cos(x))", "(1-q) @sum(k,0,∞) q^(k)cos(q^(k))", 1e-10);
    // q = 1 はふつうの積分。q > 1・1/x・1 に近すぎる q は断る
    near(&["$q=1", "@qint(x,q,0,1)(e^(x))"], E - 1.0, 1e-12);
    refused(&["$q=2", "@qint(x,q,0,1)(x)"], "0 < q < 1");
    refused(&["$q=0.5", "@qint(x,q,0,1)(((1)/(x)))"], "収束しません");
    refused(&["$q=0.999", "@qint(x,q,0,1)(e^(x))"], "計算が大きすぎます");
}

// ---- 6. 分数階 ----

#[test]
fn fractional_powers() {
    let root = PI.sqrt();
    near(&["g(x)=D^(1/2)x", "g(1)"], 2.0 / root, 1e-12);
    near(&["g(x)=D^(1/2)5", "g(4)"], 5.0 / (4.0 * PI).sqrt(), 1e-12);
    near(&["g(x)= @capd(1/2) 5", "g(4)"], 0.0, 1e-12);
    let f = "f(x)=x^(2)";
    near(&[f, "D^(1/2)f(4)"], 64.0 / (3.0 * root), 1e-12);
    near(&[f, "(D^(1/2)f)(4)"], 64.0 / (3.0 * root), 1e-12);
    near(&[f, "@capd(1/2) f(4)"], 64.0 / (3.0 * root), 1e-12);
    near(&[f, "D^(3/2)f(1)"], 4.0 / root, 1e-12);
    // 階数 3/2 の x: リーマン–リウヴィルは 1/√(πx)、カプートは 0
    near(&["f(x)=x", "D^(3/2)f(1)"], 1.0 / root, 1e-12);
    near(&["f(x)=x", "@capd(3/2) f(1)"], 0.0, 1e-12);
    // √x を半分微分すると定数 Γ(3/2)
    near(&["f(x)=sqrt(x)", "D^(1/2)f(3)"], root / 2.0, 1e-12);
    // 始まりの点を 1 に
    near(&["$a=1", f, "@fracd(1/2,a,x) f(2)"], 23.0 / (3.0 * root), 1e-12);
    // 階数のスライダー（ギリシャ文字）
    near(&["$alpha=0.5", f, "D^({alpha})f(1)"], 8.0 / (3.0 * root), 1e-12);
    near(&["$alpha=1", f, "D^({alpha})f(3)"], 6.0, 1e-12);
    near(&["$alpha=0", f, "D^({alpha})f(3)"], 9.0, 1e-12);
    near(&["$alpha=2", "f(x)=x^(4)", "D^({alpha})f(3)"], 108.0, 1e-12);
}

#[test]
fn fractional_exponentials() {
    // D^{1/2}e^x = 1/√(πx) + e^x erf √x
    let erf1 = 0.842_700_792_949_714_9;
    near(&["f(x)=e^(x)", "D^(1/2)f(1)"], 1.0 / PI.sqrt() + E * erf1, 1e-12);
    near(&["f(x)=e^(x)", "@capd(1/2) f(1)"], E * erf1, 1e-12);
    near(&["f(x)=e^(x)", "I^(1/2)f(1)"], E * erf1, 1e-12);
    // −∞ から: e^{2x} は √2 倍、sin は位相が π/4 進む
    near(&["f(x)=e^(2x)", "@fracd(1/2,-∞,x) f(0)"], 2f64.sqrt(), 1e-12);
    near(&["f(x)= sin x", "@fracd(1/2,-∞,x) f(0)"], (PI / 4.0).sin(), 1e-12);
    refused(&["f(x)=e^(-x)", "@fracd(1/2,-∞,x) f(0)"], "−∞");
    refused(&["f(x)=x^(2)", "@fracd(1/2,-∞,x) f(0)"], "−∞");
}

#[test]
fn fractional_operators_agree_with_their_definitions() {
    let gamma = |b: &str| format!("((1)/(gamma({b})))");
    for f in [" sin x", "((1)/(1+x))", "e^(-x)", "x^(2) cos x"] {
        let def = format!("f(x)={f}");
        let d = [def.as_str()];
        // 積分の定義
        pair(&d, "I^(1/2)f(2)", &format!("{} @int(t,0,2)(((f(t))/(sqrt(2-t))))", gamma("1/2")), 1e-6);
        // カプート: 導関数の積分
        pair(&d, "@capd(1/2) f(2)", &format!("{} @int(t,0,2)(((f'(t))/(sqrt(2-t))))", gamma("1/2")), 1e-6);
        // リーマン–リウヴィルは、カプートに f(0)x^{-1/2}/Γ(1/2) を足したもの
        pair(&d, "D^(1/2)f(2)", &format!("@capd(1/2) f(2)+f(0)2^(-1/2){}", gamma("1/2")), 1e-8);
        // グリュンワルト–レトニコフの和から出した値も同じ
        pair(&d, "@glfd(1/2) f(2)", "D^(1/2)f(2)", 1e-5);
    }
    // ほかの階数
    pair(&["f(x)=cos x"], "I^(0.3)f(1)", &format!("{} @int(t,0,1)((1-t)^(-0.7) cos t)", gamma("0.3")), 1e-4);
    pair(&["f(x)=cos x"], "@glfd(1.4) f(1)", "D^(1.4)f(1)", 1e-4);
    // 定義の差分の商（h = 1/150）は、刻みの分だけ違う
    pair(&["f(x)=x^(2)"], "D^(1/2)f(1)", "150^(1/2) @sum(k,0,150) (-1)^(k) nCr(1/2,k) f(1-k/150)", 5e-3);
}

#[test]
fn half_twice_is_one() {
    truth(&["f(x)=x^(2)", "I^(1/2)I^(1/2)f(x)=((x^(3))/(3))"], true);
    near(&["f(x)=x^(2)", "I^(1/2)I^(1/2)f(2)"], 8.0 / 3.0, 1e-12);
    near(&["f(x)= sin x", "I^(1/2)I^(1/2)f(2)"], 1.0 - 2f64.cos(), 1e-7);
    near(&["f(x)= sin x", "D^(1/2)D^(1/2)f(1)"], 1f64.cos(), 1e-6);
    // 成り立たない式を「真」にしない
    assert!(!kind(&["f(x)=x^(2)", "I^(1/2)I^(1/2)f(x)=((x^(3))/(2))"]).contains("成り立つ"));
}

#[test]
fn the_start_is_always_said() {
    let r = run(&["f(x)=x^(2)", "D^(1/2)f(4)"]).reading;
    assert!(r.contains("始まりの点は}\\ a=0") && r.contains("書いていない"), "{r}");
    let r = run(&["$a=1", "f(x)=x^(2)", "@fracd(1/2,a,x) f(2)"]).reading;
    assert!(r.contains("始まりの点は}\\ a=a") && !r.contains("書いていない"), "{r}");
    // 数値の答えには、誤差の見積もり
    assert!(kind(&["f(x)= sin x", "D^(1/2)f(1)"]).contains("誤差の見積もり"));
    // 階数のスライダーを動かしても、行の文の長さがほとんど変わらない（画面の下の行をずらさない）
    let long: Vec<usize> = ["0", "0.01", "0.3", "0.77", "1"].iter().map(|a| kind(&[&format!("$alpha={a}"), "f(x)= sin x", "y=D^({alpha})f(x)"]).chars().count()).collect();
    assert!(long.iter().max().unwrap() - long.iter().min().unwrap() <= 4, "{long:?}");
}

#[test]
fn impossible_fractional_integrals_are_refused() {
    refused(&["g(x)=D^(1/2)((1)/(x))", "g(1)"], "有限になりません");
    refused(&["g(x)= @capd(1/2) x^(-1/2)", "g(1)"], "有限になりません");
    refused(&["f(x)= sin (900x)", "D^(1/2)f(9)"], "計算が大きすぎます");
    near(&["f(x)= sin (30x)", "I^(1/2)I^(1/2)f(2)"], (1.0 - 60f64.cos()) / 30.0, 1e-3);
    // 始まりの点より左には、値が無い
    let v = run(&["f(x)=x^(2)", "@fracd(1/2,3,x) f(2)"]).value;
    assert!(v.as_ref().map_or(true, |v| v.is_nan()), "{v:?}");
}

#[test]
fn letters_the_user_defines_come_first() {
    near(&["$D=4", "D^(1/2)"], 2.0, 1e-12);
    near(&["$D=4", "$k=3", "D^(1/2)k"], 6.0, 1e-12);
    near(&["$I=4", "$k=3", "I^(1/2)k"], 6.0, 1e-12);
    // 行列の D^2・D^(-1)・単位行列 I
    assert_eq!(run(&["D=⟦2,0;0,3⟧", "D^(2)"]).exact, r"\begin{pmatrix}4 & 0\\0 & 9\end{pmatrix}");
    assert_eq!(run(&["D=⟦2,0;0,4⟧", "D^(-1)"]).exact, r"\begin{pmatrix}\frac{1}{2} & 0\\0 & \frac{1}{4}\end{pmatrix}");
    assert_eq!(run(&["A=⟦2,0;0,4⟧", "A+I"]).exact, r"\begin{pmatrix}3 & 0\\0 & 5\end{pmatrix}");
    // 決めていない D の D^2 f(3) は、2 回の微分の値（文書 41 の CG2。f'' と同じ）
    near(&["f(x)=x^(3)", "D^(2)f(3)"], 18.0, 1e-12);
    near(&["f(x)=x^(3)", "D^(2)f(3)+1"], 19.0, 1e-12);
    // q のスライダーと、値の q
    near(&["$sigma=2", "{vec_T}=ℤ", "sigma(3)"], 6.0, 1e-12);
}

#[test]
fn the_order_slides_from_a_function_to_its_derivative() {
    // α を 0 から 1 へ: 同じ点の値が f から f′ へ続けて動く
    let at = |a: f64| run(&[&format!("$alpha={a}"), "f(x)=x^(2)", "D^({alpha})f(1)"]).value.unwrap();
    let v: Vec<f64> = (0..=20).map(|k| at(f64::from(k) / 20.0)).collect();
    assert!((v[0] - 1.0).abs() < 1e-12 && (v[20] - 2.0).abs() < 1e-12);
    assert!(v.windows(2).all(|w| (w[1] - w[0]).abs() < 0.1), "{v:?}");
    // 曲線として描ける
    match Sheet::new(&["f(x)=x^(2)", "y=D^({alpha})f(x)"]).param("alpha", 0.5).read(1).map(|l| l.plot) {
        Ok(Plot::Explicit { .. }) => {}
        p => panic!("{:?}", p.map(|p| p.kind_label())),
    }
}

/// 引数が 2 つ以上の座標の関数の ∇f(…) は、番号の文字が入っていても点での勾配（差分にしない）
#[test]
fn a_gradient_at_an_indexed_point_is_not_a_difference() {
    let f = "f(x,y)=x^(2)y+y^(2)";
    // ∇f = (2xy, x² + 2y)、Δf = 2y + 2
    is(&[f, "G(k)=@lap f(k,2)", "G(1)"], 6.0, "6");
    is(&[f, "p_(n)=(n,2)", "( @grad f(p_(3)))*(1,0)"], 12.0, "12");
    is(&[f, "V(p)=( @grad f(p))*(0,1)", "V((1,2))"], 5.0, "5");
    // 番号の文字で決めた関数・引数が 1 つの関数は、今までどおり差分
    is(&["g(n)=n^(2)", "@grad g(3)"], 5.0, "5");
    assert!(run(&["f(m,n)=m n", "@lap f(m,n)"]).value.is_err());
}

/// 折れ目・とびのある関数の分数階の微積分は、折れ目で分けて厳密に（文書 41 の CG9）。答えは定義の積分を手で分けたもの
#[test]
fn fractional_calculus_of_functions_with_kinks() {
    let f = "f(x)=abs(x-1)";
    let root = 2f64.sqrt();
    // 1/Γ(1/2) ∫_0^2 (2−t)^(−1/2)|t−1| dt = (8 − 2√2)/(3√π)
    let want = (8.0 - 2.0 * root) / (3.0 * PI.sqrt());
    near(&[f, "I^(1/2)f(2)"], want, 1e-13);
    pair(&[f], "I^(1/2)f(2)", "((1)/( gamma (1/2))) @int(t,0,2)((2-t)^(-1/2)f(t))", 1e-9);
    // D^(1/2)f = f(0)/√(πx) + カプート
    near(&[f, "D^(1/2)f(2)"], (4.0 - 1.5 * root) / PI.sqrt(), 1e-13);
    near(&[f, "@capd(1/2) f(2)"], (4.0 - 2.0 * root) / PI.sqrt(), 1e-13);
    // 定義の和（別の道）とも合う
    pair(&[f], "D^(1/2)f(2)", "@glfd(1/2) f(2)", 1e-4);
    // 折れ目の手前では、折れ目の先は入らない: |x − 1| = 1 − x
    pair(&[f, "g(x)=1-x"], "D^(1/2)f(((1)/(3)))", "D^(1/2)g(((1)/(3)))", 1e-13);
    // 折れ目 2 つ・スライダーの場所・場合分け・最大
    pair(&["f(x)=abs(x^(2)-3x+2)"], "I^(1/2)f(3)", "((1)/( gamma (1/2))) @int(t,0,3)((3-t)^(-1/2)f(t))", 1e-8);
    near(&["$a=1", "f(x)=abs(x-a)", "I^(1/2)f(2)"], want, 1e-13);
    // 1/√π (∫_0^1 t(2−t)^(−1/2) dt + 3∫_1^2 (2−t)^(−1/2) dt) = (8√2 + 8)/(3√π)
    near(&["f(x)=@cases(x,x<1;3,x>=1)", "I^(1/2)f(2)"], (8.0 * root + 8.0) / (3.0 * PI.sqrt()), 1e-13);
    // 1/√π (2∫_0^2 (3−t)^(−1/2) dt + ∫_2^3 t(3−t)^(−1/2) dt) = 1/√π (4√3 + 4/3)
    near(&["f(x)=max(x,2)", "I^(1/2)f(3)"], (4.0 * 3f64.sqrt() + 4.0 / 3.0) / PI.sqrt(), 1e-13);
    // べきと指数の積も、折れ目の先から求積する（値は、定義の積分）
    pair(&["f(x)=abs(x-1)e^(x)"], "I^(1/2)f(2)", "((1)/( gamma (1/2))) @int(t,0,2)((2-t)^(-1/2)f(t))", 1e-8);
}

/// カプートの微分は、f がとぶ・折れる所を黙って落とさない（前は |x − 1| の 3/2 階を 0 と答えた）
#[test]
fn caputo_refuses_a_jump_it_cannot_see() {
    refused(&["f(x)=abs(x-1)", "@capd(3/2) f(2)"], "とぶ");
    refused(&["f(x)=@cases(x,x<1;3,x>=1)", "@capd(1/2) f(2)"], "とぶ");
    // 導関数もつながる 3/2 階は計算できる: f = (x−1)|x−1|、f″ = 2 sign(x−1)、I^(1/2) は 2/√π (−2√2 + 4)
    near(&["f(x)=(x-1)abs(x-1)", "@capd(3/2) f(2)"], 2.0 * (4.0 - 2.0 * 2f64.sqrt()) / PI.sqrt(), 1e-12);
}

/// ∞ までの q 積分（文書 41 の CG9）
#[test]
fn jackson_integrals_to_infinity() {
    // (1−q)Σ_{k≥1} q^(−k)·q^(2k) = q
    is(&["$q=0.5", "@qint(x,q,1,∞)(((1)/(x^(2))))"], 0.5, "0.5");
    truth(&["$q=0.5", "@qint(x,q,1,∞)(((1)/(x^(2))))=q"], true);
    truth(&["$q=0.5", "@qint(x,q,1,∞)(((1)/(x^(2))))=1"], false);
    // 定義の和（k ≥ 0 と k < 0 に分けて）
    let sums = |f: &str, g: &str| format!("(1-q)(@sum(k,0,∞) q^(k){f}+@sum(k,1,40) q^(-k){g})");
    pair(&["$q=0.5"], "@qint(x,q,0,∞)(e^(-x))", &sums("e^(-q^(k))", "e^(-q^(-k))"), 1e-9);
    pair(&["$q=0.5"], "@qint(x,q,0,∞)(((1)/(1+x^(2))))", &sums("((1)/(1+q^(2k)))", "((1)/(1+q^(-2k)))"), 1e-9);
    // 偶関数なら、−∞ からは 2 倍
    pair(&["$q=0.5"], "@qint(x,q,-∞,∞)(e^(-x^(2)))", "2 @qint(x,q,0,∞)(e^(-x^(2)))", 1e-12);
    // 項が 0 に近づかないものは、値を出さない
    assert!(run(&["$q=0.5", "@qint(x,q,0,∞)(((1)/(1+x)))"]).value.is_err());
    assert!(run(&["$q=0.5", "@qint(x,q,0,∞)(1)"]).value.is_err());
    refused(&["@qint(x,q,1,∞)(((1)/(x^(2))))"], "スライダー");
}

/// q^ℤ の全体の上の積分と、直に書いた集合（文書 41 の CG9）
#[test]
fn integrals_over_all_integer_powers() {
    // Σ_{k∈ℤ} (2−1)2^k/(1+4^k)
    let long = "@sum(k,0,∞) ((2^(k))/(1+4^(k)))+@sum(k,1,∞) ((2^(-k))/(1+4^(-k)))";
    pair(&[], "@tsint(t,\"2^(ℤ)\")(((1)/(1+t^(2))))", long, 1e-9);
    // 1/2 の並びは、同じ点の集まり
    pair(&[], "@tsint(t,\"(((1)/(2)))^(ℤ)\")(((1)/(1+t^(2))))", "@tsint(t,\"2^(ℤ)\")(((1)/(1+t^(2))))", 1e-12);
    // 0 を書いても同じ。𝕋 の行と、0 から ∞ までの端でも同じ
    pair(&["{vec_T}=2^(ℤ)∪⦃0⦄"], "@tsint(t,\"{vec_T}\")(((1)/(1+t^(2))))", "@tsint(t,0,∞)(((1)/(1+t^(2))))", 1e-12);
    assert!(kind(&["@tsint(t,\"3^(ℤ)\")(e^(-t))"]).contains("0 も入れて"));
    // 発散するものは、値を出さない
    assert!(run(&["@tsint(t,\"2^(ℤ)\")(((1)/(t)))"]).value.is_err());
    // 積分の下に直に書いた集合の ℤ を、行の論理の記号と読まない
    is(&["@tsint(t,\"2ℤ∩[0,4]\")(t)"], 4.0, "4");
    assert!(!kind(&["@tsint(t,\"2ℤ∩[0,4]\")(t)"]).contains("条件"));
}
