//! 成分をちょうどの数のまま渡したときの答えの文（行からの読みは `core/tests/tensor_ranks.rs`）

use fieldnum::tensor_ranks::{sum_of, Over};

use super::answers::*;
use super::surds::{sign, Surds};
use super::{pictures, Given};
use crate::exact::num::Rat;
use crate::exact::radical_field::Rad;

fn n(k: i64) -> Rad {
    Rad::rational(Rat::from(k))
}

fn given(shape: &[usize], v: &[i64]) -> Given {
    Given { name: "T".into(), shape: shape.to_vec(), items: v.iter().map(|k| n(*k)).collect() }
}

fn times(t: &Given, c: &Rad) -> Given {
    Given { items: t.items.iter().map(|x| x.mul(c)).collect(), ..t.clone() }
}

const CUBE: [usize; 3] = [2, 2, 2];
const W: [i64; 8] = [0, 1, 1, 0, 1, 0, 0, 0];
const TURN: [i64; 8] = [1, 0, 0, 1, 0, -1, 1, 0];

#[test]
fn signs_of_surds_are_certain() {
    let r = |k: i64| n(k).sqrt().unwrap();
    assert_eq!(sign(&r(2).add(&r(3)).add(&n(-3))), Some(1)); // 3.146… − 3
    assert_eq!(sign(&n(99).add(&r(9801).scale(&-Rat::ONE))), Some(0));
    // √(10^20 + 1) − 10^10 ≈ 5·10^-11
    let big = Rad::rational(Rat::from(10_000_000_000i64)).mul(&n(10_000_000_000));
    let near = big.add(&n(1)).sqrt().unwrap().add(&n(-10_000_000_000));
    assert_eq!(sign(&near), Some(1));
    assert_eq!(sign(&Rad::i()), None);
}

#[test]
fn the_table_of_ranks() {
    let kind = |v: &[i64; 8], o: Over| rank(&given(&CUBE, v), o, None).unwrap().kind;
    assert_eq!(kind(&[1, 0, 0, 0, 0, 0, 0, 1], Over::Real), "実数の上の CP 階数 2。複素数の上では 2");
    assert_eq!(kind(&TURN, Over::Real), "実数の上の CP 階数 3。複素数の上では 2");
    assert_eq!(kind(&TURN, Over::Complex), "複素数の上の CP 階数 2。実数の上では 3");
    assert_eq!(kind(&W, Over::Complex), "複素数の上の CP 階数 3。実数の上では 3");
    assert_eq!(kind(&[2, 0, 0, 0, 0, 0, 0, 0], Over::Real), "実数の上の CP 階数 1。複素数の上では 1");
    assert_eq!(kind(&[0; 8], Over::Real), "実数の上の CP 階数 0。複素数の上では 0");
}

#[test]
fn reasons_and_witnesses() {
    let a = rank(&given(&CUBE, &TURN), Over::Complex, None).unwrap();
    assert!(a.notes[0].contains("det(uA + vB) = u² + v²"), "{a:?}");
    // 複素数の 2 項の分解には i が出る
    assert!(a.notes[1].starts_with("2 項の分解") && a.notes[1].contains('i'), "{a:?}");
    let a = rank(&given(&CUBE, &W), Over::Real, None).unwrap();
    assert!(a.notes[0].contains("判別式が 0") && a.notes[1].starts_with("3 項の分解"), "{a:?}");
    // 注の行の数は、階数が変わっても同じ
    for v in [[0; 8], W, TURN, [1, 0, 0, 0, 0, 0, 0, 1], [1, 0, 0, 0, 0, 0, 0, 0]] {
        assert_eq!(rank(&given(&CUBE, &v), Over::Real, None).unwrap().notes.len(), 2);
        assert_eq!(border_rank(&given(&CUBE, &v), Over::Real, None).unwrap().notes.len(), 2);
    }
}

#[test]
fn surds_do_not_disturb_the_rank() {
    // (e111 + e222)/√2 と W/√3
    let ghz = times(&given(&CUBE, &[1, 0, 0, 0, 0, 0, 0, 1]), &n(2).sqrt().unwrap().inverse().unwrap());
    assert_eq!(bounds(&ghz, Over::Real, None).unwrap().exact(), Some(2));
    assert_eq!(determinant(&ghz).unwrap().0.shown(), "1/4");
    assert_eq!(singular_text(&ghz).unwrap().0, "T_(1): (1/2)√2（2 重） ／ T_(2): (1/2)√2（2 重） ／ T_(3): (1/2)√2（2 重）");
    let w = times(&given(&CUBE, &W), &n(3).sqrt().unwrap().inverse().unwrap());
    assert_eq!(bounds(&w, Over::Real, None).unwrap().exact(), Some(3));
    // 固有値は 2/3 と 1/3
    assert_eq!(singular_text(&w).unwrap().0, "T_(1): (1/3)√6, (1/3)√3 ／ T_(2): (1/3)√6, (1/3)√3 ／ T_(3): (1/3)√6, (1/3)√3");
    // 虚数の倍率: 複素数の上の階数は同じで、実数の上は聞けない
    let turned = times(&given(&CUBE, &TURN), &Rad::i());
    assert_eq!(bounds(&turned, Over::Complex, None).unwrap().exact(), Some(2));
    assert!(bounds(&turned, Over::Real, None).unwrap_err().contains("実数でない"));
}

#[test]
fn border_rank_needs_both_sides() {
    let a = border_rank(&given(&CUBE, &W), Over::Real, None).unwrap();
    assert_eq!(a.kind, "実数の上の境界階数 2（CP 階数は 3）");
    assert!(a.notes[1].contains("(1/h)((a+ha′)⊗(b+hb′)⊗(c+hc′) − a⊗b⊗c)"));
    // 判別式が負: 階数 3 で、2 項の列は作れない（下界 2 だけ）
    assert_eq!(border_rank(&given(&CUBE, &TURN), Over::Real, None).unwrap().kind, "実数の上の境界階数 3（CP 階数は 3）");
    assert_eq!(border_rank(&given(&CUBE, &TURN), Over::Complex, None).unwrap().kind, "複素数の上の境界階数 2（CP 階数は 2）");
    let s = pictures::approach(&given(&CUBE, &W), Over::Real, None).unwrap();
    let [error, size] = &s.graphs[0].series[..] else { panic!() };
    // h が 1/10 になると、誤差は約 1/10、項の長さは 10 倍
    assert!((error.ys[16] / error.ys[8] - 0.1).abs() < 0.02 && (size.ys[16] / size.ys[8] - 10.0).abs() < 1e-9);
}

#[test]
fn unfoldings_say_their_order() {
    let t = given(&[2, 2, 3], &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let (m, note) = unfolding(&t, 1).unwrap();
    assert_eq!(m, "⟦1,(2),(3),(4),(5),(6);(7),(8),(9),(10),(11),(12)⟧");
    assert!(note.contains("(1, 1), (1, 2), (1, 3), (2, 1), …, (2, 3) の順"), "{note}");
    let (m, _) = unfolding(&t, 3).unwrap();
    assert_eq!(m, "⟦1,(4),(7),(10);(2),(5),(8),(11);(3),(6),(9),(12)⟧");
    assert!(unfolding(&t, 4).unwrap_err().contains("軸は 3 本"));
}

#[test]
fn a_written_sum_is_checked_entry_by_entry() {
    let v = |a: &[i64]| a.iter().map(|k| n(*k)).collect::<Vec<_>>();
    let terms = [vec![v(&[1, 0]), v(&[1, 1]), v(&[1, 0])], vec![v(&[0, 1]), v(&[1, 0]), v(&[1, 2])]];
    let right = Given { name: String::new(), shape: CUBE.to_vec(), items: sum_of(&Surds::default(), &CUBE, &terms) };
    let t = given(&CUBE, &[1, 0, 1, 0, 1, 2, 0, 0]);
    let a = written(&t, &right, 2).unwrap();
    assert!(a.kind.starts_with("成り立つ（真）") && a.notes[0].contains("ちょうど 2"), "{a:?}");
    let a = written(&given(&CUBE, &[1, 0, 1, 0, 1, 2, 0, 1]), &right, 2).unwrap();
    assert_eq!(a.kind, "成り立たない（偽）。成分 (2, 2, 2) が、左 1・右 0");
}

#[test]
fn symmetric_and_alternating() {
    let a = symmetry(&given(&CUBE, &[1, 2, 2, 0, 2, 0, 0, -1])).unwrap();
    assert!(a.kind.starts_with("対称テンソル") && a.notes[0].ends_with("x³ + 6x²y − y³"), "{a:?}");
    assert!(symmetry(&given(&CUBE, &[0, 1, 0, 0, 0, 0, 0, 0])).unwrap().kind.contains("成分 (1, 1, 2) が 1、(1, 2, 1) が 0"));
    let a = symmetry(&given(&[4, 4], &[0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 0, 1, 0, 0, -1, 0])).unwrap();
    assert!(a.notes[0].contains("p12p34 − p13p24 + p14p23 が 1"), "{a:?}");
    let a = symmetry(&given(&[4, 4], &[0, 1, 2, 0, -1, 0, 0, 0, -2, 0, 0, 0, 0, 0, 0, 0])).unwrap();
    assert!(a.notes[0].contains("u∧v"), "{a:?}");
}

#[test]
fn pictures_say_approximate() {
    let t = given(&CUBE, &[3, 0, 0, 0, 0, 0, 0, 1]);
    let s = pictures::nearer(&t, &[1, 1, 1]).unwrap();
    // 3e111 + e222 のいちばん近い階数 1 は 3e111、残差 1（下界に届く）
    assert!(s.kind.contains("残差 約 1（") && s.notes[0].contains("いちばん近い") && !s.notes[0].contains("言い切れません"), "{s:?}");
    // W の階数 1 の近似は、下界（1）に届かない: 残差 √(3 − 4/3) ≈ 1.291
    let s = pictures::nearer(&given(&CUBE, &W), &[1, 1, 1]).unwrap();
    assert!(s.kind.contains("残差 約 1.291（") && s.notes[0].contains("言い切れません"), "{} {:?}", s.kind, s.notes);
    let s = pictures::train(&given(&[2, 2, 2, 2], &[1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])).unwrap();
    assert!(s.kind.ends_with("(2, 4, 2)") || s.kind.ends_with("(2, 1, 2)"), "{}", s.kind);
    let s = pictures::search(&given(&CUBE, &W), 2).unwrap();
    assert!(!s.kind.contains("候補") && s.notes[0].contains("ちょうど 3") && s.notes[0].contains("証明ではありません"), "{} {:?}", s.kind, s.notes);
    let s = pictures::hosvd(&t).unwrap();
    assert!(s.kind.contains("T_(1): 3, 1") && s.notes[1].contains("10⁻¹²"), "{} {:?}", s.kind, s.notes);
}
