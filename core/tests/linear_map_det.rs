//! 線形写像の行の行列式（文書 14 `docs/plan-linear-maps.md` の LX2）の物差し: 向きの分かる図形（F の字）と、
//! 止まった文の「裏返す」。動く 1 行（今の s の det K(s)）・潰れる所の文・裏返りの色は画面（`web/src/lib/linearText.test.ts`）。
//! （`core/tests/linear_map.rs` と別のファイルにしたのは、LX4・LX7 と並べて作業するとき、同じファイルの末尾がぶつからないように）

use graph_core::linear_map::{analyze, from_expr, texts};
use graph_core::parser::parse;
use graph_core::eval::Params;

/// 2D 表示・表示範囲 [−3, 3]² で線形写像の行を描く（定義の行 defs）
fn draw(src: &str, defs: &str) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    graph_core::linear_style(1.0, false);
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 部品（役, 形, 点）
fn drawn_parts(m: &mut graph_core::MeshResult) -> Vec<(u32, u32, Vec<[f64; 3]>)> {
    let index = m.linear_part_index();
    let pts = m.take_linear_points();
    index
        .chunks_exact(5)
        .map(|p| {
            let (start, n) = (p[3] as usize, p[4] as usize);
            (p[0], p[1], (start..start + n).map(|k| [pts[3 * k] as f64, pts[3 * k + 1] as f64, pts[3 * k + 2] as f64]).collect())
        })
        .collect()
}

fn apply(k: &[f64], q: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| k[i * 3 + j] * q[j]).sum())
}

/// 役 Mark（F の字）・形 Strip
const MARK: u32 = 7;
const STRIP: u32 = 1;

/// F の字の向き: 縦の棒（下 → 上）から上の横の棒（左 → 右）へ回る向きの外積の z（元の字では負 = 右回り）
fn mark_turn(f: &[[f64; 3]]) -> f64 {
    let up = [f[1][0] - f[0][0], f[1][1] - f[0][1]];
    let bar = [f[2][0] - f[1][0], f[2][1] - f[1][1]];
    up[0] * bar[1] - up[1] * bar[0]
}

#[test]
fn mark_is_inside_the_square_and_mirrors() {
    let mut m = draw("@linear(⟦0,1;1,0⟧)", "");
    let keys = m.linear_keys();
    let parts = drawn_parts(&mut m);
    let marks: Vec<_> = parts.iter().filter(|p| p.0 == MARK).collect();
    assert_eq!(marks.len(), 1, "F の字は部品 1 つ");
    let f = &marks[0].2;
    assert_eq!(marks[0].1, STRIP);
    // 縦の棒と上の横の棒（3 点）、切れ目、中の横の棒（2 点）
    assert_eq!(f.len(), 6);
    assert!(f[3].iter().all(|v| v.is_nan()), "棒の間は NaN で切る");
    for p in f.iter().filter(|p| p[0].is_finite()) {
        assert!((0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1]) && p[2] == 0.0, "単位正方形の中: {p:?}");
    }
    // 左右対称でない（鏡に映すと回る向きが逆になる）
    let before = mark_turn(f);
    assert!(before < 0.0, "元の F は右回り: {before}");
    let k = &keys[2..11];
    let moved: Vec<[f64; 3]> = f.iter().map(|q| apply(k, q)).collect();
    assert!(mark_turn(&moved) > 0.0, "鏡映で鏡文字（左回り）");
    // det > 0 の行列では向きが変わらない
    let mut m = draw("@linear(⟦2,1;1,2⟧)", "");
    let keys = m.linear_keys();
    let parts = drawn_parts(&mut m);
    let f = &parts.iter().find(|p| p.0 == MARK).unwrap().2;
    let moved: Vec<[f64; 3]> = f.iter().map(|q| apply(&keys[2..11], q)).collect();
    assert!(mark_turn(&moved) < 0.0);
    // 部品の点の合計は今までどおり 2,000 以下
    let total: usize = parts.iter().map(|p| p.2.len()).sum();
    assert!(total <= 2000, "点の合計 {total}");
}

/// 止まった文の「行列式と階数」
fn det_rank(src: &str) -> String {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
    texts(&map, &analyze(&map.factors[0])).det_rank
}

#[test]
fn flip_note_when_det_is_negative() {
    const FLIP: &str = "裏返す（裏返る前に 1 度潰れる）";
    // 負と言い切れる行列式（正確な値）
    assert_eq!(det_rank("⟦0,1;1,0⟧"), format!("det A = −1 · {FLIP} · 階数 2（単射・全射。逆行列がある）"));
    assert_eq!(det_rank("⟦1,0;0,-2⟧"), format!("det A = −2 · {FLIP} · 階数 2（単射・全射。逆行列がある）"));
    // 成分が有限桁でない（行列式は浮動小数）けれど、丸め誤差より十分に負
    let t = det_rank("⟦cos(1),sin(1);sin(1),-cos(1)⟧");
    assert!(t.starts_with("det A = −1 · ") && t.contains(FLIP), "{t}");
    // 正・0・0 かどうか確かめられない行列式には付けない（回転・−I・潰す行列）
    for src in ["⟦2,1;1,2⟧", "⟦0,-1;1,0⟧", "⟦-1,0;0,-1⟧", "⟦1,2;2,4⟧", "⟦0,0;0,0⟧", "⟦sqrt(2),2;1,sqrt(2)⟧"] {
        let t = det_rank(src);
        assert!(!t.contains("裏返"), "{src}: {t}");
    }
    // 行列の名前は今までどおり読める（画面の linearLabel は「det 名前 =」まで）
    let m = draw("@linear(B)", "B=⟦0,1;1,0⟧");
    let lines: Vec<String> = m.linear_texts().split('\n').map(String::from).collect();
    assert!(lines[1].starts_with("det B = −1 · 裏返す"), "{}", lines[1]);
    // まっすぐの道で潰れる s（画面の印と文の元）
    assert_eq!(m.linear_collapse(), vec![0.5]);
}
