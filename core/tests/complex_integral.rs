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
            engine: None,
            manual: None,
            want: Want::Value(-i() / 2.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\operatorname{Res}_{z=0}e^{1/z}",
            engine: None,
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

/// Z2: 極が経路に近い（今は NaN）
#[test]
#[ignore = "Z2"]
fn pole_near_the_path() {
    let r = manual_row(r"\oint_{|z|=1}\frac{1}{z-0.999}\,dz");
    check(r.manual.unwrap(), &r.want, r.tol).unwrap();
}

/// Z2: 極が経路の上（今は主値 πi を黙って返す）
#[test]
#[ignore = "Z2"]
fn pole_on_the_path_is_an_error() {
    let r = manual_row(r"\oint_{|z|=1}\frac{1}{z-1}\,dz");
    check(r.manual.unwrap(), &r.want, r.tol).unwrap();
}

/// Z2: 中の極が 3 つの 1/sin z（|z| = 4。今は値が複素数の決まった点数の求積で NaN）
#[test]
#[ignore = "Z2"]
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

/// Z2・Z3: 極が経路に近い・上にある行、1/sin z、留数（`engine` は Z2 の行は書いてある。留数は Z3 で）
#[test]
#[ignore = "Z2・Z3"]
fn latex_forms_singular() {
    latex_rows(5..10);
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
