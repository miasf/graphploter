//! d の無い積分 ∫_M f := ∫_M f vol_M（`src/forms/volume.rs`）: 点は値の和、曲線は ds、領域は dx dy、面は dS、立体は dV。

use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;

fn answer(line: &str) -> (String, Option<f64>) {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
    }
    let mut own = [rows.last().unwrap().to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return (format!("誤り: {e}"), None),
    };
    let kind = graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
    let value = graph_core::equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0);
    (kind, value)
}

#[track_caller]
fn value(line: &str, v: f64, words: &str) {
    let (kind, got) = answer(line);
    assert!(got.is_some_and(|g| (g - v).abs() < 1e-6 * (1.0 + v.abs())), "{line}: {got:?} でなく {v}（{kind}）");
    assert!(kind.contains(words), "{line}: {kind}");
}

const PI: f64 = std::f64::consts::PI;

#[test]
fn points_are_added() {
    let sum = "値の和";
    value("@lebint(⦃3⦄; {dx}; {auto})(x^(2))", 9.0, sum);
    value("@lebint(⦃1,2,3⦄; {dx}; {auto})(x)", 6.0, sum);
    value("@lebint(⦃1,1,2⦄; {dx}; {auto})(x)", 3.0, sum);
    value("@lebint(⦃2,5⦄; {dx}; {auto})(1)", 2.0, sum);
    value("f(x)=x^(2) ; @lebint(⦃1,2⦄; {dx}; {auto})(f)", 5.0, sum);
    value("$a=3 ; @lebint(⦃1,a⦄; {dx}; {auto})(ax)", 12.0, sum);
    value("A=⦃1,2,3⦄ ; @intset((x,y),(x,y)∈A; {form})(x)", 6.0, sum);
    value("@lebint(⦃x∣x^(2)=4⦄; {dx}; {auto})(x^(2))", 8.0, sum);
    value("@lebint(ℕ; {dx}; {auto})(((1)/(2^(n))))", 1.0, sum);
    value("@intset((x,y),(x,y)∈⦃(1,2),(3,4)⦄; {form})(xy)", 14.0, sum);
    // dx を書けば、点の長さは 0
    value("@lebint(⦃1,2,3⦄; {dx}; x)(x)", 0.0, "点の長さは 0");
    // 向きのついた端は、値の差
    value("@intset((x,y),(x,y)∈∂([1,2]); {form})(x^(2))", 3.0, "縁の片ごとの寄与");
    // 決まらない和は、数を言わない
    assert_eq!(answer("@lebint(ℕ; {dx}; {auto})(((1)/(n)))").1.filter(|v| v.is_finite()), None);
    assert!(answer("@lebint(ℤ; {dx}; {auto})(n)").0.starts_with("誤り"));
}

#[test]
fn intervals_keep_dx() {
    value("@intset([1,2]; {form})(x^(2))", 7.0 / 3.0, "dx を補って");
    value("@intset([0,2]; {form})(1)", 2.0, "dx を補って");
    value("@int({auto},0,1)(x)", 0.5, "dx を補って");
    value("@lebint([0,1]∪[2,3]; {dx}; {auto})(x)", 3.0, "dx を補って");
    // 点と区間を合わせた範囲は、書いてもらう
    assert!(answer("@lebint([0,1]∪⦃2⦄; {dx}; {auto})(x)").0.contains("次元の違うもの"));
    value("@lebint([0,1]∪⦃2⦄; {dx}; x)(x)", 0.5, "");
}

/// 補った積分・vol_M と書いた積分・ds などと書いた積分が同じ
#[test]
fn by_dimension() {
    let circle = "C= ⦃(x,y)∣x^(2)+y^(2)=1⦄";
    for body in ["{form})(x^(2)", "{form})(x^(2) {vol_C}", "{form})(x^(2) {vol_M}", "{d_s})(x^(2)"] {
        value(&format!("{circle} ; @intset((x,y),(x,y)∈C; {body})"), PI, "");
    }
    value(&format!("{circle} ; @intset((x,y),(x,y)∈C; {{form}})(1)"), 2.0 * PI, "弧長 ds を補って");
    value("C=⦃(cos t,sin t)∣0<=t<=2pi⦄ ; @intset((x,y),(x,y)∈C; {form})(x^(2))", PI, "弧長 ds を補って");
    value("@intset([0,1]×[0,1]; {form})(xy)", 0.25, "dx dy を補って");
    value("@intset((x,y),x^(2)+y^(2)<=1; {form})(1)", PI, "dx dy を補って");
    let disc = "D=⦃(x,y)∣x^(2)+y^(2)<=4⦄";
    for body in ["{form})(1", "{form})({vol_D}", "{d_A})(1"] {
        value(&format!("{disc} ; @intset((x,y),(x,y)∈D; {body})"), 4.0 * PI, "");
    }
    value(&format!("{disc} ; @intset((x,y),(x,y)∈∂(D); {{form}})(1)"), 4.0 * PI, "弧長 ds を補って");
    value("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {form})(z^(2))", 4.0 * PI / 3.0, "dS を補って");
    value("@intset([0,1]×[0,2]×[0,3]; {form})(xyz)", 4.5, "dV を補って");
}

/// 決め忘れた形式の名前は、体積で積まない
#[test]
fn unknown_forms_are_refused() {
    assert!(answer("C= ⦃(x,y)∣x^(2)+y^(2)=1⦄ ; @intset((x,y),(x,y)∈C; {form})({omega})").0.contains("ω = x dy − y dx のように行で決めて"));
}
