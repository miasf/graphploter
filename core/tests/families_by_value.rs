//! 下付きの文字が番号でなく、実数・点で決まる関数の族: $\gamma_a(t)=e_1\cos t+v(a)\sin t$・$g_v(t)=\frac{f(tv)-f(0)}t$。
//! 値が分かればその値の関数、分からなければ、足すもの（スライダー・ベクトル）を言う。番号の段の列は、今までどおり。

#[path = "common/view.rs"]
mod view;

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact_eval;
use view::Sheet;

/// 媒介変数の曲線の、t での点（次元 `dims` の空間）
fn curve(rows: &[&str], sliders: &[(&str, f64)], k: usize, dims: usize) -> Result<String, String> {
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[k].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let look = graph_core::views::look(&own[0], &params, &Space::basic(dims, [0, 1, 2], vec![0.0; dims]), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], false, "")?;
    match look.plot {
        Plot::Scene(s) => Err(format!("絵: {}", s.kind)),
        p => Ok(format!("{} | {}", look.kind, p.kind_label())),
    }
}

fn value(rows: &[&str], sliders: &[(&str, f64)], row: &str) -> String {
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let e = exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
    if e.status() == 1 { e.latex() } else { format!("誤り: {}", e.reason()) }
}

#[test]
fn a_letter_that_is_not_an_index_moves_a_family_of_curves() {
    let v = "v(a)=e_2 cos a+e_3 sin a";
    let g = "{gamma}_(a)(t)=e_1 cos t+v(a) sin t";
    // スライダーがあれば、その値の曲線
    for (n, dims) in [(3.0, 3), (4.0, 4), (4.0, 3), (6.0, 6)] {
        let kind = curve(&[v, g], &[("n", n), ("a", 0.5)], 1, dims).unwrap();
        assert!(kind.contains("γ_a の定義（曲線 gamma_a(t)）") && kind.contains(&format!("{n} 成分")) && kind.contains("媒介変数表示の曲線"), "n = {n}, {dims} 次元: {kind}");
        assert_eq!(kind.contains("いつも 0"), (dims as f64) < n, "{kind}");
    }
    // 名前・文字・成分の番号を変えても。画面に無い成分が 0 でなければ、描ける次元を言う
    let rows = ["w(b)=e_2 cos b+e_4 sin b", "c_(b)(s)=e_1 cos s+w(b) sin s"];
    assert!(curve(&rows, &[("n", 5.0), ("b", 0.5)], 1, 5).unwrap().contains("c_b の定義"));
    assert!(curve(&rows, &[("n", 5.0), ("b", 0.5)], 1, 3).unwrap_err().contains("次元を 5 に"));
    // 値も同じ大きさ・同じ a
    assert_eq!(value(&[v, g], &[("n", 4.0), ("a", 0.0)], "{gamma}_(a)(0)"), "\\left(1,0,0,0\\right)");
    assert_eq!(value(&[v, g], &[("n", 4.0), ("a", 0.0)], "{gamma}_( pi/2)( pi/2)"), "\\left(0,0,1,0\\right)");
    // スライダーが無ければ、足すボタン。組の成分を並べて書いても、数の関数でも
    for (row, letter) in [(g, "a"), ("c_(b)(t)=(cos t,b sin t)", "b"), ("f_(a)(x)=ax^(2)", "a"), ("c_(n)(t)=(cos nt,sin t)", "n")] {
        let s = Sheet::new(&[v, row]).scene(1);
        assert_eq!(s.kind, format!("{letter} ごとの関数"), "{row}");
        assert!(s.actions[0].label.starts_with(&format!("{letter} をスライダー")), "{row}");
    }
}

#[test]
fn the_function_at_the_value_of_the_letter() {
    let xs = [-2.0, 0.5, 1.5];
    let close = |got: Vec<f64>, want: &dyn Fn(f64) -> f64| got.iter().zip(xs).all(|(g, x)| (g - want(x)).abs() < 1e-12);
    assert!(close(Sheet::new(&["f_(a)(x)=ax^(2)"]).param("a", 3.0).graph(0, &xs), &|x| 3.0 * x * x));
    assert!(close(Sheet::new(&["p_(A)(t)=@det(tI-A)", "A=⟦1,2;3,4⟧"]).graph(0, &xs), &|t| t * t - 5.0 * t - 2.0));
    let kept = Sheet::new(&["f_(a)(x)= @cases(ax,0<=x<=2)"]).param("a", 3.0).graph(0, &xs);
    assert!(kept[0].is_nan() && kept[1] == 1.5 && kept[2] == 4.5, "{kept:?}");
    // ほかの行で、別の値を入れて使う
    assert_eq!(value(&["f_(a)(x)=ax^(2)"], &[("a", 3.0)], "f_(5)(2)"), "20");
}

#[test]
fn numbered_stages_stay_as_they_were() {
    // 番号の文字の数の列・番号の範囲を書いた列・漸化式
    assert!(Sheet::new(&["f_(n)(x)=x^(n)"]).scene(0).kind.contains("n = 1〜8"));
    assert!(Sheet::new(&["f_(k)(x)=x^(k)"]).param("k", 3.0).scene(0).kind.contains("k = 1〜3"));
    let ranged = "r_(j)(t)= @cases((-1)^(floor(2^(j)t)),0<=t<1, 1<=j<=n)";
    assert!(Sheet::new(&[ranged]).param("n", 4.0).scene(0).kind.contains("j = 1〜4"));
    assert!(Sheet::new(&["F_(n+1)(x)=F_(n)(x)/2+x", "F_0(x)=x"]).scene(0).kind.contains("関数の列"));
}

#[test]
fn a_family_by_a_vector() {
    let f = "f(x)= @max(i∈ℤ∩[1,n]) x_(i)";
    let g = "g_(v)(t)=((f(tv)-f(0))/(t))";
    // 決まっていないベクトルは、名前と成分の数を言う（関数の中の文字 x の誤りは出さない）
    assert_eq!(Sheet::new(&[f, g]).param("n", 3.0).error(1), "v（3 成分のベクトル）を決めてください");
    assert_eq!(Sheet::new(&["h(y)= @sum(k,1,5) y_(k)^(2)", "q_(w)(s)=h(sw)"]).error(1), "w（5 成分のベクトル）を決めてください");
    assert_eq!(Sheet::new(&[f, "h(t)=f(tv)"]).param("n", 4.0).error(1), "v（4 成分のベクトル）を決めてください");
    // v の行が前でも後ろでも、t の関数: t > 0 で max v、t < 0 で min v、t = 0 は値が無い
    for rows in [[f, "v=(1,0,-3)", g], [f, g, "v=(1,0,-3)"], [g, "v=(1,0,-3)", f]] {
        let k = rows.iter().position(|r| *r == g).unwrap();
        let s = Sheet::new(&rows).param("n", 3.0);
        assert!(s.kind(k).starts_with("g_v の定義"), "{}", s.kind(k));
        let ys = s.graph(k, &[-2.0, -0.5, 0.0, 0.5, 4.0]);
        assert!(ys[2].is_nan(), "{ys:?}");
        assert_eq!([ys[0], ys[1], ys[3], ys[4]], [-3.0, -3.0, 1.0, 1.0], "{rows:?}");
        let v = |row: &str| value(&rows, &[("n", 3.0)], row);
        assert_eq!([v("g_(v)(2)"), v("g_(v)(-2)"), v(" @lim(t,0,1) g_(v)(t)"), v(" @lim(t,0,-1) g_(v)(t)")], ["1", "-3", "1", "-3"].map(String::from));
    }
    // 別のベクトルを入れた使い方は、v の値で決めない
    assert_eq!(value(&[f, "v=(1,0,-3)", g, "w=(2,0,0)"], &[("n", 3.0)], "g_(w)(2)"), "2");
    // 数を受ける関数に渡す文字は、数のまま
    assert_eq!(Sheet::new(&["f(x)=x^(2)", "g_(v)(t)=f(tv)"]).scene(1).kind, "v ごとの関数");
}

#[test]
fn letters_that_cannot_be_sliders_and_points_of_the_wrong_size() {
    // θ はスライダーにできないので、別の文字を入れた 1 つを描くボタン
    let s = Sheet::new(&["c_(theta)(t)=(t cos theta ,t sin theta )"]).scene(0);
    assert!(s.actions[0].label.contains("a をスライダーにして c_a を描く"), "{}", s.actions[0].label);
    assert!(Sheet::new(&["c_(theta)(t)=(t cos theta ,t sin theta )", "c_(a)(t)"]).param("a", 1.0).kind(1).contains("曲線"));
    // 3 成分を使う f に、2 成分の点
    let f = "f(x)= @max(i∈ℤ∩[1,n]) x_(i)";
    for row in ["f(w)", "f((2,5))", "g_(w)(t)=f(tw)"] {
        let e = Sheet::new(&["w=(2,5)", f, row]).param("n", 3.0).error(2);
        assert!(e.contains("3 成分の点を渡してください"), "{row}: {e}");
    }
    assert_eq!(value(&["w=(2,5)", f], &[("n", 2.0)], "f(w)"), "5");
    // 組に掛ける文字は数
    assert_eq!(value(&[f, "h(t)=f((1,1,1)+t(0,0,1))"], &[("n", 3.0)], "h(2)"), "3");
    // 引数だけの式を渡す d(a,b)=N(a-b) は、使う行がまだ無くても、一般の定義
    let d = ["d(a,b)=N(a-b)", "N(x)= @max(i∈ℤ∩[1,n]) abs(x_(i))"];
    assert!(Sheet::new(&d).param("n", 3.0).kind(0).starts_with("d(a, b) の定義"));
    assert_eq!(value(&d, &[("n", 3.0)], "d((1,2,3),(0,0,7))"), "4");
}
