//! 媒介変数 u・v・t を使う値の定義 `W = u + iv`（#370）: スライダーの値でなく、使う行（曲面の行など）の中で式として展開する。
//! 前は値の定義の行が「変数 'u' はここでは使えません」、使う行が「変数 'W' はここでは使えません」で、
//! u・v のスライダーを足すと W が定数になって面が 1 点に潰れていた。
//! ふつうの値の定義（数・スライダーの式・Σ・∫ が束縛する添字）は今までどおりスライダー（パラメータの定義）

use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::{definitions, plot};
use num_complex::Complex64 as C;

/// 曲面の行（issue の 2 行目を計算エンジンの文字列にしたもの）。範囲は `r`
fn enneper(r: f64) -> String {
    format!("⦃( Re (W-W^(5)/5), Re (i(W+W^(5)/5)), Re (2W^(3)/3))∣-{r}<=u<={r},-{r}<=v<={r}⦄")
}

fn params_of(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect()
}

fn compiled(src: &str, defs: &str, ps: &[(&str, f64)]) -> Result<Plot, String> {
    let params = params_of(ps);
    let _d = install(Defs::parse(defs, &params));
    compile_with(src, &params, &Space::standard())
}

/// 行 `src` を、定義 `defs`（画面と同じく、行そのものも足す）で描いた頂点（x, y, z の組）と説明
fn mesh(src: &str, defs: &str) -> (Vec<[f32; 3]>, String) {
    graph_core::mesh::set_fixed_timing(true);
    let e = compiled(src, &format!("{defs}\n{src}"), &[]).err();
    assert!(e.is_none(), "{src}: {e:?}");
    definitions(&format!("{defs}\n{src}"));
    let m = plot(src, &[-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    let p = m.positions();
    (p.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(), m.kind())
}

fn max_abs(ps: &[[f32; 3]], k: usize) -> f32 {
    ps.iter().map(|p| p[k].abs()).filter(|v| v.is_finite()).fold(0.0, f32::max)
}

#[test]
fn value_with_u_v_is_expanded_in_the_surface_row() {
    // 値の定義の行は誤りでなく、使う行で展開する式の定義（描かない）
    let (ps, kind) = mesh("W = u+iv", "");
    assert!(ps.is_empty(), "定義の行は描かない: {}", ps.len());
    assert_eq!(kind, "W の定義（u, v を含む式。使う行で展開します）");
    assert!(matches!(compiled("W = u+iv", "W = u+iv", &[]), Ok(Plot::Multi(v)) if v.is_empty()));

    // 使う行: エンネパー型の極小曲面。u = v = 1.3 の角で x = Re(W − W⁵/5) = 1.3 + 1.3⁵·4/5 ≈ 4.27、z = Re(2W³/3) = −2·1.3³·2/3 ≈ −2.93
    let (ps, kind) = mesh(&enneper(1.3), "W = u+iv");
    assert!(ps.len() > 500, "面の頂点が少ない（1 点に潰れた？）: {}", ps.len());
    assert!(kind.starts_with("像集合"), "{kind}");
    let corner = 1.3 + 1.3f32.powi(5) * 4.0 / 5.0;
    assert!((max_abs(&ps, 0) - corner).abs() < 0.02, "x の端 {} ≠ {corner}", max_abs(&ps, 0));
    // y = −Im(W + W⁵/5) の端は u = 0, v = ±1.3 の 1.3 + 1.3⁵/5 ≈ 2.04
    let edge = 1.3 + 1.3f32.powi(5) / 5.0;
    assert!((max_abs(&ps, 1) - edge).abs() < 0.02, "y の端 {} ≠ {edge}", max_abs(&ps, 1));
    let zc = 4.0 * 1.3f32.powi(3) / 3.0;
    assert!((max_abs(&ps, 2) - zc).abs() < 0.02, "z の端 {} ≠ {zc}", max_abs(&ps, 2));

    // u・v の範囲が効く: 0.5 なら x の端は 0.5 + 0.5⁵·4/5 = 0.525
    let (small, _) = mesh(&enneper(0.5), "W = u+iv");
    let c = 0.5 + 0.5f32.powi(5) * 4.0 / 5.0;
    assert!((max_abs(&small, 0) - c).abs() < 0.005, "x の端 {} ≠ {c}", max_abs(&small, 0));
}

#[test]
fn expanded_value_matches_the_written_out_row() {
    // 値の定義を展開した面は、W を u + iv と書いた面と頂点がビットまで同じ
    let written = "⦃( Re ((u+iv)-(u+iv)^(5)/5), Re (i((u+iv)+(u+iv)^(5)/5)), Re (2(u+iv)^(3)/3))∣-1.3<=u<=1.3,-1.3<=v<=1.3⦄";
    let (a, _) = mesh(&enneper(1.3), "W = u+iv");
    let (b, _) = mesh(written, "");
    assert_eq!(a.len(), b.len());
    assert!(a.iter().zip(&b).all(|(p, q)| p.iter().zip(q).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()))));
    // 値の定義が値の定義を使う（W2 = W^2）・曲線の t も
    let (c, _) = mesh("(Re Z, Im Z, 0)", "W = u+iv\nZ = W^2");
    assert!(c.len() > 500, "{}", c.len());
    let (d, kind) = mesh("(cos t, sin t, h)", "h = t/4");
    assert!(d.len() > 20 && kind.starts_with("媒介変数表示"), "{} {kind}", d.len());
    assert!((d.iter().map(|p| p[2]).fold(f32::MIN, f32::max) - 5.0 / 4.0).abs() < 1e-3);
}

#[test]
fn ordinary_values_stay_sliders() {
    // 数・スライダーの式はパラメータ（スライダー）のまま
    assert!(matches!(compiled("a = 2", "a = 2", &[]), Ok(Plot::Param { value, .. }) if value == C::new(2.0, 0.0)));
    assert!(matches!(compiled("b = 2a", "b = 2a", &[("a", 3.0)]), Ok(Plot::Param { value, .. }) if value == C::new(6.0, 0.0)));
    // Σ・∫ が束縛する t は媒介変数でない
    for (src, want) in [("c = @sum(t,1,3) t", 6.0), ("b = @int(t,0,1)(t)", 0.5)] {
        match compiled(src, src, &[]) {
            Ok(Plot::Param { value, .. }) => assert!((value - C::new(want, 0.0)).norm() < 1e-9, "{src}: {value}"),
            Ok(_) => panic!("{src}: パラメータでない"),
            Err(e) => panic!("{src}: {e}"),
        }
    }
    // u・v がスライダーなら、今までどおりスライダーの値の式（W は定数。使ったスライダーは u, v）
    match compiled("W = u+iv", "W = u+iv", &[("u", 1.0), ("v", 2.0)]) {
        Ok(Plot::Param { value, uses, .. }) => {
            assert_eq!(value, C::new(1.0, 2.0));
            assert_eq!(uses, ["u", "v"]);
        }
        Ok(_) => panic!("パラメータでない"),
        Err(e) => panic!("{e}"),
    }
    // 座標を使う式は今までどおり方程式（R が決まっていなければ R の名前の誤り）
    let e = compiled("R = x^2+y^2", "R = x^2+y^2", &[]).err().unwrap_or_default();
    assert!(e.starts_with("変数 'R' はここでは使えません"), "{e}");
}
