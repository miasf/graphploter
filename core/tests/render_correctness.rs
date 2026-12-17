//! 文書 22（`docs/plan-render-correctness.md`）のテスト。ステップ RCn のテストは `rcn_` で始める。
//!
//! RC1: 無限積が 0 に発散するとき、値の注・点ごとの積の注に理由の一言（利用者が決めた文）が入る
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
