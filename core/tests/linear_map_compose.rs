//! 線形写像の行の合成と逆行列（文書 14 `docs/plan-linear-maps.md` の LX7）の物差し:
//! 積・べきを因子に分け、右の因子から 1 段ずつ写す（鍵 $K_j = M_j \cdots M_1$）。
//! （`core/tests/linear_map.rs` と別のファイルにしたのは、LX4・LX9 と並べて作業するとき、同じファイルの末尾がぶつからないように）

use graph_core::eval::Params;
use graph_core::linear_map::{from_expr, key_at, MAX_STAGES};
use graph_core::parser::parse;

/// 2D 表示・表示範囲 [−3, 3]² で線形写像の行を描く（定義の行 defs、「順に写す」staged）
fn draw(src: &str, defs: &str, staged: bool) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    graph_core::linear_style(1.0, staged);
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}（{defs}）"))
}

/// 鍵の並び [n, k, K_1 …] を鍵の配列に
fn keys_of(m: &graph_core::MeshResult) -> Vec<[f64; 9]> {
    let raw = m.linear_keys();
    assert!(raw.len() >= 2, "鍵が無い: {}", m.kind());
    let k = raw[1] as usize;
    assert_eq!(raw.len(), 2 + 9 * k);
    (0..k).map(|j| std::array::from_fn(|i| raw[2 + 9 * j + i])).collect()
}

/// 2×2 の行列 → 鍵（右下は 1）
fn key2(a: [f64; 4]) -> [f64; 9] {
    [a[0], a[1], 0.0, a[2], a[3], 0.0, 0.0, 0.0, 1.0]
}

fn close(a: &[f64; 9], b: &[f64; 9], tol: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

/// せん断 A と 90° の回転 B
const AB: &str = "A=⟦1,1;0,1⟧\nB=⟦0,-1;1,0⟧";

#[test]
fn product_is_staged_from_the_right() {
    for src in ["@linear(A B)", "@linear(AB)", "@linear(A*B)"] {
        let m = draw(src, AB, true);
        let k = keys_of(&m);
        assert_eq!(k.len(), 2, "{src}");
        assert_eq!(k[0], key2([0.0, -1.0, 1.0, 0.0]), "{src}: K_1 = B");
        assert_eq!(k[1], key2([1.0, -1.0, 1.0, 0.0]), "{src}: K_2 = AB");
        assert_eq!(m.linear_stages(), "B\nA", "{src}: 写す順の名前");
        // s = 1.5 は K_1 と K_2 の平均（まっすぐの道）
        let mid = key_at(&k, 1.5);
        let want: [f64; 9] = std::array::from_fn(|i| 0.5 * (k[0][i] + k[1][i]));
        assert!(close(&mid, &want, 1e-15), "{mid:?}");
        assert_eq!(key_at(&k, 1.0), k[0]);
        assert_eq!(key_at(&k, 2.0), k[1]);
    }
    let ba = keys_of(&draw("@linear(B A)", AB, true));
    assert_eq!(ba[0], key2([1.0, 1.0, 0.0, 1.0]));
    assert_eq!(ba[1], key2([0.0, -1.0, 1.0, 1.0]), "BA は AB と違う");
}

#[test]
fn inverse_goes_back() {
    let defs = "A=⟦0.3,1.7;-2.2,0.9⟧";
    let m = draw("@linear(A^(-1) A)", defs, true);
    let k = keys_of(&m);
    assert_eq!(k.len(), 2);
    assert_eq!(k[0], key2([0.3, 1.7, -2.2, 0.9]), "K_1 = A");
    let id = key2([1.0, 0.0, 0.0, 1.0]);
    assert!(close(&k[1], &id, 1e-12), "K_2 = I: {:?}", k[1]);
    assert_eq!(m.linear_stages(), "A\nA⁻¹");
    let det = m.linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A⁻¹A) = det A⁻¹ · det A = "), "{det}");
    // 潰す行列には逆行列が無い（今の A^{-1} の誤り + 潰れた向きは戻せない）
    let params = Params::new();
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse("A=⟦1,2;2,4⟧", &params));
    let err = from_expr(&parse("A^(-1) A").unwrap(), &params, true).unwrap_err();
    assert!(err.contains("逆行列はありません") && err.contains("核の向きの情報は復元できません"), "{err}");
    let r = std::panic::catch_unwind(|| draw("@linear(A^(-1) A)", "A=⟦1,2;2,4⟧", true));
    assert!(r.is_err(), "誤りの行になる");
}

#[test]
fn powers_and_unsplit_forms() {
    let defs = "A=⟦1,1;1,0⟧\nB=⟦2,0;0,3⟧";
    let k = keys_of(&draw("@linear(A^3)", defs, true));
    assert_eq!(k, vec![key2([1.0, 1.0, 1.0, 0.0]), key2([2.0, 1.0, 1.0, 1.0]), key2([3.0, 2.0, 2.0, 1.0])], "A, A², A³");
    // 分けないもの: 7 乗・括弧でくくった積・数の因子だけ・「順に写す」を外した積
    for (src, staged, want) in [
        ("@linear(A^7)", true, key2([21.0, 13.0, 13.0, 8.0])),
        ("@linear((A B))", true, key2([2.0, 3.0, 2.0, 0.0])),
        ("@linear(2A)", true, key2([2.0, 2.0, 2.0, 0.0])),
        ("@linear(A B)", false, key2([2.0, 3.0, 2.0, 0.0])),
    ] {
        let m = draw(src, defs, staged);
        assert_eq!(keys_of(&m), vec![want], "{src}（staged {staged}）");
    }
    // 「順に写す」を外していても、分けられる式なら因子の名前は返す（画面が ⚙ のチェックを出す）
    assert_eq!(draw("@linear(A B)", defs, false).linear_stages(), "B\nA");
    assert_eq!(draw("@linear((A B))", defs, true).linear_stages(), "");
    assert_eq!(draw("@linear(2A)", defs, true).linear_stages(), "");
    // 左が括弧でくくった積: (A B) C は C、次に AB の 2 段
    let m = draw("@linear((A B) A)", defs, true);
    let k = keys_of(&m);
    assert_eq!(k.len(), 2);
    assert_eq!(k[0], key2([1.0, 1.0, 1.0, 0.0]));
    assert_eq!(k[1], key2([5.0, 2.0, 2.0, 2.0]), "AB A");
    assert_eq!(m.linear_stages(), "A\nAB");
    // 右が括弧でくくった積: A (B A) は BA、次に A
    let k = keys_of(&draw("@linear(A (B A))", defs, true));
    assert_eq!(k[0], key2([2.0, 2.0, 3.0, 0.0]));
    // 数の因子はすぐ右の行列に掛ける: 2 A B は B、次に 2A
    let m = draw("@linear(2 A B)", defs, true);
    let k = keys_of(&m);
    assert_eq!(k[0], key2([2.0, 0.0, 0.0, 3.0]));
    assert_eq!(k[1], key2([4.0, 6.0, 4.0, 0.0]));
    assert_eq!(m.linear_stages(), "B\n2A");
    // 行列を直に書いた因子は書いた順の番号
    let m = draw("@linear(⟦1,1;0,1⟧⟦0,-1;1,0⟧)", "", true);
    assert_eq!(m.linear_stages(), "M2\nM1");
    assert_eq!(keys_of(&m)[1], key2([1.0, -1.0, 1.0, 0.0]));
}

#[test]
fn too_many_stages_are_merged() {
    let defs = "A=⟦1,1;0,1⟧\nB=⟦0,-1;1,0⟧";
    let src = "@linear(A B A B A B A)";
    let mut m = draw(src, defs, true);
    assert_eq!(keys_of(&m).len(), 1, "7 段は 1 段にまとめる（上限 {MAX_STAGES}）");
    let texts = m.linear_texts();
    assert!(texts.contains("段が多いので、まとめて写します（7 段）"), "{texts}");
    let _ = m.take_linear_points();
    // 「順に写す」を外したときは言わない
    let m = draw(src, defs, false);
    assert!(!m.linear_texts().contains("段が多い"), "{}", m.linear_texts());
    assert_eq!(m.linear_stages(), "");
    // 6 段までは分ける
    assert_eq!(keys_of(&draw("@linear(A B A B A B)", defs, true)).len(), 6);
}

#[test]
fn collapse_across_stages() {
    // B: 鏡映（固有値 ±1 → s = 0.5）、A: diag(1, −2)（→ 1 + 1/3）
    let m = draw("@linear(A B)", "A=⟦1,0;0,-2⟧\nB=⟦0,1;1,0⟧", true);
    let c = m.linear_collapse();
    assert_eq!(c.len(), 2, "{c:?}");
    assert!((c[0] - 0.5).abs() <= 1e-12 && (c[1] - (1.0 + 1.0 / 3.0)).abs() <= 1e-12, "{c:?}");
    // 1 段にまとめると、全部掛けた行列 AB = ⟦0,1;−2,0⟧（固有値 ±√2 i）なので潰れない
    assert!(draw("@linear(A B)", "A=⟦1,0;0,-2⟧\nB=⟦0,1;1,0⟧", false).linear_collapse().is_empty());
}

#[test]
fn staged_texts_and_parts() {
    let defs = "A=⟦2,0;0,1⟧\nB=⟦1,1;0,3⟧";
    let mut m = draw("@linear(A B)", defs, true);
    let texts: Vec<String> = m.linear_texts().split('\n').map(str::to_string).collect();
    assert!(texts[1].starts_with("det(AB) = det A · det B = 2 × 3 = 6 · 階数 2"), "{texts:?}");
    assert!(texts[2].is_empty() && texts[3].is_empty(), "固有値・特異値の文は段が 1 つのときだけ: {texts:?}");
    // 固有ベクトル（8）・特異値の軸（9）・核（10）・像（11）の部品も出さない
    let roles: Vec<u32> = m.linear_part_index().chunks_exact(5).map(|p| p[0]).collect();
    assert!(roles.iter().all(|r| !(8..=11).contains(r)), "{roles:?}");
    let _ = m.take_linear_points();
    // 負の行列式は括弧でくくる
    let m = draw("@linear(A B)", "A=⟦0,1;1,0⟧\nB=⟦2,0;0,1⟧", true);
    let det = m.linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(AB) = det A · det B = (−1) × 2 = −2"), "{det}");
    // LX2 の「裏返す（裏返る前に 1 度潰れる）」は段に分けている間は出さない（全部掛けた行列をまっすぐ写す道の話で、因子ごとの潰れる所と食い違う。
    // 2026-12-15 の区切りの直し）
    assert!(det.starts_with("det(AB) = det A · det B = (−1) × 2 = −2 · 階数 2"), "{det}");
    assert!(!det.contains("裏返す"), "{det}");
    // 「順に写す」を外すと全部掛けた行列 1 つの文なので出る
    let one = draw("@linear(A B)", "A=⟦0,1;1,0⟧\nB=⟦2,0;0,1⟧", false);
    let det = one.linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(AB) = −2 · 裏返す（裏返る前に 1 度潰れる） · 階数 2"), "{det}");
    // 1 段（「順に写す」を外す）は今のまま: 固有ベクトルの部品があり、行列式は 1 つの行列の文
    let mut m = draw("@linear(A B)", defs, false);
    let det = m.linear_texts().split('\n').nth(1).unwrap().to_string();
    // 段に分けたときと同じく「det(AB)」（括弧に空白を入れない。2026-12-15 の区切りの直し）
    assert!(det.starts_with("det(AB) = 6"), "{det}");
    let roles: Vec<u32> = m.linear_part_index().chunks_exact(5).map(|p| p[0]).collect();
    assert!(roles.contains(&8), "{roles:?}");
    let _ = m.take_linear_points();
}

#[test]
fn turns_are_per_stage() {
    // LX9 の回転として動かす道は因子ごと: AB（B = 90° の回転、A = せん断）は 1 段目だけ自動で回転として、2 段目（固有値が正）はまっすぐ
    let t = draw("@linear(A B)", AB, true).linear_turns();
    assert_eq!(t.len(), 30, "段ごとに 15 個: {t:?}");
    assert_eq!(&t[..2], &[1.0, 1.0], "B: 回転として（自動）");
    assert!((t[2] - std::f64::consts::FRAC_PI_2).abs() <= 1e-12, "{t:?}");
    assert_eq!(&t[15..17], &[1.0, 0.0], "A: 極分解はあるが、自動ではまっすぐ");
    // 鏡映の段はすべて 0（回転として選べない）。もう一方の段は残る
    let t = draw("@linear(A B)", "A=⟦0,-1;1,0⟧\nB=⟦0,1;1,0⟧", true).linear_turns();
    assert_eq!(t.len(), 30);
    assert_eq!(&t[..15], &[0.0; 15], "B（鏡映）: {t:?}");
    assert_eq!(&t[15..17], &[1.0, 1.0], "A（回転）");
    // 「順に写す」を外すと、全部掛けた行列 1 つの数
    assert_eq!(draw("@linear(A B)", AB, false).linear_turns().len(), 15);
}

#[test]
fn rank_drop_in_a_product() {
    // 潰す因子を含む積: 段に分けると核と像の部品は出さない（全部掛けた行列のもの）。外すと出る（LX4）
    let defs = "A=⟦1,2;2,4⟧\nB=⟦0,-1;1,0⟧";
    let mut m = draw("@linear(A B)", defs, true);
    assert_eq!(keys_of(&m).len(), 2);
    let roles: Vec<u32> = m.linear_part_index().chunks_exact(5).map(|p| p[0]).collect();
    assert!(roles.iter().all(|r| !(10..=11).contains(r)), "{roles:?}");
    let det = m.linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(AB) = det A · det B = 0 × 1 = 0"), "{det}");
    let _ = m.take_linear_points();
    let mut m = draw("@linear(A B)", defs, false);
    let roles: Vec<u32> = m.linear_part_index().chunks_exact(5).map(|p| p[0]).collect();
    assert!(roles.contains(&10) && roles.contains(&11), "{roles:?}");
    let _ = m.take_linear_points();
}

#[test]
fn kind_name_uses_superscripts() {
    // 行の種類の名前（説明の頭）の行列の名前は、因子の名前と同じ上付き（`(A^−1A)` → `A⁻¹A`）
    let m = draw("@linear(A^(-1)A)", "A=⟦1,1;0,1⟧", true);
    assert_eq!(m.kind(), "線形写像 x ↦ A⁻¹A x（2×2）");
    let m = draw("@linear(A^(-1))", "A=⟦1,1;0,1⟧", true);
    assert_eq!(m.kind(), "線形写像 x ↦ A⁻¹ x（2×2）");
    let m = draw("@linear(A^(2) B)", AB, true);
    assert_eq!(m.kind(), "線形写像 x ↦ A²B x（2×2）");
}

/// 区切りの直し（2026-12-15）: 段に分けたべきの文に「裏返す」を出さない・1 段の積の名前も上付きで「det(A⁻¹A)」・「Im(AB)」
#[test]
fn milestone_wording() {
    // A⁵（A = (1 1; 1 0)、det A = −1）: 段に分けると因子ごとに潰れる（5 回）。止まった文は「裏返す」を出さない
    let defs = "A=⟦1,1;1,0⟧";
    let m = draw("@linear(A^5)", defs, true);
    assert_eq!(m.linear_collapse().len(), 5, "{:?}", m.linear_collapse());
    let det = m.linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A⁵) = det A · det A · det A · det A · det A = (−1) × (−1) × (−1) × (−1) × (−1) = −1 · 階数 2"), "{det}");
    assert!(!det.contains("裏返す"), "{det}");
    // 「順に写す」を外す（まとめた A⁵ をまっすぐ写す）と出る
    let det = draw("@linear(A^5)", defs, false).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A⁵) = −1 · 裏返す（裏返る前に 1 度潰れる） · 階数 2"), "{det}");
    // A⁻¹A の 1 段の文も、段に分けたときと同じ上付きの名前
    let det = draw("@linear(A^(-1)A)", "A=⟦2,1;1,1⟧", false).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A⁻¹A) = 1 · 階数 2"), "{det}");
    let det = draw("@linear(A^(-1)A)", "A=⟦2,1;1,1⟧", true).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A⁻¹A) = det A⁻¹ · det A = 1 × 1 = 1"), "{det}");
    // 1 つの名前は今までどおり「det A」
    let det = draw("@linear(A)", defs, true).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det A = −1"), "{det}");
    // 階数の文の Im・ker も同じ書き方
    let det = draw("@linear(A B)", "A=⟦1,2;2,4⟧\nB=⟦0,-1;1,0⟧", false).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.contains("Im(AB) = span{") && det.contains("ker(AB) = span{"), "{det}");
    let det = draw("@linear(A^2)", "A=⟦1,2;2,4⟧", false).linear_texts().split('\n').nth(1).unwrap().to_string();
    assert!(det.starts_with("det(A²) = 0") && det.contains("Im(A²) = span{"), "{det}");
}
