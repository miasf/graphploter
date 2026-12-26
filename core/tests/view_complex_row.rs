//! 複素数の行の、枝を続けた値（文書 44 の CN7）と逆像（CN8）。答えは手計算と、別の道（円の像・偏角の原理）で

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;
use graph_core::{definitions, view_answer, view_settings};
use num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};

const BOX: &str = "-5,5,-4,4";

fn c(re: f64, im: f64) -> C {
    C::new(re, im)
}

fn ask(rows: &[&str], sliders: &[(&str, C)], args: &str) -> String {
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1.re, s.1.im]).collect();
    view_answer("complexrow", args, rows[0], &names.join(","), &values).unwrap_or_else(|e| panic!("{}: {e}", rows[0])).head
}

/// 見出しの JSON から、鍵 `key` の後ろの括弧の中
fn part<'a>(head: &'a str, key: &str) -> &'a str {
    let at = head.find(&format!("\"{key}\":")).unwrap_or_else(|| panic!("{key} が無い: {head}")) + key.len() + 3;
    let rest = &head[at..];
    let mut depth = 0;
    for (k, ch) in rest.char_indices() {
        match ch {
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth -= 1;
                if depth <= 0 {
                    return if depth == 0 { &rest[..=k] } else { &rest[..k] };
                }
            }
            ',' if depth == 0 => return &rest[..k],
            _ => {}
        }
    }
    rest
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(|ch: char| "[],".contains(ch)).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap_or(f64::NAN)).collect()
}

/// 続けた結果: 道の終わりの続けた値・主値・枝の番号・止まった理由の文
struct End {
    value: C,
    main: C,
    sheets: Vec<f64>,
    stop: String,
}

fn follow_with(rows: &[&str], sliders: &[(&str, C)], near: f64, sheets: &str, path: &[C]) -> End {
    let text: Vec<String> = path.iter().map(|z| format!("{},{}", z.re, z.im)).collect();
    let head = ask(rows, sliders, &format!("follow;{near};{sheets};{}", text.join(",")));
    let main = numbers(part(&head, "main"));
    let last = part(&head, "path").trim_end_matches(']').rsplit('[').next().unwrap().to_string();
    let v = numbers(&last);
    End {
        value: if last.ends_with("null") { c(f64::NAN, f64::NAN) } else { c(v[0], v[1]) },
        main: if main.len() == 2 { c(main[0], main[1]) } else { c(f64::NAN, f64::NAN) },
        sheets: numbers(part(&head, "sheets")),
        stop: part(&head, "stop").to_string(),
    }
}

fn follow(row: &str, path: &[C]) -> End {
    follow_with(&[row], &[], 1e-3, "", path)
}

/// 中心 o・半径 r の円を、偏角 from から turns 周（n 点）
fn circle(o: C, r: f64, from: f64, turns: f64, n: usize) -> Vec<C> {
    (0..=n).map(|k| o + C::from_polar(r, from + TAU * turns * k as f64 / n as f64)).collect()
}

fn near(a: C, b: C) -> bool {
    (a - b).norm() <= 1e-9 * (1.0 + b.norm())
}

fn ends(row: &str, path: &[C], want: C) {
    let got = follow(row, path);
    assert_eq!(got.stop, "null", "{row}");
    assert!(near(got.value, want), "{row}: {} （{want} のはず。主値 {}）", got.value, got.main);
}

// ------------------------------------------------------------------ CN7

#[test]
fn turning_around_a_branch_point() {
    let one = c(1.0, 0.0);
    // √z: 1 周で符号が変わり、2 周で戻る。右回りでも同じ
    for (turns, want) in [(1.0, -1.0), (2.0, 1.0), (3.0, -1.0), (-1.0, -1.0), (-2.0, 1.0)] {
        ends("f(z)=sqrt(z)", &circle(c(0.0, 0.0), 1.0, 0.0, turns, 40), c(want, 0.0));
        ends("@conformal(z^(1/2))", &circle(c(0.0, 0.0), 1.0, 0.0, turns, 40), c(want, 0.0));
    }
    // ln z: 1 周ごとに 2πi。始めの点を変えても
    for turns in [1.0, 2.0, 7.0, -1.0, -5.0] {
        ends("f(z)=ln(z)", &circle(c(0.0, 0.0), 1.0, 0.0, turns, 60), c(0.0, TAU * turns));
        let z = c(-1.2, 0.9);
        ends("g(w)=ln(w)", &circle(c(0.0, 0.0), z.norm(), z.arg(), turns, 60), z.ln() + c(0.0, TAU * turns));
    }
    // z^{1/3}: 3 周で戻る
    for (turns, k) in [(1.0, 1.0), (2.0, 2.0), (3.0, 0.0), (-1.0, 2.0)] {
        ends("f(z)=surd(z,3)", &circle(c(0.0, 0.0), 8.0, 0.0, turns, 50), 2.0 * C::from_polar(1.0, TAU * k / 3.0));
        ends("f(z)=z^(1/3)", &circle(c(0.0, 0.0), 8.0, 0.0, turns, 50), 2.0 * C::from_polar(1.0, TAU * k / 3.0));
    }
    // z^{2/3}・z^{-1/2}
    ends("f(z)=z^(2/3)", &circle(c(0.0, 0.0), 1.0, 0.0, 1.0, 50), C::from_polar(1.0, 2.0 * TAU / 3.0));
    ends("f(z)=1/sqrt(z)", &circle(c(0.0, 0.0), 4.0, 0.0, 1.0, 50), c(-0.5, 0.0));
    // z^π・z^z（有理数でない累乗）: 1 周で e^{2πi·指数} 倍
    ends("f(z)=z^(pi)", &circle(c(0.0, 0.0), 1.0, 0.0, 1.0, 50), C::from_polar(1.0, TAU * PI));
    ends("f(z)=z^(z)", &circle(c(0.0, 0.0), 1.5, 0.0, 1.0, 50), (c(1.5f64.ln(), TAU) * 1.5).exp());
    // √(z² − 1): ±1 の両方を囲むと戻る。片方だけなら符号が変わる
    let w = c(3f64.sqrt(), 0.0);
    ends("f(z)=sqrt(z^(2)-1)", &circle(c(0.0, 0.0), 2.0, 0.0, 1.0, 50), w);
    ends("f(z)=sqrt(z^(2)-1)", &circle(one, 1.0, 0.0, 1.0, 50), -w);
    ends("f(z)=sqrt(z^(2)-1)", &circle(-one, 1.0, PI, 1.0, 50), -w);
    ends("f(z)=sqrt(z^(2)-1)", &circle(one, 1.0, 0.0, 2.0, 50), w);
    // √((z − 1)(z − 2)(z − 3)) は 3 点を囲むと変わる
    let v = c((3.0f64 * 2.0).sqrt(), 0.0);
    ends("f(z)=sqrt((z-1)(z-2)(z-3))", &circle(c(2.0, 0.0), 2.0, 0.0, 1.0, 80), -v);
}

#[test]
fn inverse_functions_and_nested_roots() {
    // arcsin: 1 のまわりを 1 周すると π − w、−1 のまわりなら −π − w
    let z = c(1.5, 0.4);
    let w = z.asin();
    let r = (z - 1.0).norm();
    ends("f(z)=asin(z)", &circle(c(1.0, 0.0), r, (z - 1.0).arg(), 1.0, 60), PI - w);
    ends("f(z)=asin(z)", &circle(c(1.0, 0.0), r, (z - 1.0).arg(), 2.0, 60), w);
    let z = c(-0.5, 0.3);
    ends("f(z)=asin(z)", &circle(c(-1.0, 0.0), (z + 1.0).norm(), (z + 1.0).arg(), -1.0, 60), -PI - z.asin());
    // 続けた値の sin は z のまま（別の道の確かめ）
    let mut path = circle(c(1.0, 0.0), 0.7, 0.4, 1.0, 40);
    path.extend(circle(c(-1.0, 0.0), 0.6, 0.0, 1.0, 40));
    // （−0.4 から 2 へまっすぐ行くと、分岐点 1 の上を通ってしまう）
    path.extend(circle(c(0.0, 0.0), 2.0, 0.5, 3.0, 90));
    for (row, back) in [("f(z)=asin(z)", C::sin as fn(C) -> C), ("f(z)=acos(z)", C::cos), ("f(z)=acosh(z)", C::cosh)] {
        let got = follow(row, &path);
        assert_eq!(got.stop, "null", "{row}");
        assert!(near(back(got.value), path[path.len() - 1]), "{row}: {}", got.value);
        assert!(!near(got.value, got.main), "{row} は主値と違う");
    }
    // arctan: i のまわりで −π・右回りで +π（arctan z = (1/2i) ln((1 + iz)/(1 − iz))、1 + iz = i(z − i)）
    let z = c(0.3, 1.2);
    ends("f(z)=atan(z)", &circle(c(0.0, 1.0), (z - c(0.0, 1.0)).norm(), (z - c(0.0, 1.0)).arg(), 1.0, 60), z.atan() + PI);
    ends("f(z)=asinh(z)", &circle(c(0.0, 1.0), (z - c(0.0, 1.0)).norm(), (z - c(0.0, 1.0)).arg(), 1.0, 60), c(0.0, PI) - z.asinh());
    ends("f(z)=atanh(z)", &circle(c(1.0, 0.0), 0.5, 0.7, 1.0, 60), (c(1.0, 0.0) + C::from_polar(0.5, 0.7)).atanh() - c(0.0, PI));
    // √(1 + √z): 0 のまわりを 1 周すると √(1 − √z)。z = 4 から 1 周なら √(1 − 2) = ±i
    let got = follow("f(z)=sqrt(1+sqrt(z))", &circle(c(0.0, 0.0), 4.0, 0.0, 1.0, 60));
    assert!(near(got.value * got.value, c(-1.0, 0.0)), "{}", got.value);
    // 4 周で戻る（|z| = 4 は z = 1 も囲む）
    ends("f(z)=sqrt(1+sqrt(z))", &circle(c(0.0, 0.0), 4.0, 0.0, 4.0, 240), c(3f64.sqrt(), 0.0));
    // 定義の中の関数・スライダー
    let got = follow_with(&["f(z)=g(z)+1", "g(z)=sqrt(z-a)"], &[("a", c(0.0, 1.0))], 1e-3, "", &circle(c(0.0, 1.0), 1.0, 0.0, 1.0, 40));
    assert!(near(got.value, c(0.0, 0.0)) && near(got.main, c(2.0, 0.0)), "{} {}", got.value, got.main);
}

#[test]
fn staying_on_the_principal_value() {
    // 分岐点を囲まない道・枝の無い関数・大文字の Log と Arg は、戻れば元の値
    for row in ["f(z)=sqrt(z)", "f(z)=ln(z)", "f(z)=asin(z)", "f(z)=z^(1/3)", "f(z)=sqrt(z^(2)-1)"] {
        let got = follow(row, &circle(c(3.0, 0.2), 1.0, 0.3, 3.0, 60));
        assert!(got.stop == "null" && near(got.value, got.main), "{row}: {} {}", got.value, got.main);
    }
    for row in ["f(z)=z^(2)", "f(z)=1/z", "f(z)={Log}(z)", "f(z)={Arg}(z)", "f(z)=abs(z)+conj(z)", "f(z)=ln(abs(z))", "f(z)=e^(z)", "f(z)=2^(z)"] {
        let got = follow(row, &circle(c(0.0, 0.0), 1.0, 0.5, 1.0, 60));
        assert!(got.stop == "null" && near(got.value, got.main) && got.sheets.is_empty(), "{row}: {} {}", got.value, got.main);
    }
    // 1 つの式の中で、ln は続け、Log は主値
    let got = follow("f(z)=ln(z)-{Log}(z)", &circle(c(0.0, 0.0), 1.0, 0.5, 1.0, 60));
    assert!(near(got.value, c(0.0, TAU)) && near(got.main, c(0.0, 0.0)), "{} {}", got.value, got.main);
    // √(z²) は z そのもの、(√z)² は 1 周しても z
    ends("f(z)=sqrt(z^(2))", &circle(c(0.0, 0.0), 1.0, 0.3, 0.5, 30), -C::from_polar(1.0, 0.3));
    ends("f(z)=sqrt(z)^(2)", &circle(c(0.0, 0.0), 1.0, 0.3, 1.0, 30), C::from_polar(1.0, 0.3));
    // 途中の点: 半周した所（主値の切れ目の上）は i、少し過ぎると主値と符号が違う
    let half = follow("f(z)=sqrt(z)", &circle(c(0.0, 0.0), 1.0, 0.0, 0.5, 20));
    assert!(near(half.value, c(0.0, 1.0)), "{}", half.value);
    let past = follow("f(z)=sqrt(z)", &circle(c(0.0, 0.0), 1.0, 0.0, 0.55, 20));
    assert!(near(past.value, -past.main), "{} {}", past.value, past.main);
}

#[test]
fn big_jumps_are_followed_finely() {
    // 正三角形・正方形の 3〜4 点だけでも、1 周は 1 周
    for n in [3, 4, 5] {
        ends("f(z)=sqrt(z)", &circle(c(0.0, 0.0), 1.0, 0.1, 1.0, n), -C::from_polar(1.0, 0.05));
        ends("f(z)=ln(z)", &circle(c(0.0, 0.0), 1.0, 0.1, 1.0, n), c(0.0, 0.1 + TAU));
    }
    // 線分は、点の右側を通るか左側を通るかで決まる: −1 から 1 へ、0 の少し上・少し下
    let line = |y: f64| vec![c(-1.0, y), c(1.0, y)];
    let (up, down) = (follow("f(z)=sqrt(z)", &line(0.01)), follow("f(z)=sqrt(z)", &line(-0.01)));
    assert!(near(up.value, c(1.0, 0.01).sqrt()) && near(down.value, c(1.0, -0.01).sqrt()), "{} {}", up.value, down.value);
    // z¹⁰⁰ の √ は、線分の両端で中身が同じ値でも、間で 50 周する（√(z¹⁰⁰) = ±z⁵⁰）
    let path = [C::from_polar(1.0, 0.0), C::from_polar(1.0, TAU / 3.0), C::from_polar(1.0, 2.0 * TAU / 3.0), c(1.0, 0.0)];
    ends("f(z)=sqrt(z^(100)+0.5)", &path, c(1.5f64.sqrt(), 0.0));
    // 続きから: 前の番号を渡せば、同じ答え
    let round = circle(c(0.0, 0.0), 1.0, 0.0, 1.0, 30);
    let whole = follow("f(z)=ln(z)", &[&round[..], &round[1..]].concat());
    let first = follow("f(z)=ln(z)", &round);
    let text: Vec<String> = first.sheets.iter().map(|k| k.to_string()).collect();
    let rest = follow_with(&["f(z)=ln(z)"], &[], 1e-3, &text.join(","), &round);
    assert!(near(whole.value, rest.value) && near(whole.value, c(0.0, 2.0 * TAU)), "{} {}", whole.value, rest.value);
}

#[test]
fn stopping_at_a_branch_point() {
    // 上を通る・すぐ近くを通る・そこから始める・そこで終わる
    let zero = c(0.0, 0.0);
    for (row, path, at) in [
        ("f(z)=sqrt(z)", vec![c(-1.0, 0.0), c(1.0, 0.0)], zero),
        ("f(z)=sqrt(z)", vec![c(1.0, 1.0), c(-1.0, -1.0)], zero),
        ("f(z)=ln(z)", vec![c(1.0, 0.0), c(-1.0, 1e-5)], zero),
        ("f(z)=ln(z)", vec![zero, c(1.0, 0.0)], zero),
        ("f(z)=z^(1/3)", vec![c(1.0, 0.0), zero], zero),
        ("f(z)=sqrt(z^(2)-1)", vec![c(0.0, 0.0), c(2.0, 0.0)], c(1.0, 0.0)),
        ("f(z)=sqrt(z^(2)-1)", vec![c(-3.0, 0.0002), c(0.0, 0.0)], c(-1.0, 0.0)),
        ("f(z)=asin(z)", vec![c(-2.0, -1.0), c(0.0, 1.0)], c(-1.0, 0.0)),
        ("f(z)=atan(z)", vec![c(0.0, 0.0), c(0.0, 2.0)], c(0.0, 1.0)),
        ("f(z)=ln(1/z)", vec![c(-1.0, 0.0), c(1.0, 0.0)], zero),
        ("f(z)=sqrt((z-2)/(z+2))", vec![c(-3.0, 0.0), c(0.0, 0.0)], c(-2.0, 0.0)),
    ] {
        let got = follow(row, &path);
        assert!(got.stop.contains("\"why\":\"branch\""), "{row}: {}", got.stop);
        assert!(got.value.re.is_nan(), "{row}: 止まった先の値を出さない");
        let p = numbers(part(&got.stop, "at"));
        assert!((c(p[0], p[1]) - at).norm() < 1e-6, "{row}: {}", got.stop);
    }
    // ∞ の側（中身の値が null）と 0 の側
    assert!(follow("f(z)=ln(1/z)", &[c(-1.0, 0.0), c(1.0, 0.0)]).stop.contains("\"value\":null"));
    assert!(follow("f(z)=ln(z)", &[c(-1.0, 0.0), c(1.0, 0.0)]).stop.contains("\"value\":[0,0]"));
    // 値が重なるだけの点（(z − 1)√z の 1）・極（1/(z − 2)）・枝でない零点は、通ってよい
    ends("f(z)=(z-1)*sqrt(z)", &[c(0.5, 0.0), c(4.0, 0.0)], c(6.0, 0.0));
    ends("f(z)=sqrt(z)+1/(z-2)", &[c(1.0, 0.0), c(4.0, 0.0)], c(2.5, 0.0));
    // 中身が飛ぶ所（√(Arg z) の負の実軸）は、別の理由で止まる
    let got = follow("f(z)=sqrt({Arg}(z)+5)", &[c(-1.0, 1.0), c(-1.0, -1.0)]);
    assert!(got.stop.contains("broken"), "{}", got.stop);
    // 続け方の決まりが無い関数は、名前を言って断る
    let head = ask(&["f(z)=polylog(2,z)"], &[], "follow;0.001;;1,1,2,2");
    assert!(head.starts_with("{\"none\":"), "{head}");
}

#[test]
fn branch_points_in_view() {
    let points = |row: &str| -> (Vec<(f64, f64)>, bool) {
        let head = ask(&[row], &[], &format!("branches;{BOX}"));
        let mut v: Vec<(f64, f64)> = numbers(part(&head, "points")).chunks_exact(2).map(|p| ((p[0] * 1e6).round() / 1e6 + 0.0, (p[1] * 1e6).round() / 1e6 + 0.0)).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (v, head.contains("\"full\":true"))
    };
    assert_eq!(points("f(z)=sqrt(z)"), (vec![(0.0, 0.0)], true));
    assert_eq!(points("f(z)=sqrt(z^(2)-1)"), (vec![(-1.0, 0.0), (1.0, 0.0)], true));
    assert_eq!(points("f(z)=asin(z)"), (vec![(-1.0, 0.0), (1.0, 0.0)], true));
    assert_eq!(points("f(z)=atan(z)"), (vec![(0.0, -1.0), (0.0, 1.0)], true));
    assert_eq!(points("f(z)=ln((z-2)/(z+2))"), (vec![(-2.0, 0.0), (2.0, 0.0)], true));
    assert_eq!(points("f(z)=ln(z^(2)+1)+z^(1/3)"), (vec![(0.0, -1.0), (0.0, 0.0), (0.0, 1.0)], true));
    assert_eq!(points("f(z)=z^(2)"), (vec![], true));
    assert_eq!(points("f(z)=sqrt(z-20)"), (vec![], true));
    // 入れ子の √ は、全部とは言わない
    assert!(!points("f(z)=sqrt(1+sqrt(z))").1);
}

// ------------------------------------------------------------------ CN8

/// (状態, 解の並び（実部・虚部の順。[x, y, 重複度, 縁の上]）)
fn preimage(rows: &[&str], sliders: &[(&str, C)], w: C, area: &str) -> (String, Vec<[f64; 4]>) {
    let head = ask(rows, sliders, &format!("preimage;{area};{},{}", w.re, w.im));
    let mut v: Vec<[f64; 4]> = numbers(part(&head, "roots")).chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
    v.sort_by(|a, b| ((a[0] * 1e6).round(), a[1]).partial_cmp(&((b[0] * 1e6).round(), b[1])).unwrap());
    (part(&head, "state").trim_matches('"').to_string(), v)
}

/// 全部の解が (点, 重複度) の並びと合う
fn is(row: &str, w: C, want: &[(C, f64)]) {
    let (state, got) = preimage(&[row], &[], w, BOX);
    assert_eq!(state, "all", "{row} = {w}: {got:?}");
    assert_eq!(got.len(), want.len(), "{row} = {w}: {got:?}");
    for (z, m) in want {
        assert!(got.iter().any(|g| (c(g[0], g[1]) - z).norm() < 1e-9 * (1.0 + z.norm()) && g[2] == *m), "{row} = {w}: {z}（{m} 重）が無い: {got:?}");
    }
}

#[test]
fn every_solution_with_its_order() {
    let (one, i) = (c(1.0, 0.0), c(0.0, 1.0));
    let cube = |w: C| -> Vec<(C, f64)> { (0..3).map(|k| (C::from_polar(w.norm().cbrt(), (w.arg() + TAU * k as f64) / 3.0), 1.0)).collect() };
    for w in [one, i, c(-8.0, 0.0), c(2.0, -3.0), c(1e-3, 0.0)] {
        is("f(z)=z^(3)", w, &cube(w));
    }
    is("f(z)=z^(3)", c(0.0, 0.0), &[(c(0.0, 0.0), 3.0)]);
    is("@conformal(z^(2)+1)", c(0.0, 0.0), &[(i, 1.0), (-i, 1.0)]);
    is("f(z)=z^(2)+1", one, &[(c(0.0, 0.0), 2.0)]);
    // 展開した式の重解: (z − 1)³・(z − 1)²(z + 2)
    is("f(z)=z^(3)-3z^(2)+3z-1", c(0.0, 0.0), &[(one, 3.0)]);
    is("f(z)=z^(3)-3z+2", c(0.0, 0.0), &[(one, 2.0), (c(-2.0, 0.0), 1.0)]);
    is("f(z)=(z-1)^(5)(z+i)^(2)", c(0.0, 0.0), &[(one, 5.0), (-i, 2.0)]);
    // 近い 2 つの解を、1 つにまとめない
    is("f(z)=(z-1)(z-1.001)", c(0.0, 0.0), &[(one, 1.0), (c(1.001, 0.0), 1.0)]);
    // 分数式: 1/z = w、(z² + 1)/z = 2 は 1 の 2 重
    is("f(z)=1/z", c(0.0, 2.0), &[(c(0.0, -0.5), 1.0)]);
    is("f(z)=1/z", c(0.0, 0.0), &[]);
    is("f(z)=(z^(2)+1)/z", c(2.0, 0.0), &[(one, 2.0)]);
    is("f(z)=1/(z^(2)+1)", c(0.5, 0.0), &[(one, 1.0), (-one, 1.0)]);
    // e^z = 1 は 0（見えている範囲に ±2πi は無い）。範囲を広げると列になる
    is("f(z)=e^(z)", one, &[(c(0.0, 0.0), 1.0)]);
    is("f(z)=e^(z)", c(-1.0, 0.0), &[(c(0.0, PI), 1.0), (c(0.0, -PI), 1.0)]);
    let (state, got) = preimage(&["f(z)=e^(z)"], &[], one, "-20,20,-20,20");
    assert_eq!((state.as_str(), got.len()), ("all", 7));
    for (k, g) in got.iter().enumerate() {
        assert!((c(g[0], g[1]) - c(0.0, TAU * (k as f64 - 3.0))).norm() < 1e-9, "{got:?}");
    }
    // sin z = 1 は 2 重
    is("f(z)=sin(z)", one, &[(c(PI / 2.0, 0.0), 2.0), (c(-1.5 * PI, 0.0), 2.0)]);
    is("f(z)=tan(z)", c(0.0, 0.0), &[(c(0.0, 0.0), 1.0), (c(PI, 0.0), 1.0), (c(-PI, 0.0), 1.0)]);
}

#[test]
fn values_never_taken() {
    let (one, i) = (c(1.0, 0.0), c(0.0, 1.0));
    // e^z = 0・1/z = 0・tan z = i・√z = −1（主値の実部は 0 以上）・√z = −i（主値の √(−1) は i）・|z| = −1・Re z = i・ln z = 4i（虚部は π まで）
    for (row, w) in [
        ("f(z)=e^(z)", c(0.0, 0.0)), ("f(z)=1/z", c(0.0, 0.0)), ("f(z)=tan(z)", i), ("f(z)=sqrt(z)", -one), ("f(z)=sqrt(z)", -i), ("f(z)=abs(z)", -one),
        ("f(z)=Re(z)", i), ("f(z)=ln(z)", c(0.0, 4.0)), ("f(z)=3", one), ("f(z)=z^(1/3)", -one), ("f(z)=1/(z-1)+2", c(2.0, 0.0)), ("f(z)=asin(z)", c(3.0, 0.0)),
    ] {
        is(row, w, &[]);
    }
    // 分母も 0 になる点は、解でない
    is("f(z)=(z^(2)-1)/(z-1)", c(2.0, 0.0), &[]);
    is("f(z)=(z^(2)-1)/(z-1)", c(3.0, 0.0), &[(c(2.0, 0.0), 1.0)]);
    // 範囲の外の解は、無いことにして数えも合わせる
    is("f(z)=z-20", c(0.0, 0.0), &[]);
}

#[test]
fn inverse_through_roots_and_conjugates() {
    let i = c(0.0, 1.0);
    is("f(z)=sqrt(z)", i, &[(c(-1.0, 0.0), 1.0)]);
    is("f(z)=sqrt(z)", c(1.0, 1.0), &[(c(0.0, 2.0), 1.0)]);
    is("f(z)=sqrt(z^(2)-1)", c(0.0, 1.0), &[(c(0.0, 0.0), 2.0)]);
    is("f(z)=2ln(z)+1", c(1.0, 2.0 * PI), &[(c(-1.0, 0.0), 1.0)]);
    is("f(z)=surd(z,3)", c(1.0, 1.0), &[(c(-2.0, 2.0), 1.0)]);
    is("f(z)=asin(z)", c(0.5, 0.5), &[(c(0.5, 0.5).sin(), 1.0)]);
    is("f(z)=conj(z)", c(2.0, 3.0), &[(c(2.0, -3.0), 0.0)]);
    is("f(z)=conj(z)^(2)", c(0.0, 2.0), &[(c(1.0, -1.0), 0.0), (c(-1.0, 1.0), 0.0)]);
    is("f(z)=abs(z-1)", c(0.0, 0.0), &[(c(1.0, 0.0), 0.0)]);
    // 分岐点の値の所は、重複度を言わない
    is("f(z)=sqrt(z)", c(0.0, 0.0), &[(c(0.0, 0.0), 0.0)]);
    is("f(z)={Log}(z)", c(0.0, PI), &[(c(-1.0, 0.0), 1.0)]);
    is("f(z)={Log}(z)", c(0.0, -PI), &[]);
}

#[test]
fn what_cannot_be_listed_or_checked() {
    let state = |row: &str, w: C| preimage(&[row], &[], w, BOX);
    let one = c(1.0, 0.0);
    // 曲線
    for (row, w) in [("f(z)=abs(z)", one), ("f(z)=Re(z)", one), ("f(z)=Im(z^(2))", c(0.0, 0.0)), ("f(z)=z*conj(z)", one), ("f(z)=z+conj(z)", one)] {
        assert_eq!(state(row, w).0, "curve", "{row}");
    }
    // どの点でも
    assert_eq!(state("f(z)=3", c(3.0, 0.0)).0, "everywhere");
    assert_eq!(state("f(z)=(z+1)^(2)-z^(2)-2z", one).0, "everywhere");
    // 点で出せるが、数え漏れは確かめられない: z² = z̄ は 0 と 1 の 3 乗根
    let (s, v) = state("f(z)=z^(2)-conj(z)", c(0.0, 0.0));
    assert_eq!((s.as_str(), v.len()), ("some", 4), "{v:?}");
    let (s, v) = state("f(z)=sqrt(z)+z", c(6.0, 0.0));
    assert_eq!((s.as_str(), v.len()), ("some", 1), "{v:?}");
    assert!((v[0][0] - 4.0).abs() < 1e-8, "{v:?}");
    // e^{1/z} = 1 の解は 0 に限りなく集まる
    assert_eq!(state("f(z)=e^(1/z)", one).0, "some");
    // 0 が範囲の外なら、数えられる: z = 1/(2πi) は [0.01, 1] × [−1, 1] に無く、2 = e^{1/z} の z = 1/ln 2 も外。e² = e^{1/z} の 1/2 は中
    let (s, v) = preimage(&["f(z)=e^(1/z)"], &[], c(2.0f64.exp(), 0.0), "0.3,1,-0.1,0.1");
    assert_eq!((s.as_str(), v.len()), ("all", 1), "{v:?}");
    // 多すぎれば個数だけ（−5 から 5 に sin 1000z = 0 は 2·1591 + 1 個）
    let head = ask(&["f(z)=sin(1000z)"], &[], "preimage;-5,5,-0.1,0.1;0,0");
    assert!(head.contains("\"state\":\"many\",\"count\":3183"), "{head}");
    // 縁の値が大きすぎて数えられない: 見つけたものは、全部とは言わずに
    let (s, v) = state("f(z)=e^(z^(6))-1", c(0.0, 0.0));
    assert_eq!((s.as_str(), v.iter().filter(|r| r[0].hypot(r[1]) < 0.5).count()), ("some", 1), "0 は 6 重の 1 点: {} 点", v.len());
    // 残りは z⁶ = 2πik（z⁶ が 2πi の整数倍）
    for r in v.iter().filter(|r| r[0].hypot(r[1]) > 0.5) {
        let k = c(r[0], r[1]).powi(6) / c(0.0, TAU);
        assert!((k - k.re.round()).norm() < 1e-4 && k.re.round() != 0.0, "{r:?}: {k}");
    }
}

#[test]
fn solutions_on_the_edge() {
    // 縁の上（z = 5・角 5 + 4i）と、縁のすぐ外
    let (s, v) = preimage(&["f(z)=z-5"], &[], c(0.0, 0.0), BOX);
    assert_eq!((s.as_str(), v), ("all", vec![[5.0, 0.0, 1.0, 1.0]]));
    let (s, v) = preimage(&["f(z)=(z-5-4i)(z-1)^(2)"], &[], c(0.0, 0.0), BOX);
    assert_eq!((s.as_str(), v.len()), ("all", 2), "{v:?}");
    assert_eq!([v[0][2], v[0][3], v[1][2], v[1][3]], [2.0, 0.0, 1.0, 1.0]);
    let (s, v) = preimage(&["f(z)=(z-5.0001)(z-1)"], &[], c(0.0, 0.0), BOX);
    assert_eq!((s.as_str(), v.len()), ("all", 1), "{v:?}");
}

#[test]
fn the_count_matches_the_argument_principle() {
    // 別の道: 縁の像の偏角の増え方を細かい折れ線で数え、解の重複度の和と比べる
    let area = [-5.0, 5.0, -4.0, 4.0];
    let cases: Vec<(&str, fn(C) -> C)> = vec![
        ("f(z)=z^(5)-3z+1", |z| z.powi(5) - 3.0 * z + 1.0),
        ("f(z)=z^(4)+i z^(2)+2", |z| z.powi(4) + C::i() * z * z + 2.0),
        ("f(z)=sin(z)+z^(2)", |z| z.sin() + z * z),
        ("f(z)=e^(z)-z", |z| z.exp() - z),
        ("f(z)=cos(z^(2))", |z| (z * z).cos()),
        ("f(z)=z e^(z)+cosh(z)", |z| z * z.exp() + z.cosh()),
    ];
    for (row, f) in cases {
        for w in [c(0.0, 0.0), c(1.3, -0.4), c(-20.0, 7.0)] {
            let corners = [c(area[0], area[2]), c(area[1], area[2]), c(area[1], area[3]), c(area[0], area[3]), c(area[0], area[2])];
            let mut total = 0.0;
            for e in corners.windows(2) {
                let n = 40_000;
                for k in 0..n {
                    let at = |k: usize| f(e[0] + (e[1] - e[0]) * (k as f64 / n as f64)) - w;
                    total += (at(k + 1) / at(k)).arg();
                }
            }
            let count = (total / TAU).round();
            let (s, v) = preimage(&[row], &[], w, BOX);
            assert_eq!(s, "all", "{row} = {w}");
            assert_eq!(v.iter().map(|r| r[2]).sum::<f64>(), count, "{row} = {w}: {v:?}");
            for r in &v {
                assert!((f(c(r[0], r[1])) - w).norm() < 1e-8 * (1.0 + w.norm()), "{row} = {w}: {r:?}");
            }
        }
    }
}

#[test]
fn sliders_and_definitions() {
    // z² + c = 0（c = 1 + 2i）と、別の行の関数
    let s = [("c", c(1.0, 2.0))];
    let (state, v) = preimage(&["f(z)=z^(2)+c"], &s, c(0.0, 0.0), BOX);
    assert_eq!((state.as_str(), v.len()), ("all", 2));
    assert!((c(v[1][0], v[1][1]).powi(2) + s[0].1).norm() < 1e-12);
    let (state, v) = preimage(&["f(z)=g(g(z))", "g(z)=z^(2)"], &[], c(16.0, 0.0), BOX);
    assert_eq!((state.as_str(), v.len()), ("all", 4));
}

/// 式で書いた行と同じ答え。$\{z\in\mathbb C\mid f(z)=w\}$ は全部の解。$f^{-1}(\{w\})$ は、ℂ と書いていなければ f を実数の関数と読むので（前から）、
/// 押した点の答えのうち実軸の上のもの
#[test]
fn the_same_as_a_written_inverse_image() {
    for (body, w, text) in [
        ("z^(3)", c(1.0, 0.0), "1"), ("z^(2)+1", c(0.0, 0.0), "0"), ("z^(3)-3z+2", c(0.0, 0.0), "0"), ("z^(2)", c(0.0, 2.0), "2i"), ("1/z", c(0.0, 0.0), "0"),
        ("e^(z)", c(1.0, 0.0), "1"), ("e^(z)", c(0.0, 0.0), "0"),
    ] {
        let def = format!("f(z)={body}");
        let (state, all) = preimage(&[&def], &[], w, "-5,5,-5,5");
        assert_eq!(state, "all");
        let real: Vec<[f64; 4]> = all.iter().copied().filter(|g| g[1] == 0.0).collect();
        let mut rows = vec![(format!("⦃z∣(z∈ℂ)∧(f(z)={text})⦄"), &all)];
        if w.im == 0.0 {
            rows.push((format!("f^(-1)(⦃{text}⦄)"), &real));
        }
        for (row, want) in rows {
            let written = Sets::new().def(&def).shape(&row).points;
            let near = |p: &[f64; 3], g: &[f64; 4]| (p[0] - g[0]).hypot(p[1] - g[1]) < 1e-5;
            assert!(want.iter().all(|g| written.iter().any(|p| near(p, g))) && written.iter().all(|p| want.iter().any(|g| near(p, g))), "{def} の {row}: 行 {written:?}・押した点 {want:?}");
        }
    }
}
