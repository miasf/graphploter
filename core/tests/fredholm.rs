//! 両端の決まった積分方程式 $u(x)=g(x)+\lambda\int_a^bK(x,y)u(y)\,dy$。答えは手計算と、別の計算（記号の計算の道具・微分方程式）で求めたもの。
//! 正しい主張と間違った主張を対で確かめる。
//!
//! 手計算の例: $u(x)=x+\int_0^1(1+xy)u(y)dy$ は $c_1=\int u,\ c_2=\int yu$ と置くと $c_1=\frac12+c_1+\frac{c_2}2,\ c_2=\frac13+\frac{c_1}2+\frac{c_2}3$ から
//! $c_2=-1,\ c_1=-2$ で、$u=x+c_1+c_2x=-2$
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use sets::Sets;
use view::Sheet;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    let mut s = Sets::new().set("line=true");
    for d in defs {
        s = match d.strip_prefix('$').and_then(|d| d.split_once('=')) {
            Some((n, v)) => s.slider(n, v.parse().unwrap()),
            None => s.def(d),
        };
    }
    s.read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn all(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let got = read(&[defs, &[*row]].concat());
        assert!(got.contains(if *want { "（真）" } else { "（偽）" }), "{defs:?} のとき {row}: {got}（正しくは {want}）");
    }
}

#[track_caller]
fn says(rows: &[&str], parts: &[&str]) {
    // 方程式の行そのものは、自分も一覧に入った画面と同じ形で読む
    let got = if rows.len() == 1 { Sheet::new(rows).read(0).map_or_else(|e| format!("誤り: {e}"), |_| notes(&Sheet::new(rows), 0)) } else { read(rows) };
    for part in parts {
        assert!(got.contains(part), "{rows:?}: {got}（「{part}」が入るはず）");
    }
}

/// 注も入れた全部の文
fn notes(s: &Sheet, k: usize) -> String {
    let l = s.read(k).unwrap_or_else(|e| panic!("{e}"));
    let own = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.clone() } else { Vec::new() };
    format!("{}\n{}\n{}", l.kind, own.join("\n"), l.over.iter().flat_map(|s| s.notes.clone()).collect::<Vec<_>>().join("\n"))
}

#[test]
fn separable_kernels_are_solved_exactly() {
    let k = "u(x)=x+ {lambda} @int(y,0,1)((1+x y)u(y))";
    all(&["$lambda=1", k], &[("u(1/2)=-2", true), ("u(1/2)=2", false), ("@int(x,0,1)(u(x))=-2", true), ("@int(x,0,1)(u(x))=-1", false)]);
    all(&["$lambda=2", k], &[("u(1)=0", true), ("u(0)=-3/4", true), ("u(0)=3/4", false)]);
    all(&["$lambda=0.5", k], &[("u(0)=12/17", true), ("u(1)=36/17", true), ("u(1)=35/17", false)]);
    // x + y、右辺 x²: x² − 5x − 17/6
    all(&["u(x)=x^(2)+@int(y,0,1)((x+y)u(y))"], &[("u(0)=-17/6", true), ("u(1)=-41/6", true), ("u(1)=41/6", false)]);
    // xy: 1 + 3x/4
    all(&["u(x)=1+@int(y,0,1)(x y u(y))"], &[("u(1)=7/4", true), ("u(1)=5/4", false)]);
    // cos(x − y): 1 + (4/π)sin x
    all(&["u(x)=1+(1)/( pi )@int(y,0, pi )(cos (x-y)u(y))"], &[("u( pi /2)=1+4/ pi", true), ("u( pi /2)=1-4/ pi", false), ("u(0)=1", true)]);
    // (x + y)³（4 項）
    all(&["u(x)=x+@int(y,0,1)((x+y)^(3)u(y))"], &[("u(0)=-159920/849919", true), ("u(0)=159920/849919", false)]);
}

/// 名前・文字・係数・範囲を変えても同じ道
#[test]
fn other_letters_and_other_ways_to_write() {
    all(&["phi (s)=1+@int(t,0,1)(s t phi (t))"], &[("phi (1)=7/4", true), ("phi (1)=1", false)]);
    all(&["K(x,y)=x+y", "g(x)=x^(2)", "u(x)=g(x)+@int(y,0,1)(K(x,y)u(y))"], &[("u(0)=-17/6", true), ("u(0)=0", false)]);
    // 移項した形・全体に数の掛かった形
    all(&["u(x)-@int(y,0,1)(x y u(y))=x"], &[("u(1)=3/2", true), ("u(1)=1", false)]);
    all(&["3u(x)=x+@int(y,0,1)(x y u(y))"], &[("u(1)=3/8", true), ("u(1)=3/2", false)]);
    // ∫(y u(y) + 1)dy は、1 の分を右辺へ: u = x + 1 + ∫yu、∫yu = 5/3
    all(&["u(x)=x+@int(y,0,1)(y u(y)+1)"], &[("u(0)=8/3", true), ("u(0)=1", false)]);
    // 端が文字・範囲つき
    all(&["$a=2", "u(x)=1+@int(y,0,a)(x y u(y)/4)"], &[("u(1)=7/4", false), ("u(1)=5/2", true)]);
    all(&["u(x)=@cases(1+@int(y,0,1)(x y u(y)),0<=x<=1)"], &[("u(1/2)=11/8", true), ("u(1/2)=1", false)]);
    // 端が ∞: x + 2e^{−x}
    all(&["u(x)=x+@int(y,0,∞)(e^(-x-y)u(y))"], &[("u(0)=2", true), ("u(0)=1", false)]);
}

/// くり返しが収束しないこと（|λ| が大きい）と、解が無いことは別
#[test]
fn iteration_and_existence_are_different_questions() {
    // K = 1、λ = 2: くり返しは 1, 3, 7, … だが、解は −1
    let far = "u(x)=1+2@int(y,0,1)(u(y))";
    all(&[far], &[("u(1/3)=-1", true), ("u(1/3)=7", false)]);
    says(&[far], &["= 2 > 1", "ふつう収束しません", "それでも解はこの 1 つ"]);
    says(&["u(x)=1+1/2@int(y,0,1)(u(y))"], &["= 0.5 < 1", "この解に収束します"]);
    // λ = 1: 1 = 0 になって食い違う
    says(&["u(x)=1+@int(y,0,1)(u(y))"], &["解なし"]);
    // 右辺の積分が 0 なら、定数だけの自由がある
    says(&["u(x)=x-1/2+@int(y,0,1)(u(y))"], &["1 つに決まらない", "1 次元"]);
    says(&["u(x)=cos (2x)+(1)/( pi )@int(y,0,2 pi )(cos (x-y)u(y))"], &["1 つに決まらない", "2 次元"]);
    says(&["u(x)=1+(2)/( pi )@int(y,0, pi )(cos (x-y)u(y))"], &["解なし"]);
    // 1 + xy の λ = 8 − 2√13 は、固有値の逆数
    says(&["u(x)=x+(8-2sqrt(13))@int(y,0,1)((1+x y)u(y))"], &["解なし"]);
    // 決まらない u の値は出さない
    says(&["u(x)=1+@int(y,0,1)(u(y))", "u(1/2)"], &["誤り", "解が無い"]);
    says(&["u(x)=x-1/2+@int(y,0,1)(u(y))", "u(0)=0"], &["誤り", "1 つに決まらない"]);
}

/// 全部の解の式: x − 1/2 + C
#[test]
fn every_solution_is_written() {
    let s = Sheet::new(&["u(x)=x-1/2+@int(y,0,1)(u(y))"]);
    let t = notes(&s, 0);
    assert!(t.contains("解の全部") && t.contains("+C$"), "{t}");
    // C = 0 と C = 2 の曲線
    let at = |s: &Sheet| s.scene(0).lines.iter().find(|l| !l.name.is_empty()).map(|l| [l.points[0], l.points[1]]).unwrap();
    let (p, q) = (at(&s), at(&s.clone().set("ikC", 2)));
    assert!((q[1] - p[1] - 2.0).abs() < 1e-9, "{p:?} {q:?}");
}

/// $\min(x,y)$ は $u''=-u,\ u(0)=1,\ u'(1)=0$ の $\cos x+\tan1\sin x$、
/// $e^{-|x-y|}$ は $u''=-u-1$ の $-1+\frac{2\cos(x-1/2)}{\cos\frac12-\sin\frac12}$
#[test]
fn kernels_that_do_not_separate_are_solved_approximately() {
    let least = "u(x)=1+@int(y,0,1)(min (x,y)u(y))";
    says(&[least], &["近似", "使っていない", "残差"]);
    all(&[least], &[
        ("abs(u(1/2)-cos (1/2)-tan (1)sin (1/2))<10^(-8)", true),
        ("abs(u(1)-cos (1)-tan (1)sin (1))<10^(-8)", true),
        ("abs(u(1/2)-1)<1/10", false),
        ("u(1/2)>1", true),
        ("u(1/2)>2", false),
    ]);
    let near = "u(x)=1+@int(y,0,1)(e^(- abs(x-y))u(y))";
    all(&[near], &[("abs(u(1/2)+1-(2)/(cos (1/2)-sin (1/2)))<10^(-8)", true), ("abs(u(0)+1-(2)/(cos (1/2)-sin (1/2)))<10^(-8)", false)]);
    // 折れた右辺
    says(&["u(x)=abs(x-1/3)+@int(y,0,1)(e^(x y)u(y))"], &["近似"]);
}

/// 近似の解と厳密な値の等号は、真とも偽とも言わない
#[test]
fn approximate_solutions_are_not_exact() {
    let least = "u(x)=1+@int(y,0,1)(min (x,y)u(y))";
    let got = read(&[least, "u(1/2)=cos (1/2)+tan (1)sin (1/2)"]);
    assert!(!got.contains("（真）") && !got.contains("（偽）"), "{got}");
    // はっきり違う値は、偽
    all(&[least], &[("u(1/2)=2", false)]);
}

/// 固有値の逆数に重なる λ = π²/4 は、数値では決められない
#[test]
fn a_critical_factor_is_left_undecided() {
    let row = "u(x)=1+(( pi )^(2))/(4)@int(y,0,1)(min (x,y)u(y))";
    says(&[row], &["決められない"]);
    says(&[row, "u(1/2)"], &["誤り", "決められません"]);
}

#[test]
fn equations_that_are_not_linear_are_refused() {
    for row in ["u(x)=1+@int(y,0,1)(x y u(y)^(2))", "u(x)=1+@int(y,0,1)(x sin (u(y)))", "u(x)=1+@int(y,0,1)(u(y)u(y))", "u(x)=1+@int(y,0,1)(1/(u(y)))"] {
        says(&[row], &["誤り", "1 次でない"]);
    }
    // 形は 1 次でも、読まない形は、わけを書いて断る
    says(&["u(x)=1+@int(y,0,1)(u(1-y))"], &["誤り", "u(y) の形"]);
    // 積分の外の u(x) が打ち消し合えば、第 1 種
    says(&["u(x)=u(x)+x+@int(y,0,1)(x y u(y))"], &["誤り", "第 1 種"]);
    says(&["u(x)=1+@int(y,0,1)((u(y))/( abs(x-y)))"], &["誤り", "残差が小さくならない"]);
    // 上の端が動くものは、今までどおり微分方程式に
    says(&["u(x)=2x^(2)+@int(y,0,x)((x-y)u(y))"], &["微分して"]);
}

/// 固有値の式。x + y は (3 ± 2√3)/6、min は 1/((r − 1/2)²π²)
#[test]
fn eigenvalues_of_a_kernel() {
    let t = notes(&Sheet::new(&["@int(y,0,1)((x+y)u(y))= mu u(x)"]), 0);
    assert!(t.contains("2 個") && t.contains("√3"), "{t}");
    let t = notes(&Sheet::new(&["@int(y,0,1)(min (x,y)u(y))= mu u(x)"]), 0);
    assert!(t.contains("0.4053") && t.contains("0.04503") && t.contains("0.01621") && t.contains("無限に続きます"), "{t}");
    // 2 番目の固有関数は √2 sin(3πx/2)
    let s = Sheet::new(&["@int(y,0,1)(min (x,y)u(y))= mu u(x)"]).set("ikR", 2).scene(0);
    let l = &s.lines[0];
    for p in l.points.chunks_exact(3).step_by(40) {
        assert!((p[1] - 2f64.sqrt() * (1.5 * std::f64::consts::PI * p[0]).sin()).abs() < 1e-7, "{p:?}");
    }
    let t = notes(&Sheet::new(&["@int(y,0,1)((x+y)u(y))= mu u(x)"]).param("mu", 0.3), 0);
    assert!(t.contains("u = 0 だけが解"), "{t}");
}

/// 1 行の面積: 図の三角形の符号つき面積の和が、積分になる。棒は重みを幅にする
#[test]
fn the_signed_area_of_one_row() {
    let rows = ["u(x)=1+@int(y,0,1)(min (x,y)u(y))"];
    let area = |s: &Sheet| -> f64 {
        let scene = s.scene(0);
        let l = scene.fills.iter().find(|l| !l.name.is_empty()).unwrap();
        l.points.chunks_exact(9).zip(l.values.chunks_exact(3)).map(|(t, v)| f64::from(v[0]) * ((t[3] - t[0]) * (t[7] - t[1]) - (t[6] - t[0]) * (t[4] - t[1])).abs() / 2.0).sum()
    };
    let s = Sheet::new(&rows).set("ikShow", "row").set("ikX", 0.5);
    let want = 0.5f64.cos() + 1f64.tan() * 0.5f64.sin() - 1.0;
    assert!((area(&s) - want).abs() < 1e-5, "{} {want}", area(&s));
    // ガウスの点の棒は、少ない数でも等間隔より近い（核が折れない x₀ = 1 で）
    let s = Sheet::new(&rows).set("ikShow", "row").set("ikX", 1).set("ikBars", true).set("ikN", 4);
    let want = 1f64.cos() + 1f64.tan() * 1f64.sin() - 1.0;
    let (even, gauss) = ((area(&s) - want).abs(), (area(&s.clone().set("ikRule", "gauss")) - want).abs());
    assert!(gauss < 1e-6 && even > 1e-4, "{even} {gauss}");
    // 棒の幅は、等間隔なら同じ、ガウスの点なら違う
    let widths = |s: &Sheet| -> Vec<f64> { s.scene(0).fills.iter().find(|l| !l.name.is_empty()).unwrap().points.chunks_exact(18).map(|t| t[3] - t[0]).collect() };
    assert!(widths(&s).iter().all(|w| (w - 0.25).abs() < 1e-12));
    let g = widths(&s.clone().set("ikRule", "gauss"));
    assert!((g.iter().sum::<f64>() - 1.0).abs() < 1e-12 && g[1] > 1.5 * g[0], "{g:?}");
}

/// 展開の 4 つの見方は同じ格子・同じ色の範囲で、元 = 足した所まで + 差
#[test]
fn four_ways_to_see_an_expansion() {
    let base = Sheet::new(&["u(x)=1+@int(y,0,1)(min (x,y)u(y))"]).set("ikShow", "svd").set("ikR", 3);
    let get = |part: &str| {
        let s = base.clone().set("ikPart", part).scene(0);
        (s.cells.unwrap().raster, s.cell_style.range)
    };
    let (whole, term, sum, rest) = (get(""), get("term"), get("sum"), get("rest"));
    assert!([&term, &sum, &rest].iter().all(|v| v.1 == whole.1 && v.0.rect == whole.0.rect && v.0.w == whole.0.w));
    for k in (0..whole.0.data.len()).step_by(97) {
        assert!((whole.0.data[k] - sum.0.data[k] - rest.0.data[k]).abs() < 1e-6);
    }
    // 3 番目の項 (2/(ω²)) sin ωx sin ωy、ω = 5π/2
    let (w, n) = (2.5 * std::f32::consts::PI, term.0.w);
    let at = |k: usize| (k as f32 + 0.5) / n as f32;
    for k in (0..n * n).step_by(131) {
        let want = 2.0 / (w * w) * (w * at(k % n)).sin() * (w * at(k / n)).sin();
        assert!((term.0.data[k] - want).abs() < 1e-6, "{k}");
    }
    let t = notes(&base, 0);
    assert!(t.contains("格子の点だけの値") && t.contains("無限に続きます"), "{t}");
    // 分かれる核は、項が終わる
    let t = notes(&Sheet::new(&["u(x)=x+@int(y,0,1)((1+x y)u(y))"]).set("ikShow", "svd").set("ikR", 5), 0);
    assert!(t.contains("項は 2 個で終わり"), "{t}");
}

/// くり返しの展開: K = 1、λ = 2 の和は 1, 3, 7, …。収束するとは言わない
#[test]
fn partial_sums_of_the_iteration() {
    let s = Sheet::new(&["u(x)=1+2@int(y,0,1)(u(y))"]).set("ikShow", "steps").set("ikPart", "sum").set("ikR", 3);
    let scene = s.scene(0);
    let main = scene.lines.iter().find(|l| l.name.is_empty()).unwrap();
    assert!((main.points[1] - 7.0).abs() < 1e-9);
    let t = notes(&s, 0);
    assert!(t.contains("ふつう収束しません") && t.contains("別"), "{t}");
    // 解が無い式でも、和は見られる
    let t = notes(&Sheet::new(&["u(x)=1+@int(y,0,1)(u(y))"]).set("ikShow", "steps"), 0);
    assert!(t.contains("「解」と「差」はありません"), "{t}");
}

/// どの見方でも、行は u の定義のまま
#[test]
fn the_row_stays_a_definition() {
    for show in ["", "row", "svd", "steps"] {
        let s = Sheet::new(&["u(x)=1+@int(y,0,1)(x y u(y))"]).set("ikShow", show);
        let l = s.read(0).unwrap();
        assert_eq!(l.def.as_deref(), Some("u"), "{show}");
    }
}

/// スライダー λ を動かしても、説明の数は変わらない（下が揺れない）
#[test]
fn the_number_of_notes_does_not_change() {
    let count = |v: f64| {
        let l = Sheet::new(&["u(x)=x+ {lambda} @int(y,0,1)((1+x y)u(y))"]).param("lambda", v).read(0).unwrap();
        (l.kind.matches('（').count(), l.over.unwrap().notes.len(), l.used_params.clone())
    };
    let first = count(0.1);
    assert!(first.2.contains(&"lambda".to_string()));
    for v in [-3.0, -0.5, 0.0, 0.3, 1.0, 2.0] {
        assert_eq!(count(v), first, "{v}");
    }
    // 近似の解の行も（残差のグラフも消えない）
    let near = |v: f64| {
        let l = Sheet::new(&["u(x)=1+ {lambda} @int(y,0,1)(min (x,y)u(y))"]).param("lambda", v).read(0).unwrap();
        let o = l.over.unwrap();
        (l.kind.matches('（').count(), o.notes.len(), o.graphs.len())
    };
    for v in [-2.0, 0.0, 0.01, 2.0] {
        assert_eq!(near(v), near(1.0), "{v}");
    }
}

/// 別の方程式で決めた u を右辺に使う・逆向きの端・4 項以上の核
#[test]
fn chained_and_reversed_equations() {
    // u = 1 + 3x/4、v = u + ½∫v は ∫v = 2∫u = 11/4 で v = u + 11/8
    all(&["u(x)=1+@int(y,0,1)(x y u(y))", "v(x)=u(x)+@int(y,0,1)((v(y))/2)"], &[("v(0)=19/8", true), ("v(1)=25/8", true), ("v(0)=1", false)]);
    // 近似の解を使う方程式は、近似
    let near = ["u(x)=1+@int(y,0,1)(min (x,y)u(y))", "v(x)=u(x)+@int(y,0,1)((v(y))/2)"];
    // ∫u = sin 1 + tan 1(1 − cos 1) = tan 1
    all(&near, &[("abs(v(0)-1-tan (1))<10^(-8)", true), ("v(0)=2", false)]);
    // ∫_1^0 yu = −∫_0^1 yu: c = 1/2 − c/2 = 1/3、u = 2/3
    all(&["u(x)=1+@int(y,1,0)(y u(y))"], &[("u(0)=2/3", true), ("u(0)=2", false)]);
    // (x + y)⁸ は 9 項
    says(&["u(x)=x+@int(y,0,1)((x+y)^(8)u(y))"], &["9 個の a(x)b(y)", "厳密"]);
}

/// 値の決まっていない文字・自分の導関数・互いに相手を使う式は、わけを書いて断る（計算を止めない）
#[test]
fn what_is_missing_is_written() {
    says(&["u(x)=1+q@int(y,0,1)(y u(y))"], &["誤り", "変数 'q' はここでは使えません"]);
    says(&["u(x)=1+q@int(y,0,1)(y u(y))", "u(0)"], &["誤り", "変数 'q' はここでは使えません"]);
    says(&["u(x)=1+@int(y,0,1)(y u'(y))", "u(0)"], &["誤り", "導関数"]);
    says(&["u(x)=1+@int(y,0,1)(y u(y))+@int(t,0,2)(x u(t))", "u(0)"], &["誤り", "範囲の違う"]);
    says(&["u(x)=1+@int(y,0,1)(v(y)u(y))", "v(x)=1+@int(y,0,1)(u(y)v(y))", "u(0)"], &["誤り"]);
    says(&["u(x)=1+@int(y,0,1)(y u(y)^(2))", "u(0)"], &["誤り", "1 次でない"]);
    says(&["@int(y,0,1)(x y u(y))=1/3u(x)", "u(0)"], &["誤り", "1 つに決まりません"]);
}

/// 同次の式で、λ がちょうど固有値の逆数か（分かれる核は厳密に）
#[test]
fn homogeneous_equations() {
    let t = |v: f64| notes(&Sheet::new(&["u(x)= {lambda} @int(y,0,1)(x y u(y))"]).param("lambda", v), 0);
    assert!(t(3.0).contains("何倍でもよい") && !t(3.0).contains("9 桁"), "{}", t(3.0));
    assert!(t(2.0).contains("u = 0 だけが解"), "{}", t(2.0));
    // sin(x − y) の固有値は ±πi/2（実数でない）
    let t = notes(&Sheet::new(&["@int(y,0, pi )(sin (x-y)u(y))= mu u(x)"]), 0);
    assert!(t.contains("1.571i"), "{t}");
}

/// 積分方程式でない行の読みは変えない
#[test]
fn ordinary_integrals_are_left_alone() {
    all(&["f(x)=x^(2)"], &[("@int(t,0,1)(f(t))=1/3", true), ("@int(t,0,1)(f(t))=1/2", false)]);
    all(&["F(x)=@int(t,0,1)(x t)"], &[("F(2)=1", true), ("F(2)=2", false)]);
    all(&["u(x)=x^(2)"], &[("u(1/2)-@int(y,0,1)(u(y))=-1/12", true), ("u(1/2)-@int(y,0,1)(u(y))=1/12", false)]);
}

/// 分かれる核でも、答えの式が長くなりすぎるときは近似で（計算を止めない）。別に組んだ求積の値と比べる
#[test]
fn long_exact_answers_become_approximate() {
    let row = "u(x)=1+@int(y,0,1)((cos (x-y)+cos (2x-2y)+cos (3x-3y))u(y))";
    says(&[row], &["近似", "6 個の a(x)b(y)", "長すぎる"]);
    all(&[row], &[("abs(u(0)+0.16011326696)<10^(-8)", true), ("u(0)>0", false)]);
    // 周期の 1 周なら、どの積の積分も π か 0 で、厳密に: 1 + 右辺の積分が 0 なので u = 1
    says(&["u(x)=1+@int(y,0,2 pi )((cos (x-y)+cos (2x-2y))u(y))"], &["4 個の a(x)b(y)", "厳密"]);
}

/// 図が表示範囲に対して小さければ、「図に合わせて拡大」
#[test]
fn a_small_picture_can_be_zoomed() {
    let s = Sheet::new(&["u(x)=1+@int(y,0,1)(x y u(y))"]).set("ikShow", "row");
    assert_eq!(s.scene(0).actions.len(), 1);
    let mut near = s.clone();
    near.view = [-0.2, 1.6, -0.2, 2.0, -1.0, 1.0];
    assert!(near.scene(0).actions.is_empty(), "{:?}", near.scene(0).actions);
}

/// 場合分けの核 G(x, y)（u″ = −u − … の境界値問題の核）・場合分けの右辺・負にならない根号の積
#[test]
fn kernels_by_cases_and_roots() {
    // min(x, y) を場合分けで書いた形
    all(&["u(x)=1+@int(y,0,1)(@cases(y, y<x; x, y>=x) u(y))"], &[("abs(u(1/2)-cos (1/2)-tan (1)sin (1/2))<10^(-8)", true), ("u(1/2)>2", false)]);
    // u = x + ∫Gu、G = y(1−x)（y < x）・x(1−y): u″ = −u, u(0) = 0, u(1) = 1 で sin x/sin 1
    all(&["G(x,y)=@cases(y(1-x),y<x;x(1-y),y>=x)", "u(x)=x+@int(y,0,1)(G(x,y)u(y))"], &[("abs(u(1/2)-(sin (1/2))/(sin (1)))<10^(-8)", true), ("u(1/2)>3/5", false)]);
    // 1（x < 1/2）+ x∫yu: ∫yu = (1/8)/(1 − 1/3) = 3/16
    all(&["u(x)= @cases(1, x<((1)/(2)); 0, x>=((1)/(2))) + @int(y,0,1)(x y u(y))"], &[("abs(u(3/4)-9/64)<10^(-8)", true), ("abs(u(1/4)-67/64)<10^(-8)", true), ("u(3/4)=3/4", false)]);
    // √(xy): c = ∫√y(1 + c√y) = 2/3 + c/2 = 4/3
    all(&["u(x)=1+@int(y,0,1)(sqrt(x y)u(y))"], &[("u(1/4)=5/3", true), ("u(1)=7/3", true), ("u(1)=2", false)]);
}

/// 対角で限りなく大きくなる核。値は、特異点を引き算する別の求積と比べた
#[test]
fn weakly_singular_kernels() {
    let ln = "u(x)=1+@int(y,0,1)(ln abs(x-y)u(y))";
    says(&[ln], &["近似", "残差は最大"]);
    all(&[ln], &[("abs(u(3/4)-0.3832254)<10^(-4)", true), ("abs(u(1/4)-u(3/4))<10^(-4)", true), ("abs(u(1/4)-u(1/2))<10^(-3)", false)]);
    all(&["u(x)=1+@int(y,0,1)((u(y))/(sqrt( abs(x-y))))"], &[("abs(u(3/4)+0.464197)<10^(-4)", true), ("u(3/4)>0", false)]);
    // 端の近くでとてもゆっくり変わる解（1/ln x のような形）は、残差が小さくならないので断る
    says(&["u(x)=1+@int(y,0,1)(x^(y)u(y))"], &["誤り", "残差が小さくならない"]);
}

/// 核の図が描けない行（端が ∞）では、わけを書いて解の図のまま（誤りの行にすると、ボタンも消えて戻せない）
#[test]
fn a_kernel_without_a_picture_keeps_the_solution() {
    for show in ["row", "svd", "steps"] {
        let s = Sheet::new(&["u(x)=x+@int(y,0,∞)(e^(-x-y)u(y))"]).set("ikShow", show);
        let l = s.read(0).unwrap();
        assert_eq!(l.def.as_deref(), Some("u"), "{show}");
        assert_eq!(l.over.as_ref().map(|o| o.feature), Some("kernel"), "{show}");
        assert!(notes(&s, 0).contains("端が ∞"), "{show}");
    }
}
