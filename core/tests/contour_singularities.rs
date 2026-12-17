//! 経路の近く・上の特異点（`docs/plan-locus-complex-integral.md` の Z2）。
//!
//! - 値が複素数の 1 重の定積分の、適応型の求積（`quad::integrate_split_c`）: 極が経路に近くても正しく、経路の上なら誤り
//! - 特異点を探す関数（`contour::near_path`・`contour::singularities`）: 位置・種類（極の位数）・一番近い経路の点
//!
//! Z0 の表の行（極が近い・上・1/sin z）は `complex_integral.rs`。ここは表の外の、近づけ方・場所・種類を変えた確かめ。

use graph_core::contour::{self, SingularKind};
use graph_core::eval::{Params, Program};
use graph_core::parser::parse;
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// 展開してから Program で計算した複素数（エラーの中身も読める）
fn cval(src: &str) -> Result<C, String> {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let e = graph_core::expand::expand(&parse(src).map_err(|e| e.to_string())?, &Default::default())?;
    let p = Program::compile_with(&e, &[], &Params::new())?;
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    Ok(o[0])
}

fn near(src: &str, want: C, tol: f64) {
    match cval(src) {
        Ok(v) => assert!((v - want).norm() <= tol * (1.0 + want.norm()), "{src}: {v}（正解 {want}）"),
        Err(e) => panic!("{src}: {e}（正解 {want}）"),
    }
}

fn error(src: &str, word: &str) -> String {
    match cval(src) {
        Err(e) => {
            assert!(e.contains(word), "{src}: {e}");
            e
        }
        Ok(v) => panic!("{src}: 誤りになるはずが {v}"),
    }
}

fn num(v: f64) -> String {
    format!("{v:.17}")
}

/// 完了の条件: 極 1 − 10⁻ᵏ を経路 |z| = 1 に近づけても（k = 1〜6）、∮ dz/(z − a) は 2πi と 10⁻⁸ 以内。
/// 経路の始点（t = 0 と 2π のつなぎ目）の近くだけでなく、途中（e^{iπ/3} の向き）・外側（値は 0）も
#[test]
fn pole_approaching_the_circle() {
    let two_pi_i = C::new(0.0, 2.0 * PI);
    let zero = C::new(0.0, 0.0);
    let (c, s) = ((PI / 3.0).cos(), (PI / 3.0).sin());
    for k in 1..=6 {
        let d = 10f64.powi(-k);
        let r_in = 1.0 - d;
        let r_out = 1.0 + d;
        near(&format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-{}))", num(r_in)), two_pi_i, 1e-8);
        near(&format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-({}+{}i)))", num(r_in * c), num(r_in * s)), two_pi_i, 1e-8);
        near(&format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-({}+{}i)))", num(r_out * c), num(r_out * s)), zero, 1e-8);
        // 手で媒介変数にした形（ふつうの定積分。積分の変数を複素数にして特異点を探す）
        near(&format!("@int(s,0,2*pi)((1/(e^(i*s)-{}))*i*e^(i*s))", num(r_in)), two_pi_i, 1e-8);
    }
}

/// 2 位の極（値は 0）をつなぎ目に近づける: |f| が 1/δ² なので、t の丸め（2π の近くの点の間隔 10⁻¹⁵）の誤差が 10⁻¹⁵/δ² ほど出る。
/// 10⁻³ までは 10⁻⁸ 以内で説明なし、10⁻⁴・10⁻⁵ は値と「誤差は ±… 程度」の説明（値は説明の誤差の中）、10⁻⁶ は値を出さない
#[test]
fn double_pole_near_the_seam() {
    for k in 1..=6 {
        let src = format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-{})^2)", num(1.0 - 10f64.powi(-k)));
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
        let r = graph_core::expand::expand(&parse(&src).unwrap(), &Default::default()).and_then(|e| {
            let p = Program::compile_with(&e, &[], &Params::new())?;
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            Ok(o[0])
        });
        let notes = graph_core::expand::notes();
        let rounding = notes.iter().find(|n| n.contains("値の誤差は"));
        match k {
            1..=3 => {
                let v = r.unwrap_or_else(|e| panic!("{src}: {e}"));
                assert!(v.norm() < 1e-8 && rounding.is_none(), "{src}: {v} {notes:?}");
            }
            4 | 5 => {
                let v = r.unwrap_or_else(|e| panic!("{src}: {e}"));
                let note = rounding.unwrap_or_else(|| panic!("{src}: 誤差の説明が無い {notes:?}"));
                // 説明の「±2.2×10⁻⁶」を読む
                let text = note.split('±').nth(1).unwrap();
                let (m, e) = text.split_once("×10").unwrap();
                let exp: String = e.chars().take_while(|c| "⁻⁰¹²³⁴⁵⁶⁷⁸⁹".contains(*c)).map(|c| match c {
                    '⁻' => '-', '⁰' => '0', '¹' => '1', '²' => '2', '³' => '3', '⁴' => '4', '⁵' => '5', '⁶' => '6', '⁷' => '7', '⁸' => '8', _ => '9',
                }).collect();
                let bound = m.parse::<f64>().unwrap() * 10f64.powi(exp.parse().unwrap());
                assert!(v.norm() <= bound, "{src}: {v}（説明の誤差 {bound}）");
            }
            _ => assert!(r.as_ref().is_err_and(|e| e.contains("丸め")), "{src}: {r:?}"),
        }
    }
    // 10⁻⁹（経路の上とはみなさない距離）: 端まで分けきれずに発散に見えるが、「経路の上」とは言わない
    let e = error(&format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-{})^2)", num(1.0 - 1e-9)), "すぐ近くに特異点");
    assert!(e.contains("2 位の極") && !e.contains("経路の上"), "{e}");
}

/// 経路の上の極は誤り（文言に「特異点」と z の値）。始点・途中・折れ線の角・2 位の極・スライダーの値で経路の上
#[test]
fn pole_on_the_path_is_an_error() {
    let e = error("@intset((z),abs(z)=1; {d_z})(1/(z-1))", "経路の上に特異点");
    assert!(e.contains("z ≈ 1") && e.contains("1 位の極"), "{e}");
    let e = error("@intset((z),abs(z)=1; {d_z})(1/(z-i))", "経路の上に特異点");
    assert!(e.contains("z ≈ i"), "{e}");
    let e = error("@intset((z),abs(z)=1; {d_z})(1/(z-1)^2)", "経路の上に特異点");
    assert!(e.contains("2 位の極"), "{e}");
    error("@intset([0,1,1+i]; {d_z})(1/(z-1))", "経路の上に特異点");
    error("@intset([0,1,1+i]; {d_z})(1/(z-0.5))", "経路の上に特異点");
    error("@intset((z),abs(z)=4; {d_z})(1/(z^2+16))", "経路の上に特異点");
    error("@int(z,0,1+i)(1/(z-0.5-0.5i))", "経路の上に特異点");
    // スライダーの値で極が経路の上に来る
    let mut ps = Params::new();
    ps.insert("a".into(), C::new(1.0, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let r = graph_core::expand::expand(&parse("@intset((z),abs(z)=1; {d_z})(1/(z-a))").unwrap(), &ps);
    assert!(r.as_ref().is_err_and(|e| e.contains("経路の上に特異点")), "{r:?}");
    assert!(graph_core::expand::used_params().contains(&"a".to_string()), "スライダーが動いたら計算し直す");
    drop(_d);
    // ふつうの定積分で値が複素数の中身: 積分の範囲の上の極
    error("@int(t,-1,1)(e^(i*t)/t)", "特異点");
    error("@int(t,0,1)(e^(i*t)/t)", "特異点");
}

/// 経路が特異点のすぐ近く（10⁻⁹）を通っても、上とはみなさない（ON_PATH は経路の長さの 10⁻¹⁰ 倍）。
/// 円の始めと終わりのつなぎ目（2π が正確でない隙間 2.4 × 10⁻¹⁶）を閉じないと、10⁻⁹ の極で 2.4 × 10⁻⁷ ずれる。
/// 途中（t ≈ π/3）の 10⁻⁹ の極は、点の間隔の丸めで誤差が目標に届かないので、値を出さない（黙って返さない）
#[test]
fn pole_very_close_but_not_on() {
    near("@intset((z),abs(z)=1; {d_z})(1/(z-0.999999999))", C::new(0.0, 2.0 * PI), 1e-8);
    let notes = graph_core::expand::notes();
    assert!(notes.len() == 1 && notes[0].contains("値の誤差は ±5.6×10⁻⁶"), "{notes:?}");
    near("@intset((z),abs(z)=1; {d_z})(1/(z-1.000000001))", C::new(0.0, 0.0), 1e-8);
    near("@intset((z),abs(z)=1; {d_z})(1/(z-0.999))", C::new(0.0, 2.0 * PI), 1e-10);
    let notes = graph_core::expand::notes();
    assert!(notes.len() == 1 && notes[0].contains("z ≈ 0.999（1 位の極、距離 0.001）") && notes[0].contains("区間を分けて"), "{notes:?}");
    let (c, s) = ((PI / 3.0).cos(), (PI / 3.0).sin());
    let r = 1.0 - 1e-9;
    error(&format!("@intset((z),abs(z)=1; {{d_z}})(1/(z-({}+{}i)))", num(r * c), num(r * s)), "すぐ近くに特異点");
}

/// 値が複素数の、ふつうの定積分（経路でない）も適応型の求積になる（前は決まった点の数の和で、極が近いと NaN）
#[test]
fn complex_valued_definite_integrals() {
    // ∫_0^1 e^{it} dt = (e^i − 1)/i
    let i = C::new(0.0, 1.0);
    near("@int(t,0,1)(e^(i*t))", (i.exp() - 1.0) / i, 1e-12);
    // ∫_{−1}^{1} dt/(t − εi) = i(π − 2 atan ε)（実軸のすぐ上の極。区間の途中 t = 0 で分ける）
    for eps in [1e-2, 1e-4, 1e-6] {
        near(&format!("@int(t,-1,1)(1/(t-{}i))", num(eps)), C::new(0.0, PI - 2.0 * eps.atan()), 1e-8);
    }
    // 区間の一部だけ複素数: ∫_{−1}^{1} √t dt = (2/3)(1 + i)（i のある式。⚙「複素数として評価」の +0i と同じ。
    // i の無い実数の式では √t が t < 0 で値なし（文書 22 の D11）なので、積分も値なし）
    near("@int(t,-1,1)(sqrt(t))+0i", C::new(2.0 / 3.0, 2.0 / 3.0), 1e-10);
    near("@int(t,-1,1)(sqrt(t+0i))", C::new(2.0 / 3.0, 2.0 / 3.0), 1e-10);
    assert!(cval("@int(t,-1,1)(sqrt(t))").map_or(true, |v| v.re.is_nan()), "実数の式の ∫√t");
    // 端で積分できる特異点: ∫_0^1 e^{it}/√t dt（実部 √(2π) C(√(2/π))、虚部 √(2π) S(√(2/π))。フレネル積分）
    let v = cval("@int(t,0,1)(e^(i*t)/sqrt(t))").unwrap();
    assert!((v - C::new(1.809_048_475_800_544, 0.620_536_603_446_762_5)).norm() < 1e-9, "{v}");
}

/// 打ち消し合って 0 になる積分（コーシーの定理）を、誤差が目標に届かない誤りにしない
#[test]
fn cancelling_integrals_are_zero() {
    let zero = C::new(0.0, 0.0);
    near("@intset((z),abs(z)=1; {d_z})(z^3)", zero, 1e-10);
    near("@intset((z),abs(z)=1; {d_z})(1/(z-2))", zero, 1e-10);
    near("@intset((z),abs(z)=1; {d_z})(e^z)", zero, 1e-10);
    near("@intset((z),abs(z)=1; {d_z})(1/z^2)", zero, 1e-10);
    // 真性特異点 e^{1/z} の留数 1（経路の近くには特異点が無い）
    near("@intset((z),abs(z)=1; {d_z})(e^(1/z))", C::new(0.0, 2.0 * PI), 1e-10);
    // 中心のずれた円（Z1 の debug-log: 極が経路から半径の半分の所で「定義されません」だった）
    near("@intset((z),abs(z-0.5)=1; {d_z})(1/z)", C::new(0.0, 2.0 * PI), 1e-10);
}

fn circle(r: f64) -> contour::Contour {
    contour::circle(&parse("z").unwrap(), &graph_core::parser::Expr::Num(r), "z").unwrap().unwrap()
}

/// 特異点を探す関数（Z3・Z4 がつなぐ）: 位置・種類・一番近い経路の点
#[test]
fn near_path_finds_poles() {
    let ps = Params::new();
    let f = parse("1/(z-0.999)").unwrap();
    let found = contour::near_path(&f, "z", &circle(1.0), &ps).unwrap();
    let n = found.first().expect("極が見つかる");
    assert!((n.s.z - C::new(0.999, 0.0)).norm() < 1e-12, "{:?}", n);
    assert_eq!(n.s.kind, SingularKind::Pole(1));
    // 一番近い点は円の始点 t = 0（終点 t = 2π も同じ点）
    assert!((n.dist - 1e-3).abs() < 1e-12 && (n.t.abs() < 1e-9 || (n.t - 2.0 * PI).abs() < 1e-9) && !n.on_path, "{:?}", n);
    // 2 位の極・経路の上
    let f = parse("1/(z-i)^2").unwrap();
    let n = contour::near_path(&f, "z", &circle(1.0), &ps).unwrap()[0];
    assert!((n.s.z - C::new(0.0, 1.0)).norm() < 1e-12 && n.on_path && n.s.kind == SingularKind::Pole(2), "{:?}", n);
    assert!((n.t - PI / 2.0).abs() < 1e-9, "{:?}", n);
    // 1/sin z の |z| = 4 の近く: ±π（1 位）
    let f = parse("1/sin(z)").unwrap();
    let found = contour::near_path(&f, "z", &circle(4.0), &ps).unwrap();
    for want in [PI, -PI] {
        assert!(found.iter().any(|n| (n.s.z - C::new(want, 0.0)).norm() < 1e-12 && n.s.kind == SingularKind::Pole(1)), "{want}: {found:?}");
    }
    // 取り除ける特異点 sin z / z は特異点ではない・特異点の無い式は空
    let f = parse("sin(z)/z").unwrap();
    assert!(contour::near_path(&f, "z", &circle(1.0), &ps).unwrap().iter().all(|n| n.s.z.norm() > 1.5), "sin z / z");
    let f = parse("e^z").unwrap();
    assert!(contour::near_path(&f, "z", &circle(1.0), &ps).unwrap().is_empty());
    // 種の点から探す形（経路が無いとき）: 3 位の極
    let f = parse("1/(z-0.3-0.2i)^3").unwrap();
    let s = contour::singularities(&f, "z", &ps, &[C::new(0.5, 0.5)], 1.0).unwrap();
    assert!(s.len() == 1 && (s[0].z - C::new(0.3, 0.2)).norm() < 1e-10 && s[0].kind == SingularKind::Pole(3), "{s:?}");
    // 座標を使う式は探せない
    let f = parse("1/(z-x)").unwrap();
    assert!(contour::near_path(&f, "z", &circle(1.0), &ps).is_none());
}

/// 一番近い経路の点: 経路の上の点の距離は丸めの桁まで 0（ON_PATH の判定のため）
#[test]
fn closest_point_on_the_path() {
    let tr = contour::Traced::new(&circle(2.0), &Params::new()).unwrap();
    assert!((tr.length - 4.0 * PI).abs() < 1e-3, "{}", tr.length);
    for t in [0.0, 0.3, 1.0, 2.5, 6.0] {
        let s = C::from_polar(2.0, t);
        let (piece, tt, d) = tr.closest(s);
        assert!(piece == 0 && d < 1e-14 && (tt - t).abs() < 1e-9, "{t}: {tt} {d}");
        let (_, _, d) = tr.closest(C::from_polar(2.5, t));
        assert!((d - 0.5).abs() < 1e-14, "{t}: {d}");
    }
}
