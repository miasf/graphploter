//! 添字つきの大きい記号の端（bg1）: $\sum_{k=a}^{b}$ は「$a\le k\le b$ の整数 $k$ の和」。端に座標・∞・−∞・整数でない数を書いた形が、
//! 条件で書いた $\sum_{a\le k\le b}$ と同じ値になる。答えは手計算。式は計算エンジンの文（`latexToText` の出力）

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::{definitions, plot, view_settings, MeshResult};
use num_complex::Complex64;
use sets::Sets;

fn kind(rows: &[&str]) -> Result<graph_core::views::Look, String> {
    let mut own = [rows.last().unwrap().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &Params::new())?;
    graph_core::views::look(&own[0], &Params::new(), &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "")
}

/// `y = f(x)` の行（最後）の値を、x の並びで。値の無い所は NaN
#[track_caller]
fn values(rows: &[&str], xs: &[f64]) -> Vec<f64> {
    let mut own = [rows.last().unwrap().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &Params::new()).unwrap();
    let look = graph_core::views::look(&own[0], &Params::new(), &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    match look.plot {
        Plot::Explicit { axis: 1, prog, .. } => {
            let mut out = vec![0.0; xs.len()];
            prog.eval_batch_real(&[xs, &vec![0.0; xs.len()]], &mut out);
            out
        }
        p => panic!("{rows:?}: {}", p.kind_label()),
    }
}

#[track_caller]
fn close(got: &[f64], want: &[f64], what: &str) {
    let near = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-10 * b.abs().max(1.0);
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(*a, *b)), "{what}\n  得た {got:?}\n  正解 {want:?}");
}

/// 数列の項の等式と、決めた数列をもう一度書いた行（式が同じ・違う・漸化式と式）、… で書いた和、番号の下の端での反例
#[test]
fn statements_about_sequences_and_dots() {
    let said = |rows: &[&str]| {
        let sets = rows[..rows.len() - 1].iter().fold(Sets::new().set("line=true"), |c, r| c.def(r));
        sets.read(rows[rows.len() - 1]).unwrap_or_else(|e| panic!("{rows:?}: {e}"))
    };
    let sum = "S_(n)=@sum(k,1,n) k";
    for (rows, want) in [
        (vec![sum, "S_(n+1)-S_(n)=n+1"], "成り立つ（真）"),
        (vec![sum, "S_(n+1)-S_(n)=n"], "成り立たない（偽）"),
        (vec!["a_(n)=2n-1", "a_(n+1)-a_(n)=2"], "成り立つ（真）"),
        (vec![sum, "S_(n)=(n(n+1))/2"], "ほかの行の S_n と、どの番号でも同じ（真）"),
        (vec![sum, "S_(n)=n^2"], "前の行の S_n とは違う数列です（2 番は、前の行 3・この行 4）"),
        (vec![sum, "S_(n)=(n(n+1))/2", "S_(n+1)-S_(n)=n+1"], "成り立つ（真）"),
        (vec![sum, "S_(n)=(n(n+1))/2", "S_(n)=(n(n+1))/2"], "どの番号でも同じ（真）"),
        (vec!["a_(n)=2^n", "a_(n+1)/a_(n)=2"], "成り立つ（真）"),
        (vec!["a_(n)=2^n", "a_(n+1)/a_(n)=3"], "成り立たない（偽）"),
        (vec!["1+2+…+n=(n(n+1))/2"], "成り立つ（真）"),
        (vec!["1+3+5+…+(2n-1)=n^2"], "成り立つ（真）"),
        (vec!["1+2+…+n=n^2"], "成り立たない（偽）。反例: n = 2"),
        (vec!["@sum(k,0,n) (-1)^k nCr(n,k)=0"], "反例: n = 0 のとき、左辺 1・右辺 0"),
        (vec!["A=⦃1,2,3⦄", "@prodset(a; a∈A) a=6"], "成り立つ（真）"),
        (vec!["A=⦃1,2,3⦄", "@prodset(a; a∈A) a=5"], "成り立たない（偽）"),
        (vec!["@sumset((i,j); 1<=i<=3,1<=j<=3,i≠j) i j=22"], "成り立つ（真）"),
    ] {
        let got = said(&rows);
        assert!(got.contains(want), "{rows:?}: {got}");
    }
    // 漸化式の n は、初項の番号から（n = −1 の空の和 0 を、B₀ = 1 と比べない）
    let bell = "B_(n)=((1)/(e)) @sum(k,0,∞) ((k^(n))/(k!))";
    let same = said(&["B_(0)=1", bell, "B_(n+1)=@sum(k,0,n) nCr(n,k) B_(k)"]);
    assert!(same.contains("同じ") && !same.contains("違う"), "{same}");
    let other = said(&["B_(0)=1", bell, "B_(n+1)=@sum(k,0,n) B_(k)"]);
    assert!(other.contains("違う数列"), "{other}");
    // 端・中身に文字のある積分と微分、不定積分の等式（右辺を微分して比べる）
    for (row, want) in [
        ("@int(x,a,b)(x)=(b^2-a^2)/2", "成り立つ（真）"),
        ("@int(x,a,b)(x)=(b^2-a^2)/3", "成り立たない（偽）"),
        ("@int(x,0,a)(cos x)=sin a", "成り立つ（真）"),
        ("@diff(x) x^n=n x^(n-1)", "成り立つ（真）"),
        ("@diff(x) sin(a x)=cos(a x)", "成り立たない（偽）"),
        ("@int(x)(1/x)=ln abs(x)+C", "成り立つ（真）"),
        ("@int(x)(2x)=x^2", "積分定数を除いて等しい"),
        ("@int(x)(2x)=x^3", "成り立たない（偽）"),
        ("@int(x)(sin x)=cos x+C", "成り立たない（偽）"),
    ] {
        let got = said(&[row]);
        assert!(got.contains(want), "{row}: {got}");
    }
    // 文字の入った極限
    for (row, want) in [
        ("@lim(n,∞) (1+a/n)^n=e^a", "成り立つ（真）"),
        ("@lim(n,∞) (1+a/n)^n=e^(2a)", "成り立たない（偽）"),
        ("@lim(x,a) ((x^2-a^2)/(x-a))=2a", "成り立つ（真）"),
        ("@lim(x,a) ((x^2-a^2)/(x-a))=a", "成り立たない（偽）"),
        ("@lim(x,0) (sin(a x)/sin(b x))=a/b", "成り立つ（真）"),
        ("@lim(x,0) (((1+x)^a-1)/x)=a", "成り立つ（真）"),
        // 片側だけの文字は、どの値でも成り立つと示せるときだけ
        ("@lim(n,∞) a^n/n!=0", "成り立つ（真）"),
        ("@lim(n,∞) surd(a,n)=1", "例外: a = 0（左辺 0・右辺 1）"),
        // 範囲を限れば成り立つ
        ("@lim(n,∞) a^n=0", "−1 < a < 1 のとき成り立つ（真）。a = 1 では成り立たない"),
        ("@lim(n,∞) a^n=2", "成り立たない（偽）"),
        // m・n・k は整数の名前
        ("@int(x,0,2pi)(sin(m x)cos(n x))=0", "成り立つ（真）。両辺が決まるどの 整数 m、n"),
        ("@int(x,0,2pi)(cos(m x)cos(n x))=0", "例外: m = n（どちらも 2 なら、左辺 3.141593・右辺 0）、m = −n"),
        ("@int(x,0,2pi)(cos(n x))=0", "例外: n = 0"),
        ("@sum(n,0,∞) r^n=1/(1-r)", "−1 < r < 1 のとき成り立つ（真）"),
        ("@sum(n,0,∞) a r^n=a/(1-r)", "−1 < r < 1 のとき成り立つ（真）"),
        ("@sum(n,1,∞) a r^(n-1)=a/(1-r)", "−1 < r < 1 のとき成り立つ（真）"),
        ("@sum(n,0,∞) a r^n=a/(1+r)", "成り立たない（偽）"),
        ("@int(x,1,∞)(c/x^p)=c/(p-1)", "p > 1 のとき成り立つ（真）"),
    ] {
        let got = said(&[row]);
        assert!(got.contains(want), "{row}: {got}");
    }
    // 決めていない関数 f(x) を、文字 f と x の積と読まない
    assert!(Sets::new().set("line=true").read("@lim(x,a) f(x)=f(a)").is_err());
    assert!(Sets::new().set("line=true").read("@int(x,a,b)(f(x))=f(b)-f(a)").is_ok_and(|l| l.starts_with("一般には成り立たない（偽）")));
    // 媒介変数 t だけの等式は、どの t でも成り立つと示せるときだけ
    assert!(said(&["{vec_r}(t)=(cos t,sin t)", "abs({vec_r}'(t))=1"]).contains("（真）"));
    assert!(said(&["f(x)=x^2", "f(t+1)-f(t)=2t+1"]).contains("（真）"));
    assert!(said(&["f(x)=x^2", "f(t+1)-f(t)=2t"]).contains("（偽）"));
    // 片側だけの文字は、値を決める文字かもしれないので、スライダーの案内のまま。保存した古い行の ∫2x dx = x³ は、x の方程式
    let new = Sets::new().set("line=true");
    assert!(new.read("@int(x,0,a)(x^2)=9").unwrap_err().contains("変数 'a'"));
    assert!(new.read("@diff(x) y=a y").is_err());
    assert_eq!(Sets::new().read("@int(x)(2x)=x^3").unwrap(), "陰関数");
    // 漸化式で決めた数列と、一般項の式
    let sets = Sets::new().set("line=true").slider("a1", 1.0).def("a_(n+1)=2a_(n)+1");
    assert!(sets.read("a_(n)=2^n-1").unwrap().contains("同じ"), "{:?}", sets.read("a_(n)=2^n-1"));
    assert!(sets.read("a_(n)=2^n").unwrap().contains("違う数列"));
}

/// どの数列でも成り立つ等式か。真は 1 段ずつの証明、偽は反例つき、決まらないものは決めつけない
#[test]
fn identities_of_any_sequence() {
    let s = Sets::new().set("line=true");
    for (row, want) in [
        ("@sum(k,1,n) a_(k)=a_1+a_2+…+a_(n)", "（真）。どの数列 a と 1 以上"),
        ("@sum(k,1,n) (a_(k)+b_(k))=@sum(k,1,n) a_(k)+@sum(k,1,n) b_(k)", "（真）。どの数列 a、b と"),
        ("@sum(k,1,n) c a_(k)=c @sum(k,1,n) a_(k)", "（真）。どの数列 a、どの c と"),
        ("@sum(k,1,n) (a_(k+1)-a_(k))=a_(n+1)-a_1", "（真）"),
        ("@sum(k,1,n) (a_(k+1)-a_(k))=a_(n)-a_1", "反例: n = 1"),
        ("@sum(k,0,n-1) a_(k+1)=@sum(k,1,n) a_(k)", "（真）"),
        ("@sum(k,1,n) a_(k)-@sum(k,1,n-1) a_(k)=a_(n)", "（真）。どの数列 a と 2 以上"),
        ("@sum(k,1,n) a_(k)b_(k)=@sum(k,1,n) a_(k) @sum(k,1,n) b_(k)", "反例: n = 2"),
        ("@sum(k,1,n) a_(k)^2=(@sum(k,1,n) a_(k))^2", "（偽）"),
        ("@prod(k,1,n) a_(k)b_(k)=@prod(k,1,n) a_(k) @prod(k,1,n) b_(k)", "（真）。どの数列 a、b と"),
        ("@prod(k,1,n) a_(k)b_(k)=@prod(k,1,n) a_(k)+@prod(k,1,n) b_(k)", "（偽）"),
        ("@sum(k,1,m) a_(k)+@sum(k,m+1,n) a_(k)=@sum(k,1,n) a_(k)", "（真）。どの数列 a と"),
    ] {
        let got = s.read(row).unwrap_or_else(|e| e);
        assert!(got.contains(want), "{row}: {got}（{want} のはず）");
    }
    // 片側だけの数列は、数列を決める条件かもしれない
    assert!(s.read("@sum(k,1,n) a_(k)=n^2").is_err());
    // もう決めた数列は、その数列として
    assert!(Sets::new().set("line=true").def("a_(n)=1/2^n").read("@sum(k,1,n) a_(k)=1-a_(n)").unwrap().contains("（真）"));
}

/// $\prod a_k\prod b_k$ の 2 つ目の Π は、1 つ目の中身でない（前は $\prod_k(a_k\prod b)$ と読んで 162）
#[test]
fn products_side_by_side() {
    for (src, want) in [
        ("@prod(k,1,2) k @prod(k,1,2) 3", 18.0),
        ("@prod(k,1,2) k*@prod(j,1,2) 3", 18.0),
        ("@prod(k,1,2) 2 @prod(j,1,2) 3 @prod(i,1,2) 5", 900.0),
        ("@prod(k,1,2) k @sum(j,1,2) j", 6.0),
        ("@prodset(k; k∈⦃1,2⦄) k @prod(j,1,2) 3", 18.0),
        // 1 つ目の番号を使う・括弧で囲んだ・すぐ次の Π は入れ子
        ("@prod(k,1,3) k @prod(j,1,k) j", 72.0),
        ("@prod(k,1,2) (k @prod(j,1,2) 3)", 162.0),
        ("@prod(k,1,2) @prod(j,1,2) 3", 81.0),
        ("@sum(k,1,2) k @sum(k,1,2) 3", 18.0),
        // 0^0 = 1 のはじめの項（前は、文字の場合分けと厳密値で 0）
        ("@sum(n,1,∞) 0^(n-1)", 1.0),
    ] {
        assert!((value(src) - want).abs() < 1e-9, "{src}: {}（正解 {want}）", value(src));
    }
}

fn value_at(src: &str, params: &[(&str, f64)]) -> Result<f64, String> {
    let ps: Params = params.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &ps));
    graph_core::equation::eval_constant_with(src, &ps).map(|v| v.0)
}

#[track_caller]
fn value(src: &str) -> f64 {
    value_at(src, &[]).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn exact(rows: &[&str]) -> graph_core::exact::Report {
    let mut own = [rows.last().unwrap().to_string()];
    let _d = graph_core::generic::install(&rows[..rows.len() - 1].join("\n"), &mut own, &Params::new()).unwrap();
    graph_core::exact::evaluate(&own[0], &Params::new())
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

fn mesh(row: &str, x: [f64; 2], y: [f64; 2]) -> MeshResult {
    definitions("");
    view_settings("");
    plot(row, &[x[0], x[1], y[0], y[1], -5.0, 5.0], 150, 80, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{row} が描けない"))
}

/// 端に x を書いた和・積は、条件で書いたもの・手計算と同じ
#[test]
fn ends_with_coordinates() {
    let xs = [-1.5, 0.0, 0.5, 1.0, 2.0, 2.7, 4.0];
    for (written, condition, want) in [
        ("y= @sum(k,1,x) k", "y= @sumset(k; 1<=k<=x) k", [0.0, 0.0, 0.0, 1.0, 3.0, 3.0, 10.0]),
        ("y= @sum(j,1,x) ((1)/(j))", "y= @sumset(j; 1<=j<=x) ((1)/(j))", [0.0, 0.0, 0.0, 1.0, 1.5, 1.5, 25.0 / 12.0]),
        ("y= @prod(k,1,x) k", "y= @prodset(k; 1<=k<=x) k", [1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 24.0]),
        ("y= @prod(m,1,x) ((m+1)/(m))", "y= @prodset(m; 1<=m<=x) ((m+1)/(m))", [1.0, 1.0, 1.0, 2.0, 3.0, 3.0, 5.0]),
        // 下の端 x は ⌈x⌉ から: x = 0.5 は 1 から、x = −1.5 は −1 から
        ("y= @sum(k,x,4) k", "y= @sumset(k; x<=k<=4) k", [9.0, 10.0, 10.0, 10.0, 9.0, 7.0, 4.0]),
        ("y= @prod(k,x,3) (k+2)", "y= @prodset(k; x<=k<=3) (k+2)", [120.0, 120.0, 60.0, 60.0, 20.0, 5.0, 1.0]),
        // 両方の端: x ≤ k ≤ 2x。x = 2.7 は 3, 4, 5
        ("y= @sum(k,x,2x) k", "y= @sumset(k; x<=k<=2x) k", [0.0, 0.0, 1.0, 3.0, 9.0, 12.0, 30.0]),
        // 添字と同じ名前の端は、外の x
        ("y= @sum(x,1,x) x", "y= @sumset(k; 1<=k<=x) k", [0.0, 0.0, 0.0, 1.0, 3.0, 3.0, 10.0]),
        // 式の端 x² − 1
        ("y= @sum(k,0,x^2-1) 1", "y= @sumset(k; 0<=k<=x^2-1) 1", [2.0, 0.0, 0.0, 1.0, 4.0, 7.0, 16.0]),
        // 項にも x
        ("y= @sum(k,1,x) x k", "y= @sumset(k; 1<=k<=x) x k", [0.0, 0.0, 0.0, 1.0, 6.0, 8.1, 40.0]),
        // 入れ子 Σ_{i≤x} i(i+1)/2
        ("y= @sum(i,1,x) @sum(j,1,i) j", "y= @sumset(i; 1<=i<=x) @sumset(j; 1<=j<=i) j", [0.0, 0.0, 0.0, 1.0, 4.0, 4.0, 20.0]),
        // Σ の中の Π: 1! + 2! + …
        ("y= @sum(n,1,x) @prod(k,1,n) k", "y= @sumset(n; 1<=n<=x) @prodset(k; 1<=k<=n) k", [0.0, 0.0, 0.0, 1.0, 3.0, 3.0, 33.0]),
    ] {
        close(&values(&[written], &xs), &want, written);
        close(&values(&[condition], &xs), &want, condition);
    }
}

/// 分数・べき・根号の中、f(x) の定義の中
#[test]
fn inside_other_expressions() {
    let xs = [1.0, 2.5, 3.0];
    close(&values(&["y=((1)/( @sum(k,1,x) k))"], &xs), &[1.0, 1.0 / 3.0, 1.0 / 6.0], "分数");
    close(&values(&["y=sqrt( @sum(k,1,x) k^(3))"], &xs), &[1.0, 3.0, 6.0], "根号");
    close(&values(&["y=2^( @sum(k,1,x) 1)"], &xs), &[2.0, 4.0, 8.0], "べき");
    for def in ["S(x)= @sum(k,1,x) k", "S(n)= @sum(k,1,n) k", "S(x)= @sumset(k; 1<=k<=x) k"] {
        close(&values(&[def, "y=S(x)"], &xs), &[1.0, 3.0, 6.0], def);
        close(&values(&[def], &xs), &[1.0, 3.0, 6.0], def);
        close(&values(&[def, "y=S(x+1)-S(x)"], &xs), &[2.0, 3.0, 4.0], def);
    }
    close(&values(&["P(n)= @prod(k,1,n) k", "y=P(x)"], &xs), &[1.0, 2.0, 6.0], "P");
}

/// 3D の Σ_{k=x}^{y}
#[test]
fn ends_with_two_coordinates() {
    for row in ["z= @sum(k,x,y) k", "z= @sumset(k; x<=k<=y) k"] {
        let look = graph_core::views::look(row, &Params::new(), &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], false, "").unwrap();
        let Plot::Explicit { axis: 2, prog, .. } = look.plot else { panic!("{row}: {}", look.kind) };
        let mut out = vec![0.0; 4];
        prog.eval_batch_real(&[&[1.0, 1.5, 3.0, -2.0], &[3.0, 4.2, 1.0, 0.5]], &mut out);
        close(&out, &[6.0, 9.0, 0.0, -3.0], row);
    }
}

/// 段差が縦の線でつながらない・端の ○●
#[test]
fn stairs_are_not_joined() {
    for row in ["y= @sum(k,1,x) k", "y= @prod(k,1,x) k", "y= @sum(k,x,3) k", "y= @sum(k,x,∞) ((1)/(2^(k)))"] {
        let m = mesh(row, [-0.5, 3.5], [-1.0, 7.0]);
        let p: Vec<[f64; 2]> = m.positions().chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
        assert!(p.len() > 4, "{row}: 何も描いていない");
        assert!(p.windows(2).all(|w| w[0][0].is_nan() || w[1][0].is_nan() || (w[0][1] - w[1][1]).abs() < 1e-6), "{row}: 跳ぶ所に線がある");
    }
    // 上の端は段の左の端に ●、下の端は右の端に ●（x = 1, 2, 3 で x + ⋯ + 3 = 6, 5, 3）
    let marks = |row: &str| {
        let mut m = mesh(row, [0.5, 3.5], [-1.0, 7.0]);
        let mut v: Vec<(i64, i64)> = m.take_marks().chunks_exact(3).map(|p| (f64::from(p[0]).round() as i64, f64::from(p[1]).round() as i64)).collect();
        v.sort_unstable();
        v
    };
    assert_eq!(marks("y= @sum(k,1,x) k"), [(1, 1), (2, 3), (3, 6)]);
    assert_eq!(marks("y= @sum(k,x,3) k"), [(1, 6), (2, 5), (3, 3)]);
}

/// 点ごとに項が何十万個もある和も、全部の点で求める（前は、項の合計が 1400 万を超えた点で止めていた。docs/perf/load.md）
#[test]
fn heavy_sums_are_added_to_the_end() {
    let xs: Vec<f64> = (0..400).map(|i| f64::from(i) * 0.025).collect();
    let v = values(&["y= @sum(k,1,100000x) sin(k x)"], &xs);
    for (x, v) in xs.iter().zip(&v).skip(1) {
        // Σ sin kx = sin(nx/2) sin((n+1)x/2) / sin(x/2)
        let n = (100_000.0 * x).floor();
        let want = (n * x / 2.0).sin() * ((n + 1.0) * x / 2.0).sin() / (x / 2.0).sin();
        assert!((v - want).abs() < 1e-7, "x = {x}: {v} / {want}");
    }
    // 項に x が入らなければ、表を引くので描ける（H_n ≈ ln n + γ）
    let v = values(&["y= @sum(k,1,100000x) ((1)/(k))"], &[10.0]);
    assert!((v[0] - (1e6f64.ln() + 0.577_215_664_901_532_9 + 0.5e-6)).abs() < 1e-9, "{v:?}");
}

/// 整数でない数の端: a ≤ k ≤ b の整数
#[test]
fn ends_between_integers() {
    for (src, want) in [
        ("@sum(k,1,2.5) k", 3.0),
        ("@sum(k,1.5,4) k", 9.0),
        ("@sum(k,-1.5,1.5) (k+2)", 6.0),
        ("@sum(k,1.2,1.8) k", 0.0),
        ("@prod(k,1.2,1.8) k", 1.0),
        ("@prod(k,1.5,4.9) k", 24.0),
        ("@sum(k,1,sqrt(10)) k", 6.0),
        ("@sum(k,((1)/(2)),∞) ((1)/(2^(k)))", 1.0),
        // 端の丸めの差は整数とみなす
        ("@sum(k,1,((3)/(0.1))/10) k", 6.0),
        ("@sum(k,5,1) k", 0.0),
    ] {
        assert!((value(src) - want).abs() < 1e-12, "{src}: {}", value(src));
    }
    // 厳密値も同じ読み
    for (row, want) in [("@sum(k,1,2.5) k", "3"), ("@sum(k,((3)/(2)),4) ((1)/(k))", r"\frac{13}{12}"), ("@prod(k,1,sqrt(10)) k", "6"), ("@sumset(k; 1<=k<=2.5) k", "3")] {
        let r = exact(&[row]);
        assert_eq!(r.latex, want, "{row}: {:?}", r.outcome);
    }
    // 数の端は、そう読んだことを言う。スライダーの端は、整数を通るたびに注が出たり消えたりしない
    assert!(kind(&["@sum(k,1,2.5) k"]).unwrap().kind.contains("1 ≤ k ≤ 2.5 の整数 k"));
    for n in [2.0, 2.5] {
        let s = Sets::new().slider("n", n);
        assert!(!s.read("@sum(k,1,n) k").unwrap().contains("整数"), "n = {n}");
    }
    // スライダーが整数でない所
    for (n, want) in [(2.0, 3.0), (2.5, 3.0), (3.0, 6.0), (0.0, 0.0)] {
        assert_eq!(value_at("@sum(k,1,n) k", &[("n", n)]).unwrap(), want, "n = {n}");
        assert_eq!(value_at("@sumset(k; 1<=k<=n) k", &[("n", n)]).unwrap(), want, "n = {n}");
    }
}

/// 両側の和・−∞ からの和
#[test]
fn sums_from_minus_infinity() {
    // θ₃(0, e^{−1}) = 1.7726372048…（1 + 2(e^{−1} + e^{−4} + e^{−9} + ⋯)）
    let theta = 1.0 + 2.0 * (1..12).map(|n| (-f64::from(n * n)).exp()).sum::<f64>();
    let coth = |x: f64| x.cosh() / x.sinh();
    let pi = std::f64::consts::PI;
    for (src, want) in [
        ("@sum(n,-∞,∞) e^(-n^(2))", theta),
        ("@sumset(n; n∈ℤ) e^(-n^(2))", theta),
        // 中心をずらしても同じ
        ("@sum(m,-∞,∞) e^(-(m-3)^(2))", theta),
        ("@sum(n,-∞,∞) ((1)/(2^(abs(n))))", 3.0),
        ("@sum(n,-∞,∞) ((1)/(n^(2)+1))", pi * coth(pi)),
        // 1 + 1/2 + 1/4 + ⋯、2 + 1 + 1/2 + ⋯
        ("@sum(n,-∞,0) 2^(n)", 2.0),
        ("@sum(k,-∞,1) 2^(k)", 4.0),
        ("@sum(k,-∞,1.5) 2^(k)", 4.0),
        ("@sum(k,-∞,-2) ((1)/(k(k+1)))", 1.0),
        // Π_{n} (1 + 2^{−n²}) = 2 Π_{n≥1} (1 + 2^{−n²})²
        ("@prod(n,-∞,∞) (1+2^(-n^(2)))", 2.0 * (1..9).map(|n| (1.0 + 2f64.powi(-n * n)).powi(2)).product::<f64>()),
    ] {
        let v = value(src);
        assert!((v - want).abs() < 1e-9, "{src}: {v}（正解 {want}）");
    }
    // 片側でも発散すれば値は無い（対称に足すと 0 になる Σ n・Σ n³・Σ sgn n も）
    for src in ["@sum(n,-∞,∞) n", "@sum(n,-∞,∞) n^(3)", "@sum(n,-∞,∞) 1", "@sum(n,-∞,∞) 2^(n)", "@sum(n,-∞,∞) ((n)/(n^(2)+1))", "@sum(n,-∞,0) n", "@sum(k,-∞,-1) ((1)/(k))"] {
        let e = value_at(src, &[]).map_or_else(|e| e, |v| panic!("{src}: {v}"));
        assert!(e.contains("発散"), "{src}: {e}");
        assert!(!matches!(exact(&[src]).outcome, Outcome::Found(_) | Outcome::Guess(_)), "{src}");
    }
}

/// 上の端が ∞ で、下の端が x
#[test]
fn tails_from_a_coordinate() {
    // Σ_{k≥m} 2^{−k} = 2^{1−m}
    let xs = [-2.0, 0.0, 0.3, 1.0, 3.5, 60.0];
    let want = [8.0, 2.0, 1.0, 1.0, 0.125, 2f64.powi(-59)];
    for row in ["y= @sum(k,x,∞) ((1)/(2^(k)))", "y= @sumset(k; k>=x) ((1)/(2^(k)))"] {
        let got = values(&[row], &xs);
        assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1e-12 * b), "{row}: {got:?}");
    }
    // Σ_{k≥m} 1/(k(k+1)) = 1/m。x ≤ 0 は 1/0 の項があるので値が無い
    close(&values(&["y= @sum(k,x,∞) ((1)/(k(k+1)))"], &[1.0, 1.5, 4.0, -0.5, -3.0]), &[1.0, 0.5, 0.25, f64::NAN, f64::NAN], "1/m");
    // −∞ から x: Σ_{k≤m} 2^k = 2^{m+1}
    close(&values(&["y= @sum(k,-∞,x) 2^(k)"], &[0.0, 1.5, 3.0, -1.0]), &[2.0, 4.0, 16.0, 1.0], "−∞ から");
    // Π_{k≥m} (1 − 1/k²) = (m − 1)/m（m ≥ 2）
    close(&values(&["y= @prod(k,x,∞) (1-((1)/(k^(2))))"], &[2.0, 2.5, 5.0]), &[0.5, 2.0 / 3.0, 0.8], "積");
    // 項にも x: Σ_{k≥x} x/2^k
    close(&values(&["y= @sum(k,x,∞) ((x)/(2^(k)))"], &[1.0, 2.5, 3.0]), &[1.0, 2.5 * 0.25, 0.75], "項にも x");
    // 発散
    for row in ["y= @sum(k,x,∞) ((1)/(k))", "y= @sum(k,x,∞) k", "y= @sum(k,-∞,x) 1"] {
        let e = kind(&[row]).err().unwrap_or_else(|| panic!("{row} が描けた"));
        assert!(e.contains("発散"), "{row}: {e}");
    }
}

/// 入れ子の級数・重ならない 2 つの収束範囲
#[test]
fn nested_and_disjoint_series() {
    // Σ_j j/3^j = 3/4、Σ_j Σ_{k≥j} 3^{−k} = Σ_k k/3^k = 3/4、Σ_{j≤3} Σ_{k≥j} 2^{−k} = 1 + 1/2 + 1/4
    for (row, want) in [("@sum(j,1,∞) @sum(k,1,j) ((1)/(3^(j)))", 0.75), ("@sum(j,1,∞) @sum(k,j,∞) ((1)/(3^(k)))", 0.75), ("@sum(j,1,3) @sum(k,j,∞) ((1)/(2^(k)))", 1.75)] {
        assert!((value(row) - want).abs() < 1e-9, "{row}: {}", value(row));
    }
    // Σ_{n∈ℤ} xⁿ は、どの x でも片側が発散する
    match kind(&["y= @sum(n,-∞,∞) x^(n)"]) {
        Err(e) => assert!(e.contains("発散"), "{e}"),
        Ok(_) => assert!(values(&["y= @sum(n,-∞,∞) x^(n)"], &[-3.0, -1.0, -0.5, 0.5, 1.0, 2.0]).iter().all(|v| v.is_nan())),
    }
    // 終わりの無い番号と座標の上限は、違うことを言わずに断る
    let e = kind(&["y= @sup(k∈ℤ∩[1,∞)) ((x)/(k))"]).err().unwrap();
    assert!(e.contains("計算できません"), "{e}");
}

/// Π の恒等式を Σ と同じ所まで
#[test]
fn product_identities() {
    let s = Sets::new();
    truths(&s, &[
        ("@prod(k,1,n) k=n!", true),
        ("@prod(j,1,m) j=m!", true),
        ("@prod(k,1,n) k=n^(2)", false),
        ("@prod(k,1,n) k=(n+1)!", false),
        ("@prod(k,1,n) ((k+1)/(k))=n+1", true),
        ("@prod(k,1,n) ((k+1)/(k))=n", false),
        ("@prod(k,2,n) ((k)/(k-1))=n", true),
        ("@prod(k,1,n) 2=2^(n)", true),
        ("@prod(k,1,n) 2=2n", false),
        ("@prod(k,1,n) a=a^(n)", true),
        ("@prod(k,1,n) a=a^(n+1)", false),
        ("@prod(k,1,n) (2k)=2^(n)n!", true),
        ("@prod(k,1,n) (2k)=2 n!", false),
        // n = 1, 2, 3 では合う偽の式
        ("@prod(k,1,n) k=n!+(n-1)(n-2)(n-3)", false),
        ("@sum(k,1,n) k=((n(n+1))/(2))", true),
        ("@sum(k,1,n) k=n^(2)", false),
    ]);
}

/// 名前を付けた和・積の等式（$S(n)$ だけの左辺は、今までどおり定義の形）
#[test]
fn identities_of_named_sums() {
    let s = Sets::new().def("S(n)= @sum(k,1,n) k").def("P(n)= @prod(k,1,n) k");
    truths(&s, &[
        ("S(n+1)-S(n)=n+1", true),
        ("S(n+1)-S(n)=n", false),
        ("P(n+1)=(n+1)P(n)", true),
        ("P(n+1)=n P(n)", false),
        ("P(n+1)-P(n)=n*n!", true),
        ("P(n+2)=(n+1)(n+2)P(n)", true),
        ("P(n+2)=(n+2)P(n)", false),
        ("2S(m)=m(m+1)", true),
        ("2S(m)=m^(2)", false),
    ]);
}

/// 名前を付けた和の値・差分・微分。階段の微分は、段の上で 0、跳ぶ所で無し
#[test]
fn derivative_of_a_staircase() {
    for def in ["S(x)= @sum(k,1,x) k", "S(x)= @sumset(k; 1<=k<=x) k"] {
        close(&values(&[def, "y=S'(x)"], &[2.5, 3.2]), &[0.0, 0.0], def);
        assert!(!matches!(exact(&[def, "S'(2)"]).outcome, Outcome::Found(_)), "{def}: S'(2) = {}", exact(&[def, "S'(2)"]).latex);
    }
    let r = exact(&["S(n)= @sum(k,1,n) k", "S(4)-S(3)"]);
    assert_eq!(r.latex, "4", "{:?}", r.outcome);
}

/// 積分・極限の中
#[test]
fn inside_limits_and_integrals() {
    // ∫₀³ は 0 + 1 + 3
    for row in ["@int(x,0,3)(@sum(k,1,x) k)", "@int(x,0,3)(@sumset(k; 1<=k<=x) k)"] {
        assert!((value(row) - 4.0).abs() < 1e-9, "{row}: {}", value(row));
    }
    // 左から 2 に近づくと k = 1 だけ、右からは 1 + 2
    for (row, want) in [("@lim(x,2,-1) @sum(k,1,x) k", 1.0), ("@lim(x,2,1) @sum(k,1,x) k", 3.0), ("@lim(x,2,-1) @sumset(k; 1<=k<=x) k", 1.0), ("@lim(x,∞) @sum(k,1,x) ((1)/(2^(k)))", 1.0)] {
        assert!((value(row) - want).abs() < 1e-9, "{row}: {}", value(row));
        let r = exact(&[row]);
        assert!(!matches!(r.outcome, Outcome::Found(_)) || r.latex == format!("{want}"), "{row}: {}", r.latex);
    }
    // 今まで通っていた形
    assert!((value("@lim(n,∞) @sum(k,n,2n) ((1)/(k))") - 2f64.ln()).abs() < 1e-9);
}
