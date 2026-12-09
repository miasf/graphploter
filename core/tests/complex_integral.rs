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
