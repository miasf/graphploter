//! 誤差の図と傾き（文書 30 の DF5。`core/src/views/convergence.rs`）のテスト。答えは手で計算したもの。
//! 行の文は `latexToText` の出力
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{ErrorCurve, ErrorPlot, Scene};
use view::Sheet;

/// 行の絵（⚙ を入れたもの）。重ねた絵か、機能の絵
fn drawn(s: &Sheet, k: usize) -> Scene {
    let l = s.clone().set("err", true).read(k).unwrap_or_else(|e| panic!("誤り: {e}"));
    l.over.unwrap_or_else(|| match l.plot {
        graph_core::equation::Plot::Scene(s) => *s,
        p => panic!("絵が無い: {}", p.kind_label()),
    })
}

/// 最後の行の絵
fn last(rows: &[&str], set: impl Fn(Sheet) -> Sheet) -> Scene {
    drawn(&set(Sheet::new(rows)), rows.len() - 1)
}

fn told(s: &Scene) -> String {
    s.notes.join("\n")
}

#[track_caller]
fn plot(s: &Scene) -> &ErrorPlot {
    s.errors.as_ref().unwrap_or_else(|| panic!("誤差の図が無い: {}", told(s)))
}

#[track_caller]
fn close(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: {a}（答えは {b}）");
}

/// 次数と、誤差 ≈ C·h^p（番号なら C/n^p）の C
#[track_caller]
fn power(s: &Scene, c: &ErrorCurve, p: f64, constant: f64) {
    let order = c.order.unwrap_or_else(|| panic!("次数が無い: {}", told(s)));
    close(order, p, 0.03, &format!("次数（{}）", told(s)));
    let (_, base) = c.fit.unwrap();
    // 傾きのずれは C にも出るので、使った範囲の真ん中の誤差で比べる
    let (a, b) = c.range.unwrap();
    let mid = 0.5 * (a.log10() + b.log10());
    let slope = c.fit.unwrap().0;
    let sign = slope.signum();
    close(slope * mid + base, constant.log10() + sign * p * mid, 0.03, &format!("誤差の大きさ（{}）", told(s)));
}

const PLAIN: fn(Sheet) -> Sheet = |s| s;

#[test]
fn difference_quotients() {
    let h = |s: Sheet| s.param("h", 0.1);
    // 前進差分: h f″/2 = −h sin(1)/2
    let s = last(&["((sin (1+h)- sin 1)/(h))"], h);
    power(&s, &plot(&s).curves[0], 1.0, 1f64.sin() / 2.0);
    close(plot(&s).truth[0], 1f64.cos(), 1e-15, "cos 1");
    assert_eq!((plot(&s).across.as_str(), plot(&s).step, plot(&s).now), ("h", true, Some(0.1)));
    // 中心差分: h² f‴/6
    let s = last(&["f(x)=e^(x)", "((f(h)-f(-h))/(2h))"], h);
    power(&s, &plot(&s).curves[0], 2.0, 1.0 / 6.0);
    // 2 階の差分: h² f⁗/12
    let s = last(&["f(x)=cos x", "((f(1+h)-2f(1)+f(1-h))/(h^(2)))"], h);
    power(&s, &plot(&s).curves[0], 2.0, 1f64.cos() / 12.0);
    // 引数に刻みを書いた関数・y = … の行・極限の行
    for row in ["D(h)=((e^(h)-1)/(h))", "y=((e^(x)-1)/(x))", "@lim(h,0) ((e^(h)-1)/(h))"] {
        let s = last(&[row], PLAIN);
        power(&s, &plot(&s).curves[0], 1.0, 0.5);
        close(plot(&s).truth[0], 1.0, 1e-15, row);
    }
    // 名前を付けた行・刻みの名前が違うとき
    let s = last(&["A=(((1+{delta})^(3)-1)/({delta}))"], |s| s.param("delta", 0.5));
    power(&s, &plot(&s).curves[0], 1.0, 3.0);
    // 0 でない所へ近づく極限: (x² − 4)/(x − 2) = x + 2 なので、誤差は x − 2 そのもの
    let s = last(&["@lim(x,2) ((x^(2)-4)/(x-2))"], PLAIN);
    power(&s, &plot(&s).curves[0], 1.0, 1.0);
}

#[test]
fn small_steps_are_rounding() {
    let s = last(&["((sin (1+h)- sin 1)/(h))"], |s| s.param("h", 0.1));
    let c = &plot(&s).curves[0];
    // 丸め ε/h が h と同じ大きさになるのは h ≈ 10⁻⁸
    for (x, l) in c.xs.iter().zip(&c.levels) {
        if *x >= 1e-7 {
            assert!(*l <= 1, "h = {x} は数えられる点のはず: {l}（{}）", told(&s));
        }
        if *x <= 1e-9 {
            assert!(matches!(l, 2..=4), "h = {x} は丸めのはず: {l}（{}）", told(&s));
        }
    }
    assert!(c.levels.contains(&3) && told(&s).contains("丸めの影響が増えていきます"), "{}", told(&s));
    assert!(c.range.unwrap().0 >= 1e-8, "{:?}", c.range);
    // 2 階の差分は ε/h² なので、もっと早い（10⁻⁴ ほど）
    let s = last(&["((e^(h)-2+e^(-h))/(h^(2)))"], |s| s.param("h", 0.1));
    let c = &plot(&s).curves[0];
    let first = c.xs.iter().zip(&c.levels).find(|(_, l)| **l >= 2).unwrap().0;
    assert!((1e-5..1e-3).contains(first), "{first}（{}）", told(&s));
    power(&s, c, 2.0, 1.0 / 12.0);
}

#[test]
fn sums_of_an_integral() {
    let rows = &["f(x)=x^(2)", "@int(x,0,1)(f(x))"];
    let s = last(rows, |s| s.set("errRules", "left,right,mid,trap"));
    let p = plot(&s);
    assert_eq!(p.curves.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["左端", "右端", "真ん中", "台形則"]);
    assert_eq!(p.across, "|Δ|");
    power(&s, &p.curves[0], 1.0, 0.5);
    power(&s, &p.curves[1], 1.0, 0.5);
    power(&s, &p.curves[2], 2.0, 1.0 / 12.0);
    power(&s, &p.curves[3], 2.0, 1.0 / 6.0);
    close(p.truth[0], 1.0 / 3.0, 1e-15, "積分");
    // 何も選ばなければ 3 本
    assert_eq!(plot(&last(rows, PLAIN)).curves.len(), 3);
    // シンプソン則: x⁴ で |Δ|⁴·24/(180·16)
    let s = last(&["@int(x,0,1)(x^(4))"], |s| s.set("errRules", "simpson"));
    power(&s, &plot(&s).curves[0], 4.0, 1.0 / 120.0);
    // 3 次式までは、ちょうど（丸めだけ）
    let s = last(&["@int(x,0,2)(x^(3))"], |s| s.set("errRules", "simpson"));
    assert!(plot(&s).curves[0].levels.iter().all(|l| *l >= 2), "{:?}（{}）", plot(&s).curves[0].levels, told(&s));
    assert!(told(&s).contains("次数を決められません") || told(&s).contains("ちょうど 0"), "{}", told(&s));
    // 端で傾きが ∞ の √x は、真ん中の点でも 2 次にならない（1.5 次）
    let s = last(&["@int(x,0,1)(sqrt(x))"], |s| s.set("errRules", "mid"));
    close(plot(&s).curves[0].order.unwrap(), 1.5, 0.03, "√x");
}

#[test]
fn points_and_complex_values() {
    // e^{ih} の差分の商 → i。誤差の大きさは h/2
    let s = last(&["((e^(i h)-1)/(h))"], |s| s.param("h", 0.1));
    assert_eq!(plot(&s).truth.len(), 2);
    power(&s, &plot(&s).curves[0], 1.0, 0.5);
    // 点 (h, h²) → (0, 0)
    let s = last(&["(h,h^(2))"], |s| s.param("h", 0.1));
    power(&s, &plot(&s).curves[0], 1.0, 1.0);
}

#[test]
fn faster_than_any_power() {
    // 周期 1 つ分の滑らかな関数の台形則: どの次数よりも速い
    let s = last(&["@int(x,0,2pi)(e^(cos x))"], |s| s.set("errRules", "trap"));
    assert!(told(&s).contains("どの次数よりも速く") && plot(&s).curves[0].order.is_none(), "{}", told(&s));
    // 1/k! の和を両対数で
    let s = last(&["s_(m)= @sum(k,0,m) ((1)/(k!))"], |s| s.set("errAxes", "log"));
    assert!(told(&s).contains("どの次数よりも速く") && plot(&s).curves[0].order.is_none(), "{}", told(&s));
    // 打ち消し合う積分（値 0）でも、丸めを誤差と数えない
    let s = last(&["@int(x,0,2pi)(sin x)"], |s| s.set("errRules", "left,trap"));
    assert!(plot(&s).curves.iter().all(|c| c.order.is_none()) && !told(&s).contains("増えていきます"), "{}", told(&s));
    // 縦だけの対数に替えても、「変わらない」とは言わない
    let s = last(&["a_(n)=(1+((1)/(n)))^(n)"], |s| s.set("errAxes", "semi"));
    assert!(plot(&s).semi && told(&s).contains("1 次の収束より遅く"), "{}", told(&s));
}

#[test]
fn riemann_sums() {
    // 左端の和（代表点を省く）と、選んだ代表点・本来の形・n のスライダー
    let rows = &["f(x)=x^(2)", "{Delta} = {partition} ([0,1],n)", "{zeta}_(k)∈[x_(k-1),x_(k)]", "R(f, {Delta} )", "@sum(k,1,n) f(((k)/(n)))((1)/(n))", "U(f, {Delta} )"];
    let sheet = Sheet::new(rows).param("n", 8.0);
    let s = drawn(&sheet, 3);
    power(&s, &plot(&s).curves[0], 1.0, 0.5);
    close(plot(&s).now.unwrap(), 0.125, 1e-15, "今の幅");
    for k in [4, 5] {
        // 右端の和・上の和: 1/(2n) + 1/(6n²)
        let s = drawn(&sheet, k);
        power(&s, &plot(&s).curves[0], 1.0, 0.5);
    }
    // 真ん中・台形を重ねる
    let s = drawn(&sheet.clone().set("errRules", "mid,trap"), 3);
    assert_eq!(plot(&s).curves.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["この行の和", "真ん中", "台形則"]);
    power(&s, &plot(&s).curves[1], 2.0, 1.0 / 12.0);
    // 等分でない分割は、半分ずつ
    let s = last(&["{Delta} =[0,0.5,0.7,1]", "R(x^(2), {Delta} )"], PLAIN);
    close(plot(&s).curves[0].order.unwrap(), 1.0, 0.03, "等分でない分割");
}

#[test]
fn sequences_and_partial_sums() {
    // (1 + 1/n)ⁿ = e(1 − 1/(2n) + …)
    let s = last(&["a_(n)=(1+((1)/(n)))^(n)"], PLAIN);
    power(&s, &plot(&s).curves[0], 1.0, std::f64::consts::E / 2.0);
    close(plot(&s).truth[0], std::f64::consts::E, 1e-15, "e");
    assert!(!plot(&s).step && !plot(&s).semi && plot(&s).across == "n");
    let s = last(&["b_(n)=2+((3)/(n^(2)))"], PLAIN);
    power(&s, &plot(&s).curves[0], 2.0, 3.0);
    let s = last(&["b_(n)=((1)/(sqrt(n)))"], PLAIN);
    power(&s, &plot(&s).curves[0], 0.5, 1.0);
    // Σ 1/k² の残りは 1/N − 1/(2N²)。無限和の行も、n のスライダーの和も、数列も
    for (rows, set) in [(vec!["@sum(k,1,∞) ((1)/(k^(2)))"], false), (vec!["S= @sum(k,1,n) ((1)/(k^(2)))"], true), (vec!["s_(n)= @sum(k,1,n) ((1)/(k^(2)))"], false)] {
        let s = last(&rows, |s| if set { s.param("n", 10.0) } else { s });
        power(&s, &plot(&s).curves[0], 1.0, 1.0);
        close(plot(&s).truth[0], std::f64::consts::PI.powi(2) / 6.0, 1e-14, "π²/6");
    }
    // 終わりの番号だけが n の積・係数の付いた和
    let s = last(&["4 @sum(k,0,n) (((-1)^(k))/(2k+1))"], |s| s.param("n", 5.0));
    power(&s, &plot(&s).curves[0], 1.0, 1.0);
    close(plot(&s).truth[0], std::f64::consts::PI, 1e-14, "π");
    let s = last(&["@prod(k,2,∞) (1-((1)/(k^(2))))"], PLAIN);
    power(&s, &plot(&s).curves[0], 1.0, 0.5);
    assert!(told(&s).contains("無限積"));
    // 1/k! は、どのべきより速く 1 次より速い
    let s = last(&["@sum(k,0,∞) ((1)/(k!))"], PLAIN);
    assert!(plot(&s).semi && told(&s).contains("1 次より速く"), "{}", told(&s));
}

/// 文の中の「頭」の後の数
#[track_caller]
fn number(s: &Scene, head: &str) -> f64 {
    let all = told(s);
    let rest = all.split(head).nth(1).unwrap_or_else(|| panic!("「{head}」が無い: {all}"));
    rest.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().parse().unwrap_or_else(|_| panic!("数でない: {all}"))
}

const ONE: &str = "1 次の収束に見えます: 誤差は 1 歩ごとにおよそ ";
const TWO: &str = "2 次の収束に見えます: 次の誤差 ≈ ";

#[test]
fn steps_of_iterations() {
    // 等比数列（どちらの書き方でも）
    for rows in [vec!["a_(n)=((1)/(2^(n)))"], vec!["a_(n+1)=((a_(n))/(2)),a_0=1"], vec!["a_(n)=3+5*0.5^(n)"]] {
        let s = last(&rows, PLAIN);
        assert!(plot(&s).semi, "{}", told(&s));
        close(number(&s, ONE), 0.5, 1e-9, "比");
    }
    // cos の反復: 比は sin(0.739…) = 0.6736
    let s = last(&["G(x)=cos x", "@orbit (G,1,30)"], PLAIN);
    close(number(&s, ONE), 0.674, 0.002, "cos");
    close(plot(&s).truth[0], 0.739_085_133_215_160_6, 1e-14, "行き着いた点");
    assert!(plot(&s).semi && plot(&s).across == "k");
    // √2 のニュートン法: e' = e²/(2x) → 1/(2√2)
    let s = last(&["F(x)=x^(2)-2", "@orbit (F,3,8)"], |s| s.set("method", "newton"));
    close(number(&s, TWO), 0.5f64.sqrt() / 2.0, 0.01, "ニュートン法");
    let s = last(&["a_(n+1)=((a_(n))/(2))+((1)/(a_(n))),a_0=3"], PLAIN);
    close(number(&s, TWO), 0.5f64.sqrt() / 2.0, 0.01, "漸化式");
    // 勾配降下 x²（h = 0.1）は 0.8 倍ずつ。平面では遅いほうの向き x² + 4y²（0.8 と 0.2）
    let s = last(&["{descent} (x^(2),4,0.1,40)"], PLAIN);
    close(number(&s, ONE), 0.8, 1e-9, "勾配降下");
    let s = last(&["{descent} (x^(2)+4y^(2),(4,1),0.1,40)"], PLAIN);
    close(number(&s, ONE), 0.8, 1e-9, "平面の勾配降下");
    assert_eq!(plot(&s).truth.len(), 2);
    // 重根 x² のニュートン法は、1 次（半分ずつ）
    let s = last(&["F(x)=(x-1)^(2)", "@orbit (F,3,20)"], |s| s.set("method", "newton"));
    close(number(&s, ONE), 0.5, 1e-6, "重根");
    // 歩みが落ち着かない
    let s = last(&["G(x)=-x", "@orbit (G,1,20)"], PLAIN);
    assert!(s.errors.is_none() && told(&s).contains("1 点に収束しない"), "{}", told(&s));
}

#[test]
fn zeros_and_wrong_values() {
    // (1 + (−1)ⁿ)/n: 奇数番は、ちょうど 0
    let s = last(&["a_(n)=((1+(-1)^(n))/(n))"], PLAIN);
    let c = &plot(&s).curves[0];
    assert!(told(&s).contains("誤差がちょうど 0 の点が"), "{}", told(&s));
    assert!(c.xs.iter().zip(&c.levels).all(|(x, l)| (x % 2.0 == 1.0) == (*l == 4)), "{:?}", c.levels);
    power(&s, c, 1.0, 2.0);
    // すべて 0
    let s = last(&["a_(n)=3+0n"], PLAIN);
    assert!(told(&s).contains("調べたすべての点で、誤差がちょうど 0"), "{}", told(&s));
    // 自分で書いた値が違う: 1/n → 0 に 0.01 と書くと、0.01 で止まる
    let s = last(&["a_(n)=((1)/(n^(2)))"], |s| s.set("errOwn", true).set("errTrue", 0.01).set("errFrom", 200).set("errTo", 20000));
    assert!(told(&s).contains("ほどのまま変わりません"), "{}", told(&s));
    // 合っていれば同じ次数
    let s = last(&["a_(n)=((1)/(n^(2)))"], |s| s.set("errOwn", true).set("errTrue", 0));
    power(&s, &plot(&s).curves[0], 2.0, 1.0);
    assert!(told(&s).contains("⚙ で書いた値"));
    // 式で書いた値
    let s = last(&["@sum(k,1,∞) ((1)/(k^(2)))"], |s| s.set("errOwn", true).set("errTrue", "((pi^(2))/(6))"));
    power(&s, &plot(&s).curves[0], 1.0, 1.0);
    // 振動・発散: 本当の値を聞く
    for row in ["a_(n)=(-1)^(n)", "a_(n)=n^(2)"] {
        let s = last(&[row], PLAIN);
        assert!(s.errors.is_none() && told(&s).contains("自分で書く"), "{row}: {}", told(&s));
    }
}

#[test]
fn range_and_guides() {
    // 選んだ範囲だけで当てはめる: h + 100h² は、h ≫ 0.01 で 2 次、h ≪ 0.01 で 1 次
    let fit = |lo: f64, hi: f64| {
        let s = last(&["D(h)=h+100h^(2)"], |s| s.set("errLo", lo).set("errHi", hi).set("errTo", 1e3).set("errGuides", "1,2,4"));
        assert!(plot(&s).own && plot(&s).range == Some((lo, hi)));
        assert_eq!(plot(&s).guides, [1.0, 2.0, 4.0]);
        assert!(!told(&s).contains("自動です"));
        plot(&s).curves[0].order.unwrap()
    };
    close(fit(10.0, 1000.0), 2.0, 0.01, "粗い側");
    close(fit(1e-10, 1e-5), 1.0, 0.01, "細かい側");
    // 自動は細かい側
    let s = last(&["D(h)=h+100h^(2)"], PLAIN);
    close(plot(&s).curves[0].order.unwrap(), 1.0, 0.02, "自動");
    assert!(told(&s).contains("当てはめる範囲は自動です"));
}

#[test]
fn other_rows_are_overlaid() {
    let rows = &[
        "f(x)= sin x",
        "A=((f(1+h)-f(1))/(h))",
        "B=((f(1+h)-f(1-h))/(2h))",
        "D(h)=((-3f(1)+4f(1+h)-f(1+2h))/(2h))",
        "a_(n)=((1)/(n))",
        "S=⦃1,2,3⦄",
    ];
    let sheet = Sheet::new(rows).param("h", 0.1);
    let s = drawn(&sheet.clone().set("errWith", "B,D"), 1);
    assert_eq!(plot(&s).curves.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["この行", "B", "D"]);
    power(&s, &plot(&s).curves[0], 1.0, 1f64.sin() / 2.0);
    power(&s, &plot(&s).curves[1], 2.0, 1f64.cos() / 6.0);
    // h² f‴/3
    power(&s, &plot(&s).curves[2], 2.0, 1f64.cos() / 3.0);
    // 横の量が違う行・無い行は、わけを書く
    let s = drawn(&sheet.clone().set("errWith", "a,Q"), 1);
    assert_eq!(plot(&s).curves.len(), 1);
    assert!(told(&s).contains("a は重ねられません: 横の量が違います") && told(&s).contains("Q は重ねられません"), "{}", told(&s));
    // リーマン和を、番号の図に: 台形則を自分の式で書いた T(n) と、左端の和
    let rows = &["f(x)=x^(2)", "T(n)=((1)/(2n)) @sum(k,1,n) (f(((k-1)/(n)))+f(((k)/(n))))", "I= @int(x,0,1)(f(x))"];
    let s = drawn(&Sheet::new(rows).set("errWith", "I").set("errRules", "left"), 1);
    power(&s, &plot(&s).curves[0], 2.0, 1.0 / 6.0);
    // 使った行を覚える（変わると計算し直される）
    let used = sheet.clone().set("err", true).set("errWith", "B").read(1).unwrap().used;
    assert!(used.contains(&"B".to_string()), "{used:?}");
}

#[test]
fn rows_without_the_switch_stay_the_same() {
    for (rows, h) in [(vec!["((sin (1+h)- sin 1)/(h))"], true), (vec!["a_(n)=((1)/(n))"], false)] {
        let s = Sheet::new(&rows);
        let s = if h { s.param("h", 0.1) } else { s };
        assert!(s.read(0).unwrap().over.is_none_or(|o| o.errors.is_none()));
        assert_eq!(s.kind(0), s.clone().set("err", true).kind(0));
    }
    // 使えない行は、わけだけ
    for row in ["x^(2)+y^(2)=1", "z=x+y", "3", "(1,2)"] {
        let l = Sheet::new(&[row]).set("err", true).read(0).unwrap();
        let o = l.over.unwrap();
        assert!(o.errors.is_none() && told(&o).contains("誤差の図: "), "{row}: {}", told(&o));
    }
}

#[test]
fn slider_of_the_row_is_still_used() {
    let l = Sheet::new(&["((sin (1+h)- sin 1)/(h))"]).param("h", 0.1).set("err", true).read(0).unwrap();
    assert!(l.used_params.contains(&"h".to_string()));
    assert!(!l.used_params.iter().any(|p| p.starts_with('#')), "{:?}", l.used_params);
    // 2 つのスライダー: 名前で選び、⚙ でも選べる
    let sheet = Sheet::new(&["((e^(a+h)-e^(a))/(h))"]).param("a", 0.0).param("h", 0.1);
    let s = drawn(&sheet, 0);
    power(&s, &plot(&s).curves[0], 1.0, 0.5);
    let s = drawn(&Sheet::new(&["(1+c)^(2)-1-2c+0b"]).param("b", 3.0).param("c", 0.5).set("errVar", "c"), 0);
    power(&s, &plot(&s).curves[0], 2.0, 1.0);
}
