//! 複素積分の物差し（`docs/plan-locus-complex-integral.md` の Z0）。
//!
//! 各行は、LaTeX の形（Z1 で書けるようにする）と、今でも書ける「手で媒介変数にした形」（`@int(s, a, b)(f(γ(s)) γ'(s))`）を持つ。
//! 手で媒介変数にした形は今の値を守るテスト。LaTeX の形の行は、Z1 で計算エンジンの文字列（`latex.ts` の写し方）を確かめて
//! `engine` に書き、`#[ignore]` を外す。経路に近い極・経路の上の極は Z2、留数は Z3。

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
            engine: None,
            manual: Some("@int(s,0,2*pi)((1/e^(i*s))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=2}\frac{e^z}{z-1}\,dz",
            engine: None,
            manual: Some("@int(s,0,2*pi)((e^(2e^(i*s))/(2e^(i*s)-1))*2i*e^(i*s))"),
            want: Want::Value(two_pi_i * E),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=1}\bar{z}\,dz",
            engine: None,
            manual: Some("@int(s,0,2*pi)(conj(e^(i*s))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-10,
        },
        Row {
            latex: r"\int_{[0,1+i]}z^2\,dz",
            engine: None,
            manual: Some("@int(s,0,1)(((1+i)*s)^2*(1+i))"),
            want: Want::Value(one_i * one_i * one_i / 3.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\int_{0\to1\to1+i}z^2\,dz",
            engine: None,
            manual: Some("@int(s,0,1)(s^2) + @int(s,0,1)((1+i*s)^2*i)"),
            want: Want::Value(one_i * one_i * one_i / 3.0),
            tol: 1e-10,
        },
        Row {
            latex: r"\oint_{|z|=1}\frac{1}{z-0.999}\,dz",
            engine: None,
            manual: Some("@int(s,0,2*pi)((1/(e^(i*s)-0.999))*i*e^(i*s))"),
            want: Want::Value(two_pi_i),
            tol: 1e-8,
        },
        Row {
            latex: r"\oint_{|z|=1}\frac{1}{z-1}\,dz",
            engine: None,
            manual: Some("@int(s,0,2*pi)((1/(e^(i*s)-1))*i*e^(i*s))"),
            want: Want::Error("特異点"),
            tol: 0.0,
        },
        Row {
            latex: r"\oint_{|z|=4}\frac{1}{\sin z}\,dz",
            engine: None,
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

/// Z1（留数の 2 行は Z3）: LaTeX の形。`engine` に計算エンジンの文字列を書いてから外す
#[test]
#[ignore = "Z1・Z3（LaTeX の形の計算エンジンの文字列が決まってから）"]
fn latex_forms() {
    let mut bad = Vec::new();
    for r in rows() {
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
