//! 複素積分の物差し（`docs/plan-locus-complex-integral.md` の Z0）。
//!
//! 各行は、LaTeX の形（Z1 で書けるようにする）と、今でも書ける「手で媒介変数にした形」（`@int(s, a, b)(f(γ(s)) γ'(s))`）を持つ。
//! 手で媒介変数にした形は今の値を守るテスト。LaTeX の形の行は、Z1 で計算エンジンの文字列（`latex.ts` の写し方。
//! `web/src/lib/latex.test.ts` で同じ文字列になるか確かめる）を `engine` に書いた。経路に近い極・経路の上の極は Z2、留数は Z3。

use graph_core::eval::{Params, Program};
use graph_core::parser::parse;
use num_complex::Complex64 as C;
use std::f64::consts::{E, PI};

/// 展開してから Program で計算した複素数（エラーの中身も読める）
fn cval(src: &str, defs: &str) -> Result<C, String> {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    let e = graph_core::expand::expand(&parse(src).map_err(|e| e.to_string())?, &Default::default())?;
    let p = Program::compile_with(&e, &[], &Params::new())?;
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    Ok(o[0])
}

/// 正解
enum Want {
    Value(C),
    /// エラー（経路の上の特異点）。文言に含まれる語
    Error(&'static str),
}

struct Row {
    /// LaTeX の形
    latex: &'static str,
    /// LaTeX の形を計算エンジンの文字列にしたもの（Z1 で決める。まだなら None）
    engine: Option<&'static str>,
    /// 手で媒介変数にした形（今でも書ける。None は書けない行: 留数）
    manual: Option<&'static str>,
    want: Want,
    /// 誤差の目安
    tol: f64,
}

fn i() -> C {
    C::new(0.0, 1.0)
}

fn rows() -> Vec<Row> {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    let one_i = C::new(1.0, 1.0);
    vec![
        Row {
            latex: r"\oint_{|z|=1}\frac{1}{z}\,dz",
            engine: Some("@intset((z),abs(z)=1; {d_z})(((1)/(z)))"),
            manual: Some("@int(s,0,2*pi)((1/e^(i*s))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=2}\frac{e^z}{z-1}\,dz",
            engine: Some("@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-1)))"),
            manual: Some("@int(s,0,2*pi)((e^(2e^(i*s))/(2e^(i*s)-1))*2i*e^(i*s))"),
            want: Want::Value(two_pi_i * E),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=1}\bar{z}\,dz",
            engine: Some("@intset((z),abs(z)=1; {d_z})(conj(z))"),
            manual: Some("@int(s,0,2*pi)(conj(e^(i*s))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-10,
        },
        Row {
            latex: r"\int_{[0,1+i]}z^2\,dz",
            engine: Some("@intset(z,0<=z<=1+i; {d_z})(z^(2))"),
            manual: Some("@int(s,0,1)(((1+i)*s)^2*(1+i))"),
            want: Want::Value(one_i * one_i * one_i / 3.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\int_{0\to1\to1+i}z^2\,dz",
            engine: Some("@intset([0,1,1+i]; {d_z})(z^(2))"),
            manual: Some("@int(s,0,1)(s^2) + @int(s,0,1)((1+i*s)^2*i)"),
            want: Want::Value(one_i * one_i * one_i / 3.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=1}\frac{1}{z-0.999}\,dz",
            engine: Some("@intset((z),abs(z)=1; {d_z})(((1)/(z-0.999)))"),
            manual: Some("@int(s,0,2*pi)((1/(e^(i*s)-0.999))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-8,
        },
        Row {
            latex: r"\oint_{|z|=1}\frac{1}{z-1}\,dz",
            engine: Some("@intset((z),abs(z)=1; {d_z})(((1)/(z-1)))"),
            manual: Some("@int(s,0,2*pi)((1/(e^(i*s)-1))*i*e^(i*s))"),
            want: Want::Error("特異点"),
            tol: 0.0,
        },
        Row {
            latex: r"\oint_{|z|=4}\frac{1}{\sin z}\,dz",
            engine: Some("@intset((z),abs(z)=4; {d_z})(((1)/(sin z)))"),
            manual: Some("@int(s,0,2*pi)((1/sin(4e^(i*s)))*4i*e^(i*s))"),
            // 中の極 0, ±π の留数 1, −1, −1 の和が −1
            want: Want::Value(-two_pi_i),
            tol: 1e-10,
        },
        Row {
            latex: r"\operatorname{Res}_{z=i}\frac{1}{1+z^2}",
            engine: Some("@res(z,i) ((1)/(1+z^(2)))"),
            manual: None,
            want: Want::Value(-i() / 2.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\operatorname{Res}_{z=0}e^{1/z}",
            engine: Some("@res(z,0) e^(1/z)"),
            manual: None,
            want: Want::Value(C::new(1.0, 0.0)),
            tol: 1e-10,
        },
    ]
}

fn check(src: &str, want: &Want, tol: f64) -> Result<(), String> {
    match (cval(src, ""), want) {
        (Ok(v), Want::Value(w)) if (v - w).norm() <= tol * (1.0 + w.norm()) => Ok(()),
        (Ok(v), Want::Value(w)) => Err(format!("{src}: {v}（正解 {w}）")),
        (Err(e), Want::Error(word)) if e.contains(word) => Ok(()),
        (Ok(v), Want::Error(_)) => Err(format!("{src}: エラーになるはずが {v}")),
        (Err(e), _) => Err(format!("{src}: {e}")),
    }
}

fn manual_row(latex: &str) -> Row {
    rows().into_iter().find(|r| r.latex == latex).unwrap()
}

/// 今でも通る行: 手で媒介変数にした形の 1〜5 行目（正則な関数・正則でない z̄・経路によらない値）
#[test]
fn manual_parametrisations_today() {
    let rs = rows();
    for k in 0..5 {
        let r = &rs[k];
        check(r.manual.unwrap(), &r.want, r.tol).unwrap_or_else(|e| panic!("{}: {e}", r.latex));
    }
}

/// Z2: 極が経路に近い（Z2 の前は NaN）
#[test]
fn pole_near_the_path() {
    let r = manual_row(r"\oint_{|z|=1}\frac{1}{z-0.999}\,dz");
    check(r.manual.unwrap(), &r.want, r.tol).unwrap();
}

/// Z2: 極が経路の上（Z2 の前は主値 πi を黙って返した）
#[test]
fn pole_on_the_path_is_an_error() {
    let r = manual_row(r"\oint_{|z|=1}\frac{1}{z-1}\,dz");
    check(r.manual.unwrap(), &r.want, r.tol).unwrap();
}

/// Z2: 中の極が 3 つの 1/sin z（|z| = 4。Z2 の前は値が複素数の決まった点数の求積で NaN）
#[test]
fn sine_poles_inside() {
    let r = manual_row(r"\oint_{|z|=4}\frac{1}{\sin z}\,dz");
    check(r.manual.unwrap(), &r.want, r.tol).unwrap();
}

/// 表の行のうち LaTeX の形を計算エンジンの文字列で確かめる（`engine` が無い行は誤り）
fn latex_rows(range: std::ops::Range<usize>) {
    let mut bad = Vec::new();
    for r in &rows()[range] {
        match r.engine {
            Some(src) => {
                if let Err(e) = check(src, &r.want, r.tol) {
                    bad.push(e);
                }
            }
            None => bad.push(format!("{}: 計算エンジンの文字列がまだ無い", r.latex)),
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Z1: LaTeX の形の 1〜5 行目（円・正則でない z̄・線分・折れ線）。文字列は `latex.test.ts` で latex.ts の写し方と同じか確かめる
#[test]
fn latex_forms() {
    latex_rows(0..5);
}

/// Z2: 極が経路に近い・上にある行、1/sin z の積分（`engine` は書いてある。1/sin z の値は Z3 の留数定理で `residue_theorem` が確かめる）
#[test]
fn latex_forms_singular() {
    latex_rows(5..8);
}

/// Z3: 留数の行（\operatorname{Res}_{z=i}\frac{1}{1+z^2}・真性特異点 e^{1/z}）
#[test]
fn latex_forms_residue() {
    latex_rows(8..10);
}

/// 値を比べる（展開・計算の誤りは失敗）
fn value(src: &str, defs: &str) -> C {
    cval(src, defs).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn near(src: &str, defs: &str, want: C) {
    let v = value(src, defs);
    assert!((v - want).norm() <= 1e-10 * (1.0 + want.norm()), "{src}: {v}（正解 {want}）");
}

/// Z1 の経路の書き方（表の外）: 中心のずれた円・係数のある円・媒介変数・名前で定義した経路・端が複素数の定積分・弧長 |dz|
#[test]
fn path_forms() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    // |z − 1| = 1 と |2z − 2| = 1（中心 1。係数で割っても反時計回り）
    near("@intset((z),abs(z-1)=1; {d_z})(1/(z-1))", "", two_pi_i);
    near("@intset((z),abs(2z-2)=1; {d_z})(1/(z-1))", "", two_pi_i);
    // 中心・半径がパラメータの式でもよい（a = 0.5 の極は |z| = 1 の中）
    let mut ps = Params::new();
    ps.insert("a".into(), C::new(0.5, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let e = graph_core::expand::expand(&parse("@intset((z),abs(z)=2a+1; {d_z})(1/(z-a))").unwrap(), &ps).unwrap();
    let p = Program::compile_with(&e, &[], &ps).unwrap();
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    assert!((o[0] - two_pi_i).norm() < 1e-10, "{}", o[0]);
    drop(_d);
    // 媒介変数の経路（半円 0 ≤ t ≤ π の ∫ dz/z = πi）
    near("@intset(e^(it),0<=t<=pi; {d_z})(1/z)", "", C::new(0.0, PI));
    // 名前で定義した経路（範囲 0 ≤ t ≤ 2π）と、範囲を書いた形
    near("@intset({gamma}; {d_z})(1/z)", "{gamma}(t)=2e^(it)", two_pi_i);
    near("@intset({gamma}(t),0<=t<=1; {d_z})(z)", "{gamma}(t)=(1+i)t", C::new(0.0, 1.0));
    // 被積分関数が定義した関数の名前
    near("@intset((z),abs(z)=1; {d_z})(f)", "f(z)=1/z", two_pi_i);
    // 端が複素数の定積分は線分: ∫_0^{1+i} e^z dz = e^{1+i} − 1、∫_0^i z̄ dz = 1/2（正則でない）
    near("@int(z,0,1+i)(e^z)", "", C::new(1.0, 1.0).exp() - 1.0);
    near("@int(z,0,i)(conj(z))", "", C::new(0.5, 0.0));
    // 弧長 |dz|: 円周 2π、折れ線 0 → 1 → 1 + i の長さ 2、∮_{|z|=1} |dz|/z = 0
    near("@intset((z),abs(z)=1; {absd_z})(1)", "", C::new(2.0 * PI, 0.0));
    near("@intset([0,1,1+i]; {absd_z})(1)", "", C::new(2.0, 0.0));
    near("@intset([0,1+i]; {absd_z})(1)", "", C::new(2f64.sqrt(), 0.0));
    near("@intset((z),abs(z)=1; {absd_z})(1/z)", "", C::new(0.0, 0.0));
    // |z|² は円の上で 1（abs のまま置き換えて意味が合う）
    near("@intset((z),abs(z)=1; {d_z})(abs(z)^2)", "", C::new(0.0, 0.0));
    near("@intset((z),abs(z)=1; {d_z})(Re(z))", "", C::new(0.0, PI));
}

/// Z1 の誤り: 半径が正でない円・定義の無い経路の名前・媒介変数が 2 つ・|dz| を座標の積分に
#[test]
fn path_errors() {
    for (src, word) in [
        ("@intset((z),abs(z)=-1; {d_z})(1/z)", "半径"),
        ("@intset({gamma}; {d_z})(1/z)", "定義"),
        ("@intset(e^(it)+s,0<=t<=1,0<=s<=1; {d_z})(z)", "1 つ"),
        ("@intset((x,y),0<=x<=1,0<=y<=1; {absd_z})(1)", "|dz|"),
    ] {
        match cval(src, "") {
            Err(e) => assert!(e.contains(word), "{src}: {e}"),
            Ok(v) => panic!("{src}: 誤りになるはずが {v}"),
        }
    }
}

/// 壊してはいけないもの: 3 次元の座標 z を使う今の積分（∭ … dz・空間の曲線の上の P dz・区間の ∫ z dz）
#[test]
fn coordinate_z_is_unchanged() {
    near("@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1; {d_x},{d_y},{d_z})(z)", "", C::new(0.5, 0.0));
    // ∫_C z dz、C: (cos t, sin t, t)、0 ≤ t ≤ 2π は ∫ t dt = 2π²
    near("@intset((cos t, sin t, t),0<=t<=2 pi; {d_z})(z)", "", C::new(2.0 * PI * PI, 0.0));
    near("@intset(z,0<=z<=2; {d_z})(z)", "", C::new(2.0, 0.0));
    near("@int(z,0,2)(z)", "", C::new(2.0, 0.0));
}

// ---- Z3: 留数・回転数・留数定理（特異点の一覧は手で渡す。Z2 の特異点探しとつなぐのは後）----

use graph_core::contour::{self, winding};
use graph_core::residue::{residue, theorem};

fn ex(src: &str) -> graph_core::parser::Expr {
    graph_core::expand::expand(&parse(src).unwrap(), &Params::new()).unwrap()
}

fn res(src: &str, a: C) -> graph_core::residue::Residue {
    residue(&ex(src), "z", a, &[], &Params::new()).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn close(v: C, want: C, tol: f64) -> bool {
    (v - want).norm() <= tol * (1.0 + want.norm())
}

/// 留数: 1 位・2 位の極、ほかの極が近い（半径を半分にしていく）、三角関数の極、正則な点（0）、真性特異点（数値の値）
#[test]
fn residues() {
    let pi = C::new(PI, 0.0);
    for (src, a, want, exact) in [
        ("1/(1+z^2)", i(), -i() / 2.0, true),
        ("e^z/(z-1)", C::new(1.0, 0.0), C::new(E, 0.0), true),
        ("z/(z-1)^2", C::new(1.0, 0.0), C::new(1.0, 0.0), true),
        ("1/z^2", C::new(0.0, 0.0), C::new(0.0, 0.0), true),
        // ほかの極 0.3 が半径 1 の円の中（一覧は渡さない）
        ("1/(z(z-0.3))", C::new(0.0, 0.0), C::new(-1.0 / 0.3, 0.0), true),
        ("1/sin(z)", pi, C::new(-1.0, 0.0), true),
        ("cot(z)", C::new(0.0, 0.0), C::new(1.0, 0.0), true),
        ("e^(i z)/(z^2+1)^2", i(), C::new(0.0, -1.0 / (2.0 * E)), true),
        // 正則な点の留数は 0
        ("sin(z)", C::new(0.5, 0.0), C::new(0.0, 0.0), true),
        // 真性特異点: ローラン展開の道は使えず、台形則の値
        ("e^(1/z)", C::new(0.0, 0.0), C::new(1.0, 0.0), false),
        ("z^2 sin(1/z)", C::new(0.0, 0.0), C::new(-1.0 / 6.0, 0.0), false),
    ] {
        let r = res(src, a);
        assert!(close(r.value, want, 1e-10), "Res_{{z={a}}} {src} = {}（正解 {want}）", r.value);
        assert_eq!(r.exact, exact, "{src}: exact");
    }
    // 台形則の値の丸めの残り（e^{1/z} の虚部 10⁻¹⁸）は 0 にする（画面に「1 − 9.5 × 10⁻¹⁸i」と出ないように）
    assert_eq!(res("e^(1/z)", C::new(0.0, 0.0)).value.im, 0.0);
    // 一覧を渡せば、半径はほかの特異点までの距離の半分より小さい
    let r = residue(&ex("1/(z(z-0.3))"), "z", C::new(0.0, 0.0), &[C::new(0.3, 0.0)], &Params::new()).unwrap();
    assert!(r.radius <= 0.15 && close(r.value, C::new(-1.0 / 0.3, 0.0), 1e-10), "{r:?}");
}

/// 留数が決まらない点（枝分かれ）は誤り
#[test]
fn residue_errors() {
    for src in ["sqrt(z)", "ln(z)"] {
        let e = residue(&ex(src), "z", C::new(0.0, 0.0), &[], &Params::new()).map(|r| r.value);
        assert!(matches!(&e, Err(m) if m.contains("留数")), "{src}: {e:?}");
    }
    // 行の形: 点が数でない
    match cval("@res(z,x)(1/z)", "") {
        Err(e) => assert!(e.contains("留数の点"), "{e}"),
        Ok(v) => panic!("誤りになるはずが {v}"),
    }
}

/// 行の形 @res(z, a) f: 定義した関数・パラメータの点
#[test]
fn residue_rows() {
    near("@res(z,2)(f)", "f(z)=z^2/(z-2)", C::new(4.0, 0.0));
    near("@res(w,0)(1/(w^3-w^2))", "", C::new(-1.0, 0.0));
    let mut ps = Params::new();
    ps.insert("a".into(), C::new(0.5, 0.5));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let e = graph_core::expand::expand(&parse("@res(z,a)(e^z/(z-a))").unwrap(), &ps).unwrap();
    let p = Program::compile_with(&e, &[], &ps).unwrap();
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    assert!(close(o[0], C::new(0.5, 0.5).exp(), 1e-10), "{}", o[0]);
}

/// 留数の点のすぐ近くにほかの極がある（Z2 の特異点探しで見つけて、留数の円をその距離より小さくする。Z2 と Z3 をつないだ所）
#[test]
fn residue_with_a_close_pole() {
    // Res_{z=0} 1/(z(z−d)) = −1/d
    for d in [0.3, 1e-2, 1e-3, 1e-5, 1e-6, 1e-8] {
        near(&format!("@res(z,0)(1/(z(z-{d})))"), "", C::new(-1.0 / d, 0.0));
    }
}

fn unit_circle(r: f64) -> contour::Contour {
    use graph_core::parser::Expr;
    contour::circle(&Expr::Var("z".into()), &Expr::Num(r), "z").unwrap().unwrap()
}

/// 回転数: 円の中・外、逆向き・2 周、折れ線の四角、閉じていない経路・経路の上の点は誤り
#[test]
fn winding_numbers() {
    use graph_core::parser::Expr;
    let ps = Params::new();
    let c = unit_circle(1.0);
    assert_eq!(winding(&c, C::new(0.5, 0.2), &ps), Ok(1));
    assert_eq!(winding(&c, C::new(1.5, 0.0), &ps), Ok(0));
    assert_eq!(winding(&c, C::new(0.999999, 0.0), &ps), Ok(1));
    assert_eq!(winding(&c, C::new(1.000001, 0.0), &ps), Ok(0));
    assert!(winding(&c, C::new(1.0, 0.0), &ps).is_err());
    let tvar = |src: &str| ex(src);
    let two = contour::param(&tvar("e^(2i t)"), "t", Expr::Num(0.0), Expr::Num(2.0 * PI), contour::Shape::Param).unwrap();
    assert_eq!(winding(&two, C::new(0.1, 0.0), &ps), Ok(2));
    let back = contour::param(&tvar("e^(-i t)"), "t", Expr::Num(0.0), Expr::Num(2.0 * PI), contour::Shape::Param).unwrap();
    assert_eq!(winding(&back, C::new(0.0, 0.0), &ps), Ok(-1));
    let pts: Vec<Expr> = ["0", "1", "1+i", "i", "0"].iter().map(|p| ex(p)).collect();
    let square = contour::polyline(&pts).unwrap();
    assert_eq!(winding(&square, C::new(0.5, 0.5), &ps), Ok(1));
    assert_eq!(winding(&square, C::new(1.5, 0.5), &ps), Ok(0));
    assert!(winding(&square, C::new(0.5, 0.0), &ps).is_err());
    let open = contour::polyline(&pts[..4]).unwrap();
    assert!(matches!(winding(&open, C::new(0.5, 0.5), &ps), Err(e) if e.contains("閉じた")));
}

/// 行の形 @ind(経路; a)（経路は @intset の範囲と同じ書き方）
#[test]
fn winding_rows() {
    near("@ind((z),abs(z)=1; 0.5)", "", C::new(1.0, 0.0));
    near("@ind((z),abs(z-3)=1; 0.5)", "", C::new(0.0, 0.0));
    near("@ind(e^(2it),0<=t<=2pi; 0)", "", C::new(2.0, 0.0));
    near("@ind([0,1,1+i,i,0]; 0.5+0.5i)", "", C::new(1.0, 0.0));
    near("@ind({gamma}; 0)", "{gamma}(t)=2e^(-it)", C::new(-1.0, 0.0));
    for (src, word) in [("@ind((z),abs(z)=1; 1)", "経路の上"), ("@ind([0,1,i]; 0.2)", "閉じた"), ("@ind(0.5; 1)", "回転数")] {
        match cval(src, "") {
            Err(e) => assert!(e.contains(word), "{src}: {e}"),
            Ok(v) => panic!("{src}: 誤りになるはずが {v}"),
        }
    }
}

/// 留数定理（Z0 の 8 行目）: ∮_{|z|=4} dz / sin z = 2πi (1 − 1 − 1) = −2πi。特異点は手で渡す（経路の外の ±2π は数えない）
#[test]
fn residue_theorem() {
    let ps = Params::new();
    let poles: Vec<C> = [-2.0, -1.0, 0.0, 1.0, 2.0].iter().map(|k| C::new(k * PI, 0.0)).collect();
    let t = theorem(&unit_circle(4.0), &ex("1/sin(z)"), "z", &poles, &ps).unwrap();
    let want = manual_row(r"\oint_{|z|=4}\frac{1}{\sin z}\,dz");
    let Want::Value(w) = want.want else { unreachable!() };
    assert!(close(t.value, w, 1e-10), "{}（正解 {w}）", t.value);
    assert_eq!(t.rows.len(), 3);
    assert!(t.rows.iter().all(|r| r.index == 1 && r.residue.exact));
    assert_eq!(t.flat().len(), 15);
    let text = t.latex();
    assert!(text.contains(r"\operatorname{Res}_{z=0} f") && text.contains("-6.283185307"), "{text}");
    // 積分の値（Z1 の道）と同じ: ∮_{|z|=2} e^z / (z − 1) dz = 2πi e
    let t = theorem(&unit_circle(2.0), &ex("e^z/(z-1)"), "z", &[C::new(1.0, 0.0)], &ps).unwrap();
    let direct = value("@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-1)))", "");
    assert!(close(t.value, direct, 1e-10), "{} と {direct}", t.value);
    // 中に特異点が無ければ 0
    let t = theorem(&unit_circle(0.5), &ex("1/sin(z)-1/z"), "z", &poles[1..2], &ps).unwrap();
    assert!(t.rows.is_empty() && t.value == C::new(0.0, 0.0) && t.latex().contains("特異点がない"));
    // 経路の上の特異点は誤り
    assert!(theorem(&unit_circle(PI), &ex("1/sin(z)"), "z", &poles, &ps).is_err());
    // 2 周する経路は回転数 2
    let two = contour::param(&ex("2e^(2i t)"), "t", graph_core::parser::Expr::Num(0.0), graph_core::parser::Expr::Num(2.0 * PI), contour::Shape::Param).unwrap();
    let t = theorem(&two, &ex("1/(z(z-1))"), "z", &[C::new(0.0, 0.0), C::new(1.0, 0.0)], &ps).unwrap();
    assert!(t.rows.iter().all(|r| r.index == 2) && close(t.value, C::new(0.0, 0.0), 1e-10), "{t:?}");
}

// ---- 描き方（Z4）: 図の記録（経路・途中までの値・特異点）と、留数定理の内訳 ----

/// 式を展開して、積分の値・図の記録・説明を読む
fn report(src: &str, defs: &str) -> (C, Option<contour::Report>, Vec<String>) {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    let e = graph_core::expand::expand(&parse(src).unwrap(), &Default::default()).unwrap_or_else(|e| panic!("{src}: {e}"));
    let p = Program::compile_with(&e, &[], &Params::new()).unwrap();
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    (o[0], graph_core::expand::contour_report(), graph_core::expand::notes())
}

/// 途中までの値の列: 始めは (始点, 0)、終わりは (終点, 積分の値)（10⁻⁸。計画の完了の条件）。経路の点は経路の上
fn check_partial(src: &str, r: &contour::Report, v: C) {
    let p = &r.partial;
    assert!(p.len() >= 257, "{src}: 途中の値 {}", p.len());
    assert_eq!(p[0].1, C::new(0.0, 0.0));
    assert!((p[0].0 - r.path[0]).norm() < 1e-12, "{src}: 始点");
    let last = p[p.len() - 1];
    assert!((last.1 - v).norm() <= 1e-8 * v.norm().max(1.0), "{src}: 終点の値 {}（積分 {v}）", last.1);
    assert!((last.0 - r.path[r.path.len() - 1]).norm() < 1e-9, "{src}: 終点");
}

/// 留数定理の内訳の行 (特異点, 留数, 回転数) を、特異点の実部の順に
fn theorem_rows(r: &contour::Report) -> Vec<(C, C, i64)> {
    let mut rows: Vec<(C, C, i64)> = r.theorem.as_ref().expect("留数定理の表").rows.iter().map(|t| (t.at, t.residue.value, t.index)).collect();
    rows.sort_by(|a, b| (a.0.re, a.0.im).partial_cmp(&(b.0.re, b.0.im)).unwrap());
    rows
}

#[test]
fn contour_report_rows() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    // 表の 1 行目: 中の極 0（留数 1）
    let src = "@intset((z),abs(z)=1; {d_z})(((1)/(z)))";
    let (v, r, _) = report(src, "");
    let r = r.expect("図の記録");
    assert!(r.closed && r.path.len() > 500);
    assert!((r.value - v).norm() == 0.0);
    check_partial(src, &r, v);
    // 途中まで（半周）の値は πi
    let half = r.partial[r.partial.len() / 2].1;
    assert!((half - C::new(0.0, PI)).norm() < 1e-9, "半周 {half}");
    let rows = theorem_rows(&r);
    assert_eq!(rows.len(), 1);
    assert!((rows[0].0).norm() < 1e-9 && (rows[0].1 - 1.0).norm() < 1e-10 && rows[0].2 == 1, "{rows:?}");
    assert!(r.marks.iter().any(|m| m.s.z.norm() < 1e-9 && m.index == Some(1) && m.residue.is_some()));
    // 8 行目: 中の極 0, ±π（留数 1, −1, −1）。経路の外の ±2π は内訳に入れない
    let src = "@intset((z),abs(z)=4; {d_z})(((1)/(sin z)))";
    let (v, r, _) = report(src, "");
    let r = r.unwrap();
    check_partial(src, &r, v);
    let rows = theorem_rows(&r);
    assert_eq!(rows.len(), 3, "{rows:?}");
    for ((a, res, k), (wa, wr)) in rows.iter().zip([(-PI, -1.0), (0.0, 1.0), (PI, -1.0)]) {
        assert!((a - C::new(wa, 0.0)).norm() < 1e-9 && (res - C::new(wr, 0.0)).norm() < 1e-10 && *k == 1, "{rows:?}");
    }
    assert!((r.theorem.as_ref().unwrap().value + two_pi_i).norm() < 1e-9);
    // 6 行目: 経路のすぐ近くの極（0.999）
    let src = "@intset((z),abs(z)=1; {d_z})(((1)/(z-0.999)))";
    let (v, r, _) = report(src, "");
    let r = r.unwrap();
    check_partial(src, &r, v);
    let rows = theorem_rows(&r);
    assert!(rows.len() == 1 && (rows[0].0 - 0.999).norm() < 1e-9 && (rows[0].1 - 1.0).norm() < 1e-9, "{rows:?}");
    // 2 行目: e^z / (z − 1)、留数 e
    let src = "@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-1)))";
    let (v, r, _) = report(src, "");
    let r = r.unwrap();
    check_partial(src, &r, v);
    let rows = theorem_rows(&r);
    assert!(rows.len() == 1 && (rows[0].1 - E).norm() < 1e-10, "{rows:?}");
    // 中に特異点が無い: 内訳は空で 0
    let (_, r, _) = report("@intset((z),abs(z)=1; {d_z})(z^2)", "");
    assert!(r.unwrap().theorem.unwrap().rows.is_empty());
}

/// サンプル（コーシーの定理）: 半径を広げて極 2 をまたぐと、値が −πi から πi(e² − 1) に飛ぶ
#[test]
fn contour_report_radius_jump() {
    for (radius, want) in [(1.0, C::new(0.0, -PI)), (3.0, C::new(0.0, PI * (E * E - 1.0)))] {
        let src = format!("@intset((z),abs(z)={radius}; {{d_z}})(((e^(z))/(z(z-2))))");
        let (v, r, _) = report(&src, "");
        assert!((v - want).norm() < 1e-9, "{src}: {v}（正解 {want}）");
        let r = r.unwrap();
        check_partial(&src, &r, v);
        let t = r.theorem.as_ref().unwrap();
        assert_eq!(t.rows.len(), if radius < 2.0 { 1 } else { 2 });
        assert!((t.value - want).norm() < 1e-9);
        // 経路の外の極にも印（回転数 0・留数つき）
        if radius < 2.0 {
            assert!(r.marks.iter().any(|m| (m.s.z - 2.0).norm() < 1e-9 && m.index == Some(0) && m.residue.is_some_and(|x| (x - E * E / 2.0).norm() < 1e-9)), "{:?}", r.marks);
        }
    }
}

/// サンプル（実積分を半円の経路で）: ∮ dz/(1 + z²) = π（中の極 i、留数 −i/2）。経路は場合分けで書いた名前の経路
#[test]
fn contour_report_semicircle() {
    let defs = "{gamma}(t)=@cases(3(2t/pi-1), t<=pi; 3e^(i(t-pi)))";
    let src = "@intset({gamma}; {d_z})(1/(1+z^2))";
    let (v, r, _) = report(src, defs);
    assert!((v - PI).norm() < 1e-9, "{v}");
    let r = r.unwrap();
    assert!(r.closed);
    check_partial(src, &r, v);
    // 半分（実軸の上の区間 [−3, 3]）まで: 2 arctan 3
    let mid = r.partial.iter().find(|(g, _)| (g - C::new(3.0, 0.0)).norm() < 1e-9).expect("実軸の右端の点");
    assert!((mid.1 - 2.0 * 3f64.atan()).norm() < 1e-9, "{}", mid.1);
    let rows = theorem_rows(&r);
    assert!(rows.len() == 1 && (rows[0].0 - i()).norm() < 1e-9 && (rows[0].1 + i() / 2.0).norm() < 1e-10, "{rows:?}");
    // 下の極 −i には印だけ（回転数 0）
    assert!(r.marks.iter().any(|m| (m.s.z + i()).norm() < 1e-9 && m.index == Some(0)));
}

/// 表を出さない式: 正則でない（z̄）・閉じていない経路・真性特異点（内訳の和が合わない、か極でない特異点）
#[test]
fn contour_report_without_table() {
    // z̄: 正則でないので内訳を作らない（説明も足さない）
    let (_, r, notes) = report("@intset((z),abs(z)=1; {d_z})(conj(z))", "");
    let r = r.unwrap();
    assert!(r.theorem.is_none() && !r.partial.is_empty());
    assert!(!notes.iter().any(|n| n.contains("留数")), "{notes:?}");
    // 線分: 閉じていない。途中までの値の終点は (1 + i)³/3
    let src = "@intset((z),0<=z<=1+i; {d_z})(z^2)";
    let src = if report(src, "").1.is_some() { src } else { "@int(z,0,1+i)(z^2)" };
    let (v, r, _) = report(src, "");
    let r = r.unwrap();
    assert!(!r.closed && r.theorem.is_none());
    assert!((v - C::new(1.0, 1.0).powi(3) / 3.0).norm() < 1e-12);
    check_partial(src, &r, v);
    // e^{1/z}: 値は 2πi。特異点 0 は極でないので、内訳は出さずに説明に一言
    let (v, r, notes) = report("@intset((z),abs(z)=1; {d_z})(e^(1/z))", "");
    assert!((v - C::new(0.0, 2.0 * PI)).norm() < 1e-9, "{v}");
    assert!(r.unwrap().theorem.is_none());
    assert!(notes.iter().any(|n| n.contains("留数")), "{notes:?}");
}

// ---- Z5: 多価関数を経路に沿って続ける（出発は主値。枝の切れ目を通らなければ今までの値） ----

/// 説明の 1 行（「√ を経路に沿って続けました（出発は主値）」）があるか
fn continued_note(notes: &[String]) -> bool {
    notes.iter().any(|n| n.contains("を経路に沿って続けました（出発は主値）"))
}

/// 続けた値で積分する: 計画の完了の条件 ∮_{|z|=1} √z dz = −4/3 と、log・累乗・2 周・分岐点を 2 つ囲む円・原点を囲まない円・
/// 弧長・arcsin・始めや終わりが分岐点の経路（正解は原始関数を経路に沿って続けた値の差）
#[test]
fn continued_multivalued_integrals() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    let turn = |a: f64| C::from_polar(1.0, 2.0 * PI * a);
    let sqrt2 = 2f64.sqrt();
    for (src, want) in [
        // 1 周で √ の符号が変わる: (2/3) z^{3/2} の差 (2/3)(−1 − 1)。主値のままだと −4i/3
        ("@intset((z),abs(z)=1; {d_z})(sqrt(z))", C::new(-4.0 / 3.0, 0.0)),
        // log z は 1 周で 2πi 増える: z log z − z の差 2πi（主値のままだと −2πi）
        ("@intset((z),abs(z)=1; {d_z})(ln(z))", two_pi_i),
        // 有理数の累乗 z^{1/3}: (3/4)(e^{2πi·4/3} − 1)
        ("@intset((z),abs(z)=1; {d_z})(z^(1/3))", 0.75 * (turn(4.0 / 3.0) - 1.0)),
        // 有理数でない累乗 z^{√2}: (e^{2πi√2} − 1)/(1 + √2)
        ("@intset((z),abs(z)=1; {d_z})(z^(sqrt(2)))", (turn(sqrt2) - 1.0) / (1.0 + sqrt2)),
        ("@intset((z),abs(z)=1; {d_z})(1/sqrt(z))", C::new(-4.0, 0.0)),
        ("@intset((z),abs(z)=3; {d_z})(sqrt(z))", C::new(-4.0 / 3.0 * 27f64.sqrt(), 0.0)),
        // 2 周: log は 4πi、√ は元の枝に戻って 0（log は窓を動かして続ける）
        ("@intset(e^(2it),0<=t<=2pi; {d_z})(ln(z))", 2.0 * two_pi_i),
        ("@intset(e^(2it),0<=t<=2pi; {d_z})(sqrt(z))", C::new(0.0, 0.0)),
        // 分岐点 ±1 を両方囲む円では元の枝に戻る: √(z² − 1) = z − 1/(2z) − … の 1/z の係数から 2πi × (−1/2)（主値のままだと 0）
        ("@intset((z),abs(z)=2; {d_z})(sqrt(z^2-1))", C::new(0.0, -PI)),
        // 原点を囲まない円（負の実軸を 2 回またぐ）: 正則なので 0（主値のままだと −5.59i）
        ("@intset((z),abs(z+2)=1; {d_z})(sqrt(z))", C::new(0.0, 0.0)),
        // 分岐点 0.999 を囲む: −(4/3)(0.001)^{3/2}
        ("@intset((z),abs(z)=1; {d_z})(sqrt(z-0.999))", C::new(-4.0 / 3.0 * 0.001f64.powf(1.5), 0.0)),
        // 弧長 |dz|: ∫ e^{it/2} dt = 4i
        ("@intset((z),abs(z)=1; {absd_z})(sqrt(z))", C::new(0.0, 4.0)),
        // 正則でない因子があってもよい: z̄ = 1/z の上で ∮ z^{−1/2} dz = −4
        ("@intset((z),abs(z)=1; {d_z})(conj(z)*sqrt(z))", C::new(-4.0, 0.0)),
        // arcsin(2z): 分岐点 ±1/2 を両方囲むと 2π 増える。z arcsin 2z の差 2π（残りの ∮ 2z/√(1 − 4z²) dz は 0）
        ("@intset((z),abs(z)=1; {d_z})(asin(2z))", C::new(2.0 * PI, 0.0)),
        // 終わりが分岐点 0 の折れ線（負の実軸の上の角 −1 をまたぐ）: (2/3)(0 − 1)
        ("@intset([1,i,-1,-i,0]; {d_z})(sqrt(z))", C::new(-2.0 / 3.0, 0.0)),
        // 始めが分岐点 0: 出発は 2 つ目の点の主値。−i では √ が e^{3πi/4}、(2/3) z^{3/2} = (2/3) e^{iπ/4}
        ("@intset([0,1,i,-1,-i]; {d_z})(sqrt(z))", C::from_polar(2.0 / 3.0, PI / 4.0)),
        // 始めが分岐点の渦巻き (t/2π) e^{it}: 終わり 1 で √ が −1、(2/3)(−1 − 0)
        ("@intset((t/(2pi))e^(it),0<=t<=2pi; {d_z})(sqrt(z))", C::new(-2.0 / 3.0, 0.0)),
    ] {
        let (v, _, notes) = report(src, "");
        assert!((v - want).norm() <= 1e-10 * (1.0 + want.norm()), "{src}: {v}（正解 {want}）");
        assert!(continued_note(&notes), "{src}: {notes:?}");
    }
    // 名前が並ぶ: √ と log
    let (_, _, notes) = report("@intset((z),abs(z)=1; {d_z})(sqrt(z)+ln(z))", "");
    assert!(notes.iter().any(|n| n == "√・log を経路に沿って続けました（出発は主値）"), "{notes:?}");
}

/// 極があっても同じ（手で続けた値 e^{is/2} を書いた媒介変数の形と比べる。極が経路に近いと Z2 と同じく、その点で区間を分ける）
#[test]
fn continued_with_poles() {
    for (a, tol) in [(0.5, 1e-10), (0.999, 1e-8)] {
        let src = format!("@intset((z),abs(z)=1; {{d_z}})(sqrt(z)/(z-{a}))");
        let manual = format!("@int(s,0,2pi)(e^(i s/2)/(e^(i s)-{a})*i*e^(i s))");
        let (v, r, notes) = report(&src, "");
        let want = value(&manual, "");
        assert!((v - want).norm() <= tol * (1.0 + want.norm()), "{src}: {v}（手で続けた形 {want}）");
        assert!(continued_note(&notes), "{notes:?}");
        // 留数定理の内訳は出さない（経路の中に枝の切れ目がある）。極の印と回転数は出し、留数は書かない
        let r = r.expect("図の記録");
        assert!(r.theorem.is_none() && !notes.iter().any(|n| n.contains("留数定理")), "{notes:?}");
        assert!(r.marks.iter().any(|m| (m.s.z - a).norm() < 1e-9 && m.index == Some(1) && m.residue.is_none()), "{:?}", r.marks);
        check_partial(&src, &r, v);
    }
    // 経路の上の極は今までどおり Z2 の誤り
    match cval("@intset((z),abs(z)=1; {d_z})(sqrt(z)/(z-1))", "") {
        Err(e) => assert!(e.contains("経路の上に特異点"), "{e}"),
        Ok(v) => panic!("誤りになるはずが {v}"),
    }
}

/// 枝の切れ目を通らない経路は、今までの道（主値）のまま: 値も説明も変わらない
#[test]
fn principal_value_when_no_cut_is_crossed() {
    let w = C::new(1.0, 1.0).powf(1.5) * (2.0 / 3.0);
    for (src, want) in [
        // 始めが分岐点の線分（端の分岐点は積分できる）・終わりが分岐点
        ("@int(z,0,1+i)(sqrt(z))", w),
        ("@int(z,1+i,0)(sqrt(z))", -w),
        // 切れ目から離れた円
        ("@intset((z),abs(z-3)=1; {d_z})(sqrt(z))", C::new(0.0, 0.0)),
        ("@intset((z),abs(z-3)=1; {d_z})(ln(z)/(z-3))", C::new(0.0, 2.0 * PI * 3f64.ln())),
    ] {
        let (v, _, notes) = report(src, "");
        assert!((v - want).norm() <= 1e-10 * (1.0 + want.norm()), "{src}: {v}（正解 {want}）");
        assert!(!continued_note(&notes), "{src}: {notes:?}");
    }
}

/// 経路が分岐点・値の定義されない点の上（すぐ近く）を通ると誤り（文書 6 の 2.4。止まった所を文言に）
#[test]
fn continued_errors() {
    for (src, words) in [
        // 円 |z − 1| = 1 は分岐点 0 を通る
        ("@intset((z),abs(z-1)=1; {d_z})(sqrt(z))", ["分岐点", "z ≈ 0"]),
        // 線分が分岐点 0 を通る（その先の枝が ±√z の 2 通りで決まらない）
        ("@int(z,-1-i,1+i)(sqrt(z))", ["分岐点", "z ≈ 0"]),
        ("@intset([1,0,i]; {d_z})(sqrt(z))", ["分岐点", "z ≈ 0"]),
        // log の 0（値が無限大）
        ("@int(z,-1-i,1+i)(ln(z))", ["log", "z ≈ 0"]),
    ] {
        match cval(src, "") {
            Err(e) => assert!(words.iter().all(|w| e.contains(w)), "{src}: {e}"),
            Ok(v) => panic!("{src}: 誤りになるはずが {v}"),
        }
    }
    // 分岐点が、表の 2 点の弦と経路の弧のあいだ（単位円の 4096 等分の弧の高さ 2.9 × 10⁻⁷ の半分の所）: 弦で続けると回らない側になるので、誤り
    let theta = 2.0 * PI * 100.5 / 4096.0;
    let b = C::from_polar(1.0 - 0.5 * (1.0 - (PI / 4096.0).cos()), theta);
    let src = format!("@intset((z),abs(z)=1; {{d_z}})(sqrt(z-({:.17}+{:.17}i)))", b.re, b.im);
    match cval(&src, "") {
        Err(e) => assert!(e.contains("分岐点"), "{src}: {e}"),
        Ok(v) => panic!("{src}: 誤りになるはずが {v}"),
    }
}

/// 図（Z4）の途中までの値も続けた値: 半周（z = −1）で (2/3)(e^{3πi/2} − 1)、終点は −4/3
#[test]
fn continued_report() {
    let src = "@intset((z),abs(z)=1; {d_z})(sqrt(z))";
    let (v, r, notes) = report(src, "");
    let r = r.expect("図の記録");
    check_partial(src, &r, v);
    let half = r.partial.iter().find(|(g, _)| (g + 1.0).norm() < 1e-9).expect("z = −1 の点").1;
    let want = (C::new(0.0, -1.0) - 1.0) * (2.0 / 3.0);
    assert!((half - want).norm() < 1e-9, "半周 {half}（正解 {want}）");
    // 主値の軌跡なら途中で飛ぶ所: となりの点との差はどこも小さい
    assert!(r.partial.windows(2).all(|w| (w[1].1 - w[0].1).norm() < 0.05), "途中で飛ぶ");
    assert!(r.theorem.is_none() && !notes.iter().any(|n| n.contains("留数定理")), "{notes:?}");
}

/// 時間（4096 点の追跡と、行の値）。ふだんは飛ばす（CLAUDE.md の「知っている揺れ」）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn continued_is_fast() {
    let ps = Params::new();
    let c = unit_circle(1.0);
    for (src, limit_ms) in [("sqrt(z)", 10.0), ("ln(z)", 20.0)] {
        let f = ex(src);
        let t = std::time::Instant::now();
        for _ in 0..10 {
            let ct = contour::continued::along(&c, &f, "z", &ps).unwrap().unwrap();
            assert!(ct.crossed);
        }
        let follow_ms = t.elapsed().as_secs_f64() * 100.0;
        let row = format!("@intset((z),abs(z)=1; {{d_z}})({src})");
        let t = std::time::Instant::now();
        for _ in 0..10 {
            value(&row, "");
        }
        let row_ms = t.elapsed().as_secs_f64() * 100.0;
        println!("{src}: 4096 点の追跡 {follow_ms:.2} ms・行の値 {row_ms:.2} ms");
        assert!(row_ms < limit_ms, "{src}: {row_ms} ms");
    }
}

/// ローラン展開の割り算で、分母の係数が大きく育っても（e^{50z}）先頭の係数を丸めの 0 とみなさない
#[test]
fn residue_with_fast_growing_denominator() {
    for n in [20, 50, 100] {
        let r = res(&format!("1/(z e^({n}z))"), C::new(0.0, 0.0));
        assert!(close(r.value, C::new(1.0, 0.0), 1e-10) && r.exact, "n = {n}: {r:?}");
    }
    // 近くにほかの極 0.01 がある 1/(z(1 − 100z)): 留数 1
    let r = res("1/(z(1-100z))", C::new(0.0, 0.0));
    assert!(close(r.value, C::new(1.0, 0.0), 1e-10) && r.exact, "{r:?}");
    // 逆向き: 丸めだけの先頭の係数（sin² z の z = π）は今までどおり捨てる（2 位の極。留数 0）
    let r = res("1/(sin(z))^2", C::new(PI, 0.0));
    assert!(close(r.value, C::new(0.0, 0.0), 1e-10) && r.exact, "{r:?}");
}

/// 1 区間に何周もする経路（e^{nit}、n = 500・512・1000）でも回転数を n と数える
#[test]
fn winding_many_turns() {
    near("@ind(e^(500it),0<=t<=2pi; 0)", "", C::new(500.0, 0.0));
    near("@ind(e^(512it),0<=t<=2pi; 0)", "", C::new(512.0, 0.0));
    near("@ind(e^(1000it),0<=t<=2pi; 0)", "", C::new(1000.0, 0.0));
    near("@ind(e^(it),0<=t<=2000pi; 0)", "", C::new(1000.0, 0.0));
    // 256 の倍数（等分点が全部 1 に重なる）・負の向き・中心から外れた点
    near("@ind(e^(256it),0<=t<=2pi; 0)", "", C::new(256.0, 0.0));
    near("@ind(e^(1024it),0<=t<=2pi; 0)", "", C::new(1024.0, 0.0));
    near("@ind(e^(-511it),0<=t<=2pi; 0)", "", C::new(-511.0, 0.0));
    near("@ind(e^(500it),0<=t<=2pi; 0.5+0.3i)", "", C::new(500.0, 0.0));
    near("@ind(e^(500it),0<=t<=2pi; 1.5)", "", C::new(0.0, 0.0));
    // 700 以下の今までの値は今のまま
    for n in [1, 2, 3, 100, 255, 257, 300, 699, 700] {
        near(&format!("@ind(e^({n}it),0<=t<=2pi; 0)"), "", C::new(n as f64, 0.0));
    }
}

/// 留数の小さい極（1 + 10^{−3}/(z − 0.5) の 0.5）も 1 位の極と判定し、留数定理の表に出す
#[test]
fn small_residue_pole_in_theorem() {
    for k in [2, 3, 6] {
        let src = format!("@intset((z),abs(z)=1; {{d_z}})(1+10^(-{k})/(z-0.5))");
        let (_, r, notes) = report(&src, "");
        let r = r.expect("図の記録");
        assert!(r.theorem.is_some(), "{src}: 表が無い {notes:?}");
        let rows = theorem_rows(&r);
        let want = 10f64.powi(-k);
        assert!(rows.len() == 1 && (rows[0].0 - 0.5).norm() < 1e-9 && (rows[0].1 - want).norm() < 1e-9 * want.max(1e-3), "{src}: {rows:?}");
    }
    // 定数の無い 10⁻³/(z − 0.5) の表は今のまま
    let (_, r, notes) = report("@intset((z),abs(z)=1; {d_z})(10^(-3)/(z-0.5))", "");
    let rows = theorem_rows(&r.expect("図の記録"));
    assert!(rows.len() == 1 && (rows[0].0 - 0.5).norm() < 1e-9 && (rows[0].1 - 1e-3).norm() < 1e-12 && rows[0].2 == 1, "{rows:?} {notes:?}");
    // 経路の上の 1 + 10⁻³/(z − 1) も 1 位の極（1 + 1/(z − 1) と同じ）
    for src in ["1+10^(-3)/(z-1)", "1+1/(z-1)"] {
        let found = contour::near_path(&ex(src), "z", &unit_circle(1.0), &Params::new()).unwrap();
        let n = found.first().unwrap_or_else(|| panic!("{src}: 極が見つからない"));
        assert!((n.s.z - 1.0).norm() < 1e-9 && n.on_path && n.s.kind == contour::SingularKind::Pole(1), "{src}: {n:?}");
    }
}

// ---- 等式で書いた曲線の経路（core/src/level_curve.rs）----

fn note_of(src: &str) -> String {
    report(src, "").2.join("／")
}

fn message(src: &str) -> String {
    cval(src, "").err().unwrap_or_else(|| panic!("{src} は誤りになるはず"))
}

/// 円でない等式の経路。中の極・外の極の両方で確かめる
#[test]
fn level_curve_paths() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    let zero = C::new(0.0, 0.0);
    let d = |cond: &str, f: &str| format!("@intset((z),{cond}; {{d_z}})({f})");
    for (cond, inside, outside) in [
        ("abs(z)^2=4", "0", "3"),
        ("z*conj(z)=4", "i", "3i"),
        ("4=Re(z)^2+Im(z)^2", "1", "3"),
        // 楕円 x²/4 + y²/3 = 1
        ("abs(z-1)+abs(z+1)=4", "1.9", "1.8i"),
        // アポロニウスの円（中心 −5/3、半径 4/3。左右を入れ替えても反時計回り）
        ("abs(z-1)=2*abs(z+1)", "-1", "0"),
        ("2*abs(z+1)=abs(z-1)", "-1", "0"),
        ("abs(z^2-1)=2", "0", "2"),
        // 角のある輪
        ("abs(Re(z))+abs(Im(z))=1", "0.49+0.49i", "0.51+0.51i"),
        ("max(abs(Re(z)),abs(Im(z)))=1", "0.9+0.9i", "1.1"),
        // 輪の鎖から 1 つを切り出す（z = ±π/2 でつながっている）
        ("abs(sin(z))=1,abs(Re(z))<=pi/2", "1", "2"),
        ("abs(sin(z))=1,abs(Re(z)-pi)<=pi/2", "pi", "1"),
    ] {
        near(&d(cond, &format!("1/(z-({inside}))")), "", two_pi_i);
        near(&d(cond, &format!("1/(z-({outside}))")), "", zero);
        near(&d(cond, "z^2"), "", zero);
    }
    // 2 つの輪: それぞれ反時計回り
    near(&d("abs(z^2-1)=1/2", "1/(z-1)"), "", two_pi_i);
    near(&d("abs(z^2-1)=1/2", "1/(z^2-1)"), "", zero);
    near(&d("abs(z^2-1)=1/2", "2z/(z^2-1)"), "", 2.0 * two_pi_i);
    // 交点（z = 0）でつながった 8 の字
    near(&d("abs(z^2-1)=1", "1/(z+1)"), "", two_pi_i);
    near(&d("abs(z^2-1)=1", "2z/(z^2-1)"), "", 2.0 * two_pi_i);
    // 輪の間の輪環: 外は反時計回り、内は時計回り
    near(&d("abs(abs(z)-2)=1", "1/z"), "", zero);
    near(&d("abs(abs(z)-2)=1", "1/(z-2)"), "", two_pi_i);
    // 正則でない中身: ∮ z̄ dz = 2i · 面積
    near(&d("abs(z-1)+abs(z+1)=4", "conj(z)"), "", C::new(0.0, 2.0 * PI * 2.0 * 3f64.sqrt()));
    near(&d("abs(Re(z))+abs(Im(z))=1", "conj(z)"), "", C::new(0.0, 4.0));
}

#[test]
fn level_curve_arcs() {
    let d = |cond: &str, f: &str| format!("@intset((z),{cond}; {{d_z}})({f})");
    near(&d("abs(z)=1,Im(z)>=0", "1/z"), "", C::new(0.0, PI));
    near(&d("abs(z)=1,Re(z)>=0", "1"), "", C::new(0.0, 2.0));
    near(&d("Re(z)=0,abs(z)<=1", "conj(z)*z"), "", C::new(0.0, 2.0 / 3.0));
    // 端のある弧は、どちら向きかを書く
    assert!(note_of(&d("abs(z)=1,Im(z)>=0", "1/z")).contains("1 → −1"));
    assert!(note_of(&d("abs(z^2-1)=1/2", "1/z")).contains("2 個の輪"));
    // 長さ
    near("@intset((z),abs(z)=1,Im(z)>=0; {absd_z})(1)", "", C::new(PI, 0.0));
    // 何も囲まない直線は、左から右・下から上（左右を入れ替えても同じ）
    near(&d("Im(z)=0,abs(Re(z))<=1", "z^2"), "", C::new(2.0 / 3.0, 0.0));
    near(&d("0=Im(z),abs(Re(z))<=1", "z^2"), "", C::new(2.0 / 3.0, 0.0));
    near(&d("0=Re(z),abs(z)<=1", "1"), "", C::new(0.0, 2.0));
    near("@intset((z),abs(z^2-1)=1; {absd_z})(1)", "", C::new(7.416_298_709_205_487, 0.0));
}

#[test]
fn level_curves_that_are_not_one_path() {
    let d = |cond: &str| format!("@intset((z),{cond}; {{d_z}})(1/(z-1))");
    assert!(message(&d("abs(sin(z))=1")).contains("輪が限りなく"));
    assert!(message(&d("abs(sin(z))=1/2")).contains("輪が限りなく"));
    assert!(message(&d("abs(e^z)=1")).contains("限りなく遠く"));
    assert!(message(&d("Re(z)=Im(z)")).contains("限りなく遠く"));
    assert!(message(&d("z^2=1")).contains("見つかりません"));
    // 点や 0 とは言わない
    for c in ["abs(sin(z))=1", "abs(e^z)=1", "z^2=1"] {
        assert!(!message(&d(c)).contains("積分は 0"), "{c}");
    }
    // 経路の上の極
    assert!(message("@intset((z),abs(z-1)+abs(z+1)=4; {d_z})(1/(z-2))").contains("経路の上に特異点"));
}

/// 文字・座標・別の書き方でも同じ値
#[test]
fn level_curves_in_other_words() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    near("@intset((w),abs(w-1)+abs(w+1)=4; {d_w})(1/w)", "", two_pi_i);
    near("@intset((w),abs(w)=1,Im(w)>=0; {d_w})(1/w)", "", C::new(0.0, PI));
    near("@intset((x,y,z),x^2+y^2=1; {d_z})(1/z)", "", two_pi_i);
    near("@intset((x,y,z),x^2+y^2=1,y>=0; {d_z})(1/z)", "", C::new(0.0, PI));
    near("@intset((z),abs(z)=1,y>=0; {d_z})(1/z)", "", C::new(0.0, PI));
}

/// 平面の線積分も同じ芯: 角・交点・尖った所・左右の入れ替え
#[test]
fn plane_curves() {
    let area = |cond: &str| format!("@intset((x,y),{cond}; {{d_y}})(x)");
    let len = |cond: &str| format!("@intset((x,y),{cond}; {{d_s}})(1)");
    near(&area("abs(x)+abs(y)=1"), "", C::new(2.0, 0.0));
    near(&len("abs(x)+abs(y)=1"), "", C::new(4.0 * 2f64.sqrt(), 0.0));
    near(&area("max(abs(x),abs(y))=1"), "", C::new(4.0, 0.0));
    // 実の線積分の向きは「左辺 < 右辺 の側を左に」（厳密値・矢印と同じ決まり）。時計回りになる書き方は、そう言う
    near(&area("4=x^2+y^2"), "", C::new(-4.0 * PI, 0.0));
    assert!(note_of(&area("4=x^2+y^2")).contains("時計回り"));
    assert!(!note_of(&area("x^2+y^2=4")).contains("時計回り"));
    near(&area("x^2+y^2=4"), "", C::new(4.0 * PI, 0.0));
    near(&area("(x^2+y^2)^2=x^2-y^2"), "", C::new(1.0, 0.0));
    // 極座標の等式: カージオイドの長さ 8・面積 3π/2
    // 長さは尖点で速さが 0 になるので、ほかの行より当てはめと積分の誤差が残る（7.999999998）
    let length = value(&len("r=1+cos(theta)"), "");
    assert!((length - 8.0).norm() < 1e-8, "カージオイドの長さ {length}");
    near(&area("r=1+cos(theta)"), "", C::new(1.5 * PI, 0.0));
    near(&len("r=2"), "", C::new(4.0 * PI, 0.0));
    assert!(message(&len("r=theta")).contains("1 周"));
}

/// 極が外にある閉じた経路では、打ち消し合いの残り（10⁻¹⁶）を値として見せずに 0。中にあれば 2πi のまま
#[test]
fn cancelled_parts_are_zero() {
    for (path, inside) in [("abs(z^2-1)=1/2", "z-1"), ("abs(z)=1", "z-1/2"), ("abs(z-1)+abs(z+1)=4", "z")] {
        let out = cval(&format!("@intset((z),{path}; {{d_z}})(1/(z-5))"), "").unwrap();
        assert!(out.re == 0.0 && out.im == 0.0, "{path}: {out}");
        let within = cval(&format!("@intset((z),{path}; {{d_z}})(1/({inside}))"), "").unwrap();
        assert!((within - 2.0 * PI * i()).norm() < 1e-9 && within.re == 0.0, "{path}: {within}");
    }
}
