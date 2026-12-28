//! 0・1 の関数の 4 つの展開（1 つの変数で割る・⊕ の多項式・実数の多項式・±1 の波）。答えは手で計算したもの。
//! 同じことを、短い書き方・教科書の定義の式のまま・名前や次元を変えた例の 3 通りで見る。計算の芯の全部の表の確かめは `fieldnum::truth_forms`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Scene};
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{lines:?}: {k}");
}

/// 2・3・4 変数の全部の組で
fn every(n: usize, body: &str) -> String {
    let names = ["x", "y", "z", "w"];
    names[..n].iter().map(|v| format!("@forall({v}∈⦃0,1⦄) ")).collect::<String>() + body
}

const OR: &str = "f(x,y)=x∨y";
const MAJ: &str = "f(x,y,z)=(x∧y)∨(y∧z)∨(z∧x)";
const PARITY: &str = "f(x,y,z)=x⊕y⊕z";
const IMPLIES: &str = "f(x,y)=x⇒y";
const HOLES: &str = "f(x,y)= @cases(1, x+y=2; 0, x+y=0)";

// ---------------------------------------------------------------------------
// 定義の式のままの行（真と、少し変えて偽になる行）
// ---------------------------------------------------------------------------

/// 1 つの変数で 2 つに割る。割る変数・関数の名前・変数の数を変えて
#[test]
fn split_by_one_variable() {
    judged(true, &[OR, &every(2, "f(x,y)=(¬x∧f(0,y))∨(x∧f(1,y))")]);
    judged(false, &[OR, &every(2, "f(x,y)=(¬x∧f(1,y))∨(x∧f(0,y))")]);
    judged(true, &[IMPLIES, &every(2, "f(x,y)=(¬y∧f(x,0))∨(y∧f(x,1))")]);
    judged(true, &[MAJ, &every(3, "f(x,y,z)=(¬x∧y∧z)∨(x∧(y∨z))")]);
    judged(false, &[MAJ, &every(3, "f(x,y,z)=(¬x∧(y∨z))∨(x∧y∧z)")]);
    judged(true, &["h(p,q)=p∧¬q", "@forall(p∈⦃0,1⦄) @forall(q∈⦃0,1⦄) h(p,q)=(¬q∧h(p,0))∨(q∧h(p,1))"]);
    judged(true, &["g(x,y,z,w)=(x∧y)⊕(z∧w)", &every(4, "g(x,y,z,w)=(¬z∧g(x,y,0,w))∨(z∧g(x,y,1,w))")]);
    judged(false, &["g(x,y,z,w)=(x∧y)⊕(z∧w)", &every(4, "g(x,y,z,w)=(¬z∧g(x,y,0,w))∨(z∧g(x,y,0,w))")]);
}

/// ⊕ の多項式と、微分を使った 2 つの形
#[test]
fn exclusive_or_polynomials() {
    judged(true, &[OR, &every(2, "f(x,y)=x⊕y⊕(x∧y)")]);
    judged(false, &[OR, &every(2, "f(x,y)=x⊕y")]);
    judged(true, &[MAJ, &every(3, "f(x,y,z)=(x∧y)⊕(x∧z)⊕(y∧z)")]);
    judged(false, &[MAJ, &every(3, "f(x,y,z)=(x∧y)⊕(x∧z)⊕(y∧z)⊕(x∧y∧z)")]);
    judged(true, &[IMPLIES, &every(2, "f(x,y)=1⊕x⊕(x∧y)")]);
    judged(true, &[OR, &every(2, "f(x,y)=f(0,y)⊕(x∧(f(0,y)⊕f(1,y)))")]);
    judged(true, &[OR, &every(2, "f(x,y)=f(1,y)⊕(¬x∧(f(0,y)⊕f(1,y)))")]);
    judged(false, &[OR, &every(2, "f(x,y)=f(1,y)⊕(x∧(f(0,y)⊕f(1,y)))")]);
    judged(true, &[MAJ, &every(3, "f(x,y,z)=f(x,0,z)⊕(y∧(f(x,0,z)⊕f(x,1,z)))")]);
}

/// 0・1 の頂点で一致する実数の多項式
#[test]
fn real_polynomials() {
    judged(true, &[OR, &every(2, "f(x,y)=x+y-x*y")]);
    judged(false, &[OR, &every(2, "f(x,y)=x+y-2x*y")]);
    judged(true, &[PARITY, &every(3, "f(x,y,z)=x+y+z-2x*y-2x*z-2y*z+4x*y*z")]);
    judged(false, &[PARITY, &every(3, "f(x,y,z)=x+y+z-2x*y-2x*z-2y*z+x*y*z")]);
    judged(true, &[MAJ, &every(3, "f(x,y,z)=x*y+x*z+y*z-2x*y*z")]);
    judged(true, &[IMPLIES, &every(2, "f(x,y)=1-x+x*y")]);
}

/// 波の展開: 値を (−1)^f と見るときと、0・1 のまま見るときで、係数が違う
#[test]
fn waves_with_two_readings() {
    judged(true, &[OR, &every(2, "(-1)^(f(x,y))=-1/2+1/2(-1)^x+1/2(-1)^y+1/2(-1)^(x+y)")]);
    judged(true, &[OR, &every(2, "f(x,y)=3/4-1/4(-1)^x-1/4(-1)^y-1/4(-1)^(x+y)")]);
    // 片方の係数を、もう片方の読み方に使うと違う
    judged(false, &[OR, &every(2, "f(x,y)=-1/2+1/2(-1)^x+1/2(-1)^y+1/2(-1)^(x+y)")]);
    judged(false, &[OR, &every(2, "(-1)^(f(x,y))=3/4-1/4(-1)^x-1/4(-1)^y-1/4(-1)^(x+y)")]);
    judged(true, &[PARITY, &every(3, "f(x,y,z)=1/2-1/2(-1)^(x+y+z)")]);
    judged(true, &[MAJ, &every(3, "(-1)^(f(x,y,z))=1/2(-1)^x+1/2(-1)^y+1/2(-1)^z-1/2(-1)^(x+y+z)")]);
}

/// 頂点では |∂p/∂x| = f₀⊕f₁。符号は 1 → 0 のとき負。中の点では、2 つは別の量
#[test]
fn derivatives_at_the_corners_and_inside() {
    let p = "p(x,y)=x+y-2x*y";
    let f = "f(x,y)=x⊕y";
    judged(true, &[f, p, "q(x,y)=@diff(x)(p(x,y))", &every(2, "abs(q(x,y))=f(0,y)⊕f(1,y)")]);
    judged(false, &[f, p, "q(x,y)=@diff(x)(p(x,y))", &every(2, "q(x,y)=f(0,y)⊕f(1,y)")]);
    let value = |lines: &[&str]| *Sheet::new(lines).mesh(lines.len() - 1).values().get(5).unwrap_or(&f64::NAN);
    assert_eq!(value(&[f, p, "q(x,y)=@diff(x)(p(x,y))", "q(1/2,1/2)"]), 0.0);
    assert_eq!(value(&[f, "g(x,y)=@diff(x)(f(x,y))", "{mle}(g)(1/2,1/2)"]), 1.0);
}

#[track_caller]
fn value(lines: &[&str], want: f64) {
    let v = *Sheet::new(lines).mesh(lines.len() - 1).values().get(5).unwrap_or(&f64::NAN);
    assert!((v - want).abs() < 1e-12, "{lines:?} = {v}（答え {want}）");
}

/// 論理の演算と同じ式の上線・0・1 を動く文字の上線は否定（前は複素共役で、正しい等式が「偽」だった）
#[test]
fn overlines_are_negations() {
    judged(true, &[OR, &every(2, "f(x,y)=f(1,y)⊕ conj(x) (f(0,y)⊕f(1,y))")]);
    judged(false, &[OR, &every(2, "f(x,y)=f(0,y)⊕ conj(x) (f(0,y)⊕f(1,y))")]);
    judged(true, &[OR, &every(2, "f(x,y)= conj(x) f(0,y)∨x f(1,y)")]);
    judged(false, &[OR, &every(2, "f(x,y)= conj(x) f(1,y)∨x f(0,y)")]);
    judged(true, &[OR, &every(2, "f(x,y)= conj(x) f(0,y)+x f(1,y)")]);
    judged(false, &[OR, &every(2, "f(x,y)= conj(x) f(1,y)+x f(0,y)")]);
    judged(true, &["h(p,q)=p⇒q", "@forall(p∈⦃0,1⦄) @forall(q∈⦃0,1⦄) h(p,q)= conj(p) ⊕p q"]);
    judged(false, &["h(p,q)=p⇒q", "@forall(p∈⦃0,1⦄) @forall(q∈⦃0,1⦄) h(p,q)= conj(p) q"]);
    judged(true, &["@forall(x∈⦃0,1⦄) conj(x) =1-x"]);
    judged(true, &["@forall(x∈⦃0,1⦄) conj(conj(x)) =x"]);
    judged(true, &[&every(2, "conj(x y) = conj(x) ∨ conj(y)")]);
    judged(false, &[&every(2, "conj(x y) = conj(x) conj(y)")]);
    value(&["g(x,y)= conj(x) y⊕x", "g(0,1)"], 1.0);
    value(&["g(x,y)= conj(x) y⊕x", "g(0,0)"], 0.0);
    value(&["g(x,y,z)= conj(x) conj(y) z∨x y", "g(0,0,1)"], 1.0);
    value(&["g(x,y,z)= conj(x) conj(y) z∨x y", "g(1,0,1)"], 0.0);
    value(&["@sumset(x; x∈⦃0,1⦄) conj(x) 2^(x)"], 1.0);
    // 複素数の行は共役のまま
    judged(true, &["@forall(z∈ℂ) z conj(z) = abs(z)^(2)"]);
    judged(false, &["@forall(z∈ℂ) conj(z) =1-z"]);
}

/// 成分ごとの順序 b ≤ s を添字にした、係数の定義
#[test]
fn coefficients_over_smaller_sets() {
    let a = "a(s)= @bigoplus(b; b∈⦃0,1⦄^(2), b<=s) f(b)";
    for (at, want) in [("a(0,0)", 0.0), ("a(0,1)", 1.0), ("a(1,0)", 1.0), ("a(1,1)", 1.0)] {
        value(&[OR, a, at], want);
    }
    let m = "a(s)= @bigoplus(b; b∈⦃0,1⦄^(3), b<=s) f(b)";
    value(&[MAJ, m, "a(1,1,0)"], 1.0);
    value(&[MAJ, m, "a(1,1,1)"], 0.0);
    value(&[MAJ, "c(s)= @sumset(b; b∈⦃0,1⦄^(3), b<=s) (-1)^(s_1+s_2+s_3-b_1-b_2-b_3)f(b)", "c(1,1,1)"], -2.0);
    value(&[MAJ, "@sumset(b; b∈⦃0,1⦄^(3), b<=(1,1,0)) f(b)"], 1.0);
    value(&[MAJ, "@sumset(b; b∈⦃0,1⦄^(3), b>=(1,0,0)) f(b)"], 3.0);
    // 2 回で元に戻る。範囲を付け忘れると戻らない
    judged(true, &[OR, a, "@forall(v∈⦃0,1⦄^(2)) f(v)= @bigoplus(s; s∈⦃0,1⦄^(2), s<=v) a(s)"]);
    judged(false, &[OR, a, "@forall(v∈⦃0,1⦄^(2)) f(v)= @bigoplus(s; s∈⦃0,1⦄^(2)) a(s)"]);
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

fn sheet(lines: &[&str], settings: &[(&str, &str)]) -> Scene {
    let mut s = Sheet::new(lines).set("tf", "true");
    s.view = [-0.5, 6.5, -2.0, 3.0, -2.0, 2.0];
    for (k, v) in settings {
        s = s.set(k, v);
    }
    let scene = s.scene(lines.len() - 1);
    assert_eq!(scene.feature, "truth_forms", "{:?}", scene.notes);
    scene
}

/// 選んだマスの番号
fn cell(row: usize, column: usize) -> String {
    (4 * row + column).to_string()
}

fn table(s: &Scene) -> &Layer {
    s.fills.iter().find(|l| l.pick == "tfpick").expect("係数の表")
}

/// 係数の表の列（0 割る・1 ⊕・2 実数・3 波）。決まらない係数は None
fn column(s: &Scene, k: usize) -> Vec<Option<f64>> {
    let t = table(s);
    (0..t.tags.len() / 4).map(|r| (!t.tags[4 * r + k].contains("決ま") && !t.tags[4 * r + k].contains("決めて")).then(|| f64::from(t.values[6 * (4 * r + k)]))).collect()
}

fn known(v: &[f64]) -> Vec<Option<f64>> {
    v.iter().map(|v| Some(*v)).collect()
}

/// 真理値表の、元の値と図の値
fn shown(s: &Scene) -> (Vec<String>, Vec<String>) {
    let t = s.fills.iter().find(|l| l.pick.is_empty() && !l.tags.is_empty()).expect("真理値表");
    let read = |k: usize| t.tags.iter().skip(k).step_by(2).map(|t| t.split(" = ").nth(1).unwrap_or("?").to_string()).collect();
    (read(0), read(1))
}

/// 短い書き方・定義の式・名前を変えた行の、どこからでも同じ 4 つの係数の表
#[test]
fn the_same_tables_from_every_spelling() {
    let rows: [&[&str]; 9] = [
        &[OR],
        &["f(x,y)=(¬x∧y)∨(x∧1)"],
        &["f(x,y)=x⊕y⊕(x∧y)"],
        &["f(x,y)=max(x,y)", "{cube}(f)"],
        &["h(p,q)=p∨q"],
        &[OR, "{anf}(f)"],
        &[OR, "{walsh}(f)"],
        &[OR, "W={walsh}(f)"],
        &[OR, "{mle}(f)"],
    ];
    for lines in rows {
        let s = sheet(lines, &[]);
        assert_eq!(column(&s, 0), known(&[0.0, 1.0, 1.0, 1.0]), "{lines:?}");
        assert_eq!(column(&s, 1), known(&[0.0, 1.0, 1.0, 1.0]), "{lines:?}");
        assert_eq!(column(&s, 2), known(&[0.0, 1.0, 1.0, -1.0]), "{lines:?}");
        assert_eq!(column(&s, 3), known(&[-0.5, 0.5, 0.5, 0.5]), "{lines:?}");
    }
    // 違う関数は違う表
    assert_ne!(column(&sheet(&["f(x,y)=x⊕y"], &[]), 1), column(&sheet(&[OR], &[]), 1));
}

#[test]
fn tables_of_the_examples() {
    let s = sheet(&[MAJ], &[]);
    assert_eq!(column(&s, 1), known(&[0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0]));
    assert_eq!(column(&s, 2), known(&[0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, -2.0]));
    assert_eq!(column(&s, 3), known(&[0.0, 0.5, 0.5, 0.0, 0.5, 0.0, 0.0, -0.5]));
    let s = sheet(&[PARITY], &[("tfwave", "01")]);
    assert_eq!(column(&s, 2), known(&[0.0, 1.0, 1.0, -2.0, 1.0, -2.0, -2.0, 4.0]));
    assert_eq!(column(&s, 3), known(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.5]));
    assert!(s.kind.contains("0・1 のまま"), "{}", s.kind);
    let s = sheet(&[IMPLIES], &[]);
    assert_eq!(column(&s, 1), known(&[1.0, 0.0, 1.0, 1.0]));
    assert_eq!(column(&s, 2), known(&[1.0, 0.0, -1.0, 1.0]));
    assert!(s.kind.contains("(−1)^f"), "{}", s.kind);
}

/// 選んだ項だけ・ここまで・除く・差
#[test]
fn one_term_partial_sum_and_rest() {
    let at = |lines: &[&str], pick: String, show: &str| shown(&sheet(lines, &[("tfpick", &pick), ("tfshow", show)])).1;
    // x∨y の実数の多項式 y + x − xy。項 xy は 11 だけで −1
    assert_eq!(at(&[OR], cell(3, 2), "term"), ["0", "0", "0", "−1"]);
    assert_eq!(at(&[OR], cell(2, 2), "sum"), ["0", "1", "1", "2"]);
    assert_eq!(at(&[OR], cell(3, 2), "without"), ["0", "1", "1", "2"]);
    // 差は引き算: 1 − 2 = −1
    assert_eq!(at(&[OR], cell(2, 2), "rest"), ["0", "0", "0", "−1"]);
    // ⊕ の多項式では、足し算も差も ⊕
    assert_eq!(at(&[OR], cell(2, 1), "sum"), ["0", "1", "1", "0"]);
    assert_eq!(at(&[OR], cell(2, 1), "rest"), ["0", "0", "0", "1"]);
    // 割る展開: 項は 2 つ
    assert_eq!(at(&[OR], cell(0, 0), "term"), ["0", "1", "0", "0"]);
    assert_eq!(at(&[OR], cell(3, 0), "term"), ["0", "0", "1", "1"]);
    assert_eq!(at(&[OR], cell(1, 0), "rest"), ["0", "0", "1", "1"]);
    // 波: (−1)^f から、初めの項 −1/2 を引く
    assert_eq!(at(&[OR], cell(0, 3), "rest"), ["3/2", "−1/2", "−1/2", "−1/2"]);
    assert_eq!(at(&[OR], cell(0, 3), "whole"), ["1", "−1", "−1", "−1"]);
    // 全部足すと、どの列でも元のまま
    for lines in [&[OR][..], &[MAJ], &[PARITY], &[IMPLIES], &["g(x,y,z,w)=(x∧y)⊕(z∧w)"]] {
        for k in 0..4 {
            let rows = column(&sheet(lines, &[]), 0).len();
            let pick = cell(rows - 1, k);
            assert_eq!(at(lines, pick.clone(), "sum"), at(lines, pick.clone(), "whole"), "{lines:?} {k}");
            assert!(at(lines, pick, "rest").iter().all(|v| v == "0"));
        }
    }
}

/// 選んだ項の効く頂点が、立方体と真理値表の両方で囲まれる
#[test]
fn lit_corners() {
    let rings = |s: &Scene, name: &str| s.lines.iter().find(|l| l.name == name).map_or(0, |l| l.points.chunks(3).filter(|p| p[0].is_nan()).count());
    let (plus, minus) = ("選んだ項が足す頂点", "選んだ項が引く頂点");
    // 多数決の xy（⊕）は、xy を含む 2 頂点
    let s = sheet(&[MAJ], &[("tfpick", &cell(6, 1))]);
    assert_eq!((rings(&s, plus), rings(&s, minus)), (2, 0));
    assert!(s.notes[1].contains("2 個 110 111"), "{}", s.notes[1]);
    // 係数 0 の xyz は、どこにも効かない
    let s = sheet(&[MAJ], &[("tfpick", &cell(7, 1))]);
    assert_eq!((rings(&s, plus), rings(&s, minus)), (0, 0));
    assert!(s.notes[1].contains("効く頂点は無い"), "{}", s.notes[1]);
    // 実数の −2xyz は 111 だけを引く
    let s = sheet(&[MAJ], &[("tfpick", &cell(7, 2))]);
    assert_eq!((rings(&s, plus), rings(&s, minus)), (0, 1));
    // 波は半分で足し、半分で引く
    let s = sheet(&[MAJ], &[("tfpick", &cell(4, 3))]);
    assert_eq!((rings(&s, plus), rings(&s, minus)), (4, 4));
    // 真理値表の行の囲みも同じ数
    let framed = s.lines.iter().filter(|l| l.name.is_empty() && matches!(l.role, graph_core::scene::Role::Result | graph_core::scene::Role::Warn)).map(|l| l.len() / 6).collect::<Vec<_>>();
    assert_eq!(framed, [4, 4]);
}

/// 数字は「図に合わせて拡大」の後の範囲で出て、表は横軸より上にある
#[test]
fn numbers_after_the_zoom() {
    use graph_core::scene::Act;
    for row in [OR, MAJ, "g(x,y,z,w)=(x∧y)⊕(z∧w)"] {
        let far = Sheet::new(&[row]).set("tf", "true").scene(0);
        let Some(Act::Zoom([x, y, _, h])) = far.actions.iter().map(|a| a.what.clone()).find(|a| matches!(a, Act::Zoom(_))) else { panic!("{row}: 拡大のボタンが無い") };
        let mut near = Sheet::new(&[row]).set("tf", "true");
        // 画面は、見えている幅の 1.5 倍を渡すことがある
        near.view = [x - 1.5 * h, x + 1.5 * h, y - 1.5 * h, y + 1.5 * h, -h, h];
        let s = near.scene(0);
        assert!(s.labels.iter().any(|l| l.text == "割る"), "{row}");
        assert!(!s.actions.iter().any(|a| matches!(a.what, Act::Zoom(_))), "{row}");
        assert!(table(&s).points.chunks(3).all(|p| p[1] > 0.05), "{row}");
    }
}

/// 決めていない行は 0 と区別し、その値が要る係数は決まらない
#[test]
fn open_rows() {
    let s = sheet(&[HOLES], &[]);
    assert_eq!(column(&s, 0), [Some(0.0), None, None, Some(1.0)]);
    assert_eq!(column(&s, 1), [Some(0.0), None, None, None]);
    assert_eq!(column(&s, 2), [Some(0.0), None, None, None]);
    assert_eq!(column(&s, 3), [None; 4]);
    assert!(s.notes.iter().any(|n| n.contains("決めていない行（2 個）") && n.contains("0 とは別")), "{:?}", s.notes);
    assert_eq!(shown(&s).0, ["0", "?", "?", "1"]);
    // 決めていない行を 0 と書いた関数は、別のもの
    let zero = sheet(&["f(x,y)= @cases(1, x+y=2; 0, x+y=0; 0, x+y=1)"], &[]);
    assert_eq!(column(&zero, 1), known(&[0.0, 0.0, 0.0, 1.0]));
    assert!(zero.notes.iter().any(|n| n.starts_with("決めていない行") && n.contains("は無い")));
    // 11 だけ決めていなければ、x と y の係数は決まる（名前と書き方を変えて）
    let s = sheet(&["g(p,q)= @cases(p∨q, p+q<2)"], &[]);
    assert_eq!(column(&s, 1), [Some(0.0), Some(1.0), Some(1.0), None]);
    // 決めていない側を捨てれば、全部決まる
    let s = sheet(&["g(p,q)= @cases(p∨q, p+q<2)"], &[("tfside", "0")]);
    assert_eq!(column(&s, 1), known(&[0.0, 1.0, 0.0, 0.0]));
}

/// 微分を重ねる・変数を止める
#[test]
fn one_variable() {
    // x⊕y: x を 0 → 1 にすると、y = 0 で上がり、y = 1 で下がる
    let s = sheet(&["f(x,y)=x⊕y"], &[("tfside", "diff")]);
    let tags: Vec<&str> = s.arrows.iter().map(|a| a.tag.as_str()).collect();
    assert_eq!(tags, ["+1", "−1"]);
    assert!(s.arrows[0].to[0] > s.arrows[0].from[0] && s.arrows[1].to[0] < s.arrows[1].from[0]);
    let note = &s.notes[8];
    assert!(note.contains("0 → 1 が 1 本・1 → 0 が 1 本") && note.contains("=0$") && note.contains("別の量"), "{note}");
    // 含意は、x では下がるだけ、y では上がるだけ
    let up = |var: &str| sheet(&[IMPLIES], &[("tfside", "diff"), ("tfvar", var)]).arrows.iter().map(|a| a.tag.clone()).collect::<Vec<_>>();
    assert_eq!((up("0"), up("1")), (vec!["−1".to_string()], vec!["+1".to_string()]));
    // 多数決で x を止める: 0 なら y∧z、1 なら y∨z
    let s = sheet(&[MAJ], &[("tfside", "0")]);
    assert_eq!(column(&s, 1), known(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]));
    let s = sheet(&[MAJ], &[("tfside", "1")]);
    assert_eq!(column(&s, 1), known(&[0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]));
    assert!(s.kind.contains("x = 1 に止めた後"), "{}", s.kind);
    // 前の式も残る
    assert!(s.notes[8].contains("止める前") && s.notes[8].contains(r"xy\oplus xz\oplus yz"), "{}", s.notes[8]);
}

/// 選び方・項の番号・スライダーを替えても、下の文の行の数は同じ
#[test]
fn notes_keep_their_number() {
    let mut counts = std::collections::BTreeSet::new();
    for lines in [&[MAJ][..], &[IMPLIES], &[HOLES], &["f(x)=¬x", "{cube}(f)"]] {
        for show in ["whole", "term", "sum", "without", "rest"] {
            for side in ["", "diff", "0", "1"] {
                for pick in 0..8 {
                    counts.insert(sheet(lines, &[("tfshow", show), ("tfside", side), ("tfpick", &pick.to_string())]).notes.len());
                }
            }
        }
    }
    assert_eq!(counts.into_iter().collect::<Vec<_>>(), [10]);
}

/// 3D・多い変数・1 変数・スライダーの入った関数。頂点の場所は、入れる前の立方体と同じ
#[test]
fn other_shapes() {
    let mut s = Sheet::new(&[MAJ]).set("tf", "true").solid();
    s.view = [-0.5, 6.5, -2.0, 3.0, -2.0, 2.0];
    let on = s.scene(0);
    let off = Sheet::new(&[MAJ]).solid().scene(0);
    let sorted = |s: &Scene| {
        let mut v: Vec<String> = s.points.iter().filter(|l| matches!(l.role, graph_core::scene::Role::Closed)).flat_map(|l| l.points.chunks(3).map(|p| format!("{p:?}")).collect::<Vec<_>>()).collect();
        v.sort();
        v
    };
    assert_eq!(sorted(&on), sorted(&off));
    assert_eq!(sorted(&on).len(), 4);
    assert_eq!(column(&sheet(&["f(a,b,c,d,g,h)=a⊕b⊕c⊕d⊕g⊕h"], &[]), 1).iter().filter(|c| **c == Some(1.0)).count(), 6);
    let k = |v: f64| {
        let mut s = Sheet::new(&["f(x,y)=x⊕(k∧y)"]).param("k", v).set("tf", "true");
        s.view = [-0.5, 6.5, -2.0, 3.0, -2.0, 2.0];
        column(&s.scene(0), 1)
    };
    assert_eq!((k(0.0), k(1.0)), (known(&[0.0, 0.0, 1.0, 0.0]), known(&[0.0, 1.0, 1.0, 0.0])));
}

/// 0・1 の関数でない行・変数の多すぎる行は、わけを書いて今までの図のまま
#[test]
fn refused_rows() {
    let look = Sheet::new(&["f(x,y)=x+y"]).set("tf", "true").read(0).unwrap();
    let notes = look.over.map(|s| s.notes.join(" ")).unwrap_or_default();
    assert!(notes.contains("4 つの展開で見られません") && notes.contains("f(1, 1) は 2"), "{notes}");
    let many = Sheet::new(&["f(a,b,c,d,g,h,k,l,m,n,o)=a⊕b⊕c⊕d⊕g⊕h⊕k⊕l⊕m⊕n⊕o"]).set("tf", "true").scene(0);
    assert!(many.notes.iter().any(|n| n.contains("10 個まで")), "{:?}", many.notes);
    // 入れなければ、今までの立方体
    assert_eq!(Sheet::new(&[MAJ]).scene(0).feature, "cube");
}
