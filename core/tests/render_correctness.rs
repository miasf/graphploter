//! 文書 22（`docs/plan-render-correctness.md`）のテスト。ステップ RCn のテストは `rcn_` で始める。
//!
//! RC1: 無限積が 0 に発散するとき、値の注・点ごとの積の注に理由の一言（利用者が決めた文）が入る
//! RC5: 3D の連立の接する交わり・小さい円を、座標 = 式 を代入した平面の陰関数で描く（D6: 今の線が無いか短いときだけ）
//! RC6: 閉集合（≤ の共通部分）の 3D の領域に「境界の一部を含みません」が付かない（稜線・角の三角形の型）
use graph_core::eval::Params;
use graph_core::{definitions, expand, plot, MeshResult};

const WHY: &str = "積の収束は 0 でない値に近づくことなので、0 に近づく積は発散と言います";

/// 値と、そのとき出た説明の注
fn value_and_notes(src: &str) -> (Result<f64, String>, String) {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    let v = graph_core::equation::eval_constant(src);
    (v, expand::notes().join(" "))
}

fn run_2d(src: &str, (lo, hi): (f64, f64)) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    plot(
        src, &[lo, hi, lo, hi, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn rc1_value_notes_say_why_zero_is_divergence() {
    for src in [
        "@prod(k,1,∞) (k ln(1+1/k))",
        "@prod(k,1,∞) (1-1/(k+1))",
        "@prodset(p; isprime (p)=1) (1-1/p)",
    ] {
        let (v, notes) = value_and_notes(src);
        assert_eq!(v, Ok(0.0), "{src}");
        assert!(notes.contains("Π は 0 に発散します") && notes.contains(WHY), "{src}: {notes}");
    }
}

#[test]
fn rc1_pointwise_note_says_why_once() {
    // x = ±√(k) の近くでなく、x² が大きいと項 1 − x²/k が 0 に向かう点が出る。理由は 1 回だけ
    let m = run_2d("y=@prod(k,1,∞) (1-x^(2)/k)", (-3.0, 3.0));
    let kind = m.kind();
    assert!(kind.contains("0 に発散") && kind.contains(WHY), "{kind}");
    assert_eq!(kind.matches(WHY).count(), 1, "{kind}");
    // 0 に発散する点が無い積には入らない
    let m = run_2d("y=@prod(k,1,∞) (1+x/k)", (0.5, 3.0));
    assert!(!m.kind().contains(WHY), "{}", m.kind());
}

/// RC1 の 4 か所目（D12）: 厳密値の道の「存在しません」の理由にも同じ一言
#[test]
fn rc1_exact_reason_says_why_zero_is_divergence() {
    use graph_core::exact::{evaluate, Outcome};
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    match evaluate("@prod(k,1,∞) (1-1/(k+1))", &params).outcome {
        Outcome::NotExist(why) => assert!(why.contains("0 に発散します") && why.contains(WHY), "{why}"),
        other => panic!("{other:?}"),
    }
}

/// RC8（D8・#362）: 極限だけの行の説明（種類の文）に、振れ幅の縮み方と n = 2^47 に残る振れ幅が出る
#[test]
fn rc8_limit_row_explains_residual_amplitude() {
    for (src, var) in [("@lim(n,∞) sin(n)/sqrt(n)", "n"), ("@lim(x,∞) sin(x)/sqrt(x)", "x")] {
        let m = run_2d(src, (-3.0, 3.0));
        let kind = m.kind();
        assert!(kind.contains(&format!("振れ幅は {var}^(−0.5) ほどで縮みます。{var} = 2^47 で ±")) && kind.contains("値はその桁まで"), "{src}: {kind}");
    }
    // 振れ幅を見ない（遠くの項の値がそろう）列には出ない
    let m = run_2d("@lim(n,∞) sin(n)/n", (-3.0, 3.0));
    assert!(!m.kind().contains("振れ幅"), "{}", m.kind());
}

// ---------------------------------------------------------------- RC6

/// 3D の領域（画面と同じ細かさ 150・80。表示範囲は ±`half`。一覧の 816・817・872 は箱 ±2、211 は ±5）
fn run_3d(src: &str, half: f64) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let d = [-half, half, -half, half, -half, half];
    plot(
        src, &d, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

const PART: &str = "境界の一部を含みません";

/// 円柱 2 本・3 本・球 4 つの ≤ の共通部分（一覧の 816・817・872）は閉集合なので「境界の一部を含みません」が付かない。
/// 稜線（2 つの面が交わる線）・角（3 つの球が交わる点）の三角形の型が「含まない縁」になっていた。
/// 平面 5 枚の多面体（一覧の 211。箱 ±5）も同じ誤りだった（`--guard RC6` で見つけた）
#[test]
fn rc6_closed_intersections_have_no_open_note() {
    for src in [
        "⦃(x,y,z)∣x^(2)+y^(2)<=1,x^(2)+z^(2)<=1⦄",
        "⦃(x,y,z)∣x^(2)+y^(2)<=1,y^(2)+z^(2)<=1,z^(2)+x^(2)<=1⦄",
        "⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1,(x-1)^(2)+y^(2)+z^(2)<=1,(x-1/2)^(2)+(y- sqrt(3)/2)^(2)+z^(2)<=1,(x-1/2)^(2)+(y- sqrt(3)/6)^(2)+(z- sqrt(6)/3)^(2)<=1⦄",
        "x^2+y^2<=1,x^2+z^2<=1",
        "x+y+z<=4,2x+y<=5,x>=0,y>=0,z>=0",
    ] {
        for half in [2.0, 3.0, 5.0] {
            let m = run_3d(src, half);
            assert!(!m.indices().is_empty(), "{src}（±{half}）: 面が無い");
            assert!(!m.kind().contains(PART), "{src}（±{half}）: {}", m.kind());
        }
    }
}

/// 片方が開いた不等式・開いた球は今どおり（開いた面と閉じた面が混ざれば文が付き、開いた球だけなら付かない）
#[test]
fn rc6_open_parts_keep_their_note() {
    for src in ["⦃(x,y,z)∣x^(2)+y^(2)<=1,x^(2)+z^(2)<1⦄", "x^2+y^2<=1,x^2+z^2<1", "x^2+y^2+z^2<=4,z<1"] {
        for half in [2.0, 3.0] {
            let m = run_3d(src, half);
            assert!(m.kind().contains(PART), "{src}（±{half}）: {}", m.kind());
        }
    }
    for src in ["x^2+y^2+z^2<1", "⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<1⦄", "x^2+y^2<1,x^2+z^2<1"] {
        let m = run_3d(src, 2.0);
        assert!(!m.kind().contains("含"), "{src}: {}", m.kind());
    }
}

// ---- RC2: 重根の書き換え（D1）。偶数乗の重根を帯で塗らず、重根の点・交わりを取りこぼさない ----

/// 頂点（添えの線・点も合わせ、NaN の区切りを除く）
fn rc2_points(m: &mut MeshResult) -> Vec<[f32; 3]> {
    let mut pos = m.positions();
    pos.extend(m.take_extra());
    pos.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect()
}

/// 3D の表示範囲 ±r（`flat` でない）
fn rc2_run_3d(src: &str, r: f64) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let rd = graph_core::equation::rot_dims(3);
    plot(
        src, &[-r, r, -r, r, -r, r], 64, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn rc2_even_powers_draw_the_same_curve_as_the_base() {
    let bits = |m: &MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    let base = run_2d("x^2+y^2-1=0", (-2.0, 2.0));
    assert!(base.positions().len() > 300 && !base.gpu2d_glsl().is_empty());
    for src in ["(x^2+y^2-1)^2=0", "(x^2+y^2-1)^8=0", "(x^2+y^2-1)^64=0", "(x^2+y^2-1)^128=0", "0=(x^2+y^2-1)^8", "2 abs(x^2+y^2-1)^3=0"] {
        let m = run_2d(src, (-2.0, 2.0));
        assert_eq!(bits(&m), bits(&base), "{src} の曲線が x²+y²−1 = 0 と違う");
        // GPU の画素ごとの描き方も同じ式（帯・全面で塗らない）。0 = … は向きが逆（0 − F）なので、べき乗の無いことだけ見る
        if src.starts_with("0=") {
            assert!(!m.gpu2d_glsl().is_empty() && !m.gpu2d_glsl().contains(", 8)"), "{src}");
        } else {
            assert_eq!(m.gpu2d_glsl(), base.gpu2d_glsl(), "{src}");
        }
        // 説明は変えない（同じ集合）
        assert_eq!(m.kind(), base.kind(), "{src}");
    }
}

#[test]
fn rc2_complex_double_root_has_three_points() {
    let roots = [[1.0, 0.0], [-0.5, 3f64.sqrt() / 2.0], [-0.5, -(3f64.sqrt()) / 2.0]];
    let mut m = run_2d("((x+iy)^3-1)^2=0", (-2.0, 2.0));
    assert!(m.kind().contains("3 個"), "{}", m.kind());
    let pts = rc2_points(&mut m);
    for r in roots {
        assert!(pts.iter().any(|p| (p[0] as f64 - r[0]).abs() < 1e-6 && (p[1] as f64 - r[1]).abs() < 1e-6), "{r:?}: {pts:?}");
    }
    // 計算エンジンの f64 の点（画面に送る頂点は f32 なので、10⁻⁹ はここで見る）
    let Ok(graph_core::equation::Plot::Implicit { prog, .. }) = graph_core::equation::compile("((x+iy)^3-1)^2=0") else { panic!() };
    let (re, im) = (prog.part(graph_core::functions::Func::Re), prog.part(graph_core::functions::Func::Im));
    let dom = graph_core::mesh::Domain { lo: [-2.0, -2.0, -2.0], hi: [2.0, 2.0, 2.0] };
    let pts = graph_core::system::flat_points(&re, &im, dom, 96);
    assert_eq!(pts.len(), 3, "{pts:?}");
    for r in roots {
        assert!(pts.iter().any(|p| (p[0] - r[0]).abs() < 1e-9 && (p[1] - r[1]).abs() < 1e-9), "{r:?}: {pts:?}");
    }
}

#[test]
fn rc2_sphere_meets_z_squared_on_the_equator() {
    let mut m = rc2_run_3d("x^2+y^2+z^2=1, z^2=0", 2.0);
    let pts = rc2_points(&mut m);
    assert!(pts.len() >= 200, "{} 頂点: {}", pts.len(), m.kind());
    for p in &pts {
        let r = ((p[0] as f64).powi(2) + (p[1] as f64).powi(2) + (p[2] as f64).powi(2)).sqrt();
        assert!((p[2] as f64).abs() < 1e-6 && (r - 1.0).abs() < 1e-3, "{p:?}");
    }
    // 赤道を一周する（角度の 36 等分のどれにも頂点がある）
    let mut seen = [false; 36];
    for p in &pts {
        let a = (p[1] as f64).atan2(p[0] as f64).rem_euclid(std::f64::consts::TAU);
        seen[((a / std::f64::consts::TAU * 36.0) as usize).min(35)] = true;
    }
    assert!(seen.iter().all(|s| *s), "{seen:?}");
}

#[test]
fn rc2_square_factor_and_line_are_two_lines() {
    let mut m = run_2d("(x-1)^2(y-x)=0", (-2.0, 2.0));
    let pts = rc2_points(&mut m);
    let on_x1: Vec<&[f32; 3]> = pts.iter().filter(|p| (p[0] - 1.0).abs() < 1e-4).collect();
    let on_diag: Vec<&[f32; 3]> = pts.iter().filter(|p| (p[1] - p[0]).abs() < 1e-4).collect();
    assert!(pts.iter().all(|p| (p[0] - 1.0).abs() < 1e-4 || (p[1] - p[0]).abs() < 1e-4), "{}", m.kind());
    // どちらの線も表示範囲の端から端まで
    let span = |ps: &[&[f32; 3]]| ps.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min) < -1.9 && ps.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max) > 1.9;
    assert!(span(&on_x1) && span(&on_diag), "x = 1: {} 頂点、y = x: {} 頂点", on_x1.len(), on_diag.len());
    assert_eq!(m.gpu2d_glsl(), run_2d("(x-1)(y-x)=0", (-2.0, 2.0)).gpu2d_glsl());
}

// ---- RC5: 3D の連立の接する交わり・小さい円（D6）。片方が「座標 = 式」なら、代入した平面の陰関数で描く ----

/// 接する交わり $z = x^4, z = 0$・$z = x^2, z = 0$（一覧の 594）は y 軸（$x = z = 0$）の全体。2 つの面の符号が変わらず、
/// 前は 0 点だった。$z$ に代入した平面の陰関数 $x^4 = 0$（重根を外して $x = 0$）で描く
#[test]
fn rc5_touching_intersection_is_the_whole_line() {
    for src in ["z=x^4,z=0", "z=x^2,z=0", "z=0,z=x^4", "x^4=z,0=z"] {
        for (m, tol) in [(rc2_run_3d(src, 2.0), 1e-6), (run_3d(src, 2.0), 1e-6), (rc2_run_3d(src, 5.0), 1e-5)] {
            let mut m = m;
            let half = if tol > 1e-6 { 5.0 } else { 2.0 };
            let pts = rc2_points(&mut m);
            assert!(!pts.is_empty(), "{src}（±{half}）: {}", m.kind());
            for p in &pts {
                assert!((p[0] as f64).abs() < tol && (p[2] as f64).abs() < tol, "{src}（±{half}）: {p:?}");
            }
            // y の範囲の 95 % 以上を覆う（線分の y の長さの合計）
            let pos = m.positions();
            let mut covered = 0.0;
            let mut prev: Option<f64> = None;
            for q in pos.chunks_exact(3) {
                let y = q[1] as f64;
                if y.is_finite() {
                    if let Some(py) = prev {
                        covered += (y - py).abs();
                    }
                    prev = Some(y);
                } else {
                    prev = None;
                }
            }
            assert!(covered >= 0.95 * 2.0 * half, "{src}（±{half}）: y の {covered} だけ");
        }
    }
}

/// 球と $z = 0.999999$（一覧の 717。半径 0.0014 の円）は 3D の格子の 1 マスより小さく、前は 0 点だった。
/// 代入した平面の陰関数の小さい輪（か点）で、$(0, 0, 0.999999)$ から $2 \times 10^{-3}$ 以内
#[test]
fn rc5_tiny_circle_is_drawn_near_the_pole() {
    for src in ["x^2+y^2+z^2=1,z=0.999999", "z=0.999999,x^2+y^2+z^2=1", "x^2+y^2+z^2=1,z=0.9999"] {
        for mut m in [rc2_run_3d(src, 2.0), run_3d(src, 2.0)] {
            let pts = rc2_points(&mut m);
            assert!(!pts.is_empty(), "{src}: {}", m.kind());
            let c = if src.contains("0.9999,") || src.ends_with("0.9999") { 0.9999 } else { 0.999999 };
            let r = if c == 0.9999 { 0.02 } else { 2e-3 };
            for p in &pts {
                let d = ((p[0] as f64).powi(2) + (p[1] as f64).powi(2) + (p[2] as f64 - c).powi(2)).sqrt();
                assert!(d < r, "{src}: {p:?}");
            }
        }
    }
}

/// D6: 今描けている交わり（球と平面・円柱と平面・放物面と平面・x の座標の平面）は、代入した道を使わず今とビットまで同じ。
/// 「z − 0.5 = 0」と書くと代入の道に当たらない（片方が座標だけの辺でない）ので、その絵と比べる
#[test]
fn rc5_curves_that_already_draw_are_unchanged() {
    let bits = |m: &graph_core::MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    for (src, same) in [
        ("x^2+y^2+z^2=1,z=0.5", "x^2+y^2+z^2=1,z-0.5=0"),
        ("x^2+y^2=1,z=0.3", "x^2+y^2=1,z-0.3=0"),
        ("z=x^2+y^2,z=1", "z=x^2+y^2,z-1=0"),
        ("x^2+y^2+z^2=4,x=1", "x^2+y^2+z^2=4,x-1=0"),
        ("x^2+y^2+z^2=1,y=x", "x^2+y^2+z^2=1,y-x=0"),
        ("x^2+y^2+z^2=4,z=2", "x^2+y^2+z^2=4,z-2=0"),
    ] {
        for half in [2.0, 3.0] {
            let (a, b) = (rc2_run_3d(src, half), rc2_run_3d(same, half));
            assert!(!a.positions().is_empty(), "{src}");
            assert_eq!(bits(&a), bits(&b), "{src}（±{half}）の線が変わった");
            assert_eq!(a.kind(), b.kind(), "{src}");
        }
    }
}

/// 代入した座標の式が表示範囲の外へ出る所は切る（$z = x^2 + 1, y = 0$ は ±2 の箱では $\lvert x\rvert \le 1$ だけ）。
/// 縦でない座標の代入（$x = y^2, x = 0$ は z 軸）も
#[test]
fn rc5_substitution_stays_inside_the_box() {
    use graph_core::equation::{compile, Plot};
    definitions("");
    let Ok(Plot::System { subst: Some(s), .. }) = compile("z=x^2+1,y=0") else { panic!("代入の道にならない") };
    let dom = graph_core::mesh::Domain { lo: [-2.0; 3], hi: [2.0; 3] };
    let m = graph_core::system::substituted_curve(&s, dom, 256);
    let pts: Vec<&[f32]> = m.positions.chunks_exact(3).filter(|p| p[0].is_finite()).collect();
    assert!(pts.iter().all(|p| p[0].abs() <= 1.0 + 1e-4 && p[1].abs() < 1e-6 && p[2] <= 2.0 + 1e-5), "{pts:?}");
    let xs = pts.iter().map(|p| p[0]);
    assert!(xs.clone().fold(f32::INFINITY, f32::min) < -0.999 && xs.fold(f32::NEG_INFINITY, f32::max) > 0.999, "{pts:?}");
    let mut m = rc2_run_3d("x=y^2,x=0", 2.0);
    let pts = rc2_points(&mut m);
    assert!(pts.len() > 20 && pts.iter().all(|p| (p[0] as f64).abs() < 1e-6 && (p[1] as f64).abs() < 1e-6), "{pts:?}");
}
