//! 文書 22（`docs/plan-render-correctness.md`）のテスト。ステップ RCn のテストは `rcn_` で始める。
//!
//! RC1: 無限積が 0 に発散するとき、値の注・点ごとの積の注に理由の一言（利用者が決めた文）が入る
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
