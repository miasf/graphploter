//! テンソルを使う題材: 状態の分割・応力・ひずみ・注意の重み（`core/src/views/tensor_uses.rs`）。
//! 行は画面と同じ入口（`generic::install`）で読む。答えは手計算（式の横に書いた）
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::term::{add, call, div, mul, pow, sub, Term};
use graph_core::exact::Outcome;
use graph_core::functions::Func;
use graph_core::views::tensor_uses::attention::attention;
use graph_core::views::tensor_uses::states::split;
use graph_core::views::tensor_uses::stress::{principal, traction};
use num_complex::Complex64;
use view::Sheet;

/// 終わりの行の厳密値と小数の値（前の行は定義。`$a=2` はスライダー）
fn answer(rows: &[&str]) -> (String, Option<f64>) {
    let mut params = Params::new();
    let mut lines: Vec<&str> = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
            }
            None => lines.push(r),
        }
    }
    let mut own = [lines[lines.len() - 1].to_string()];
    let _d = graph_core::generic::install(&lines.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    let r = graph_core::exact::evaluate(&own[0], &params);
    let value = graph_core::equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0);
    match r.outcome {
        Outcome::Found(_) => (r.latex, value),
        o => (format!("{o:?}"), value),
    }
}

/// 厳密値の LaTeX と、小数の値
fn gives(rows: &[&str], latex: &str, value: f64) {
    let (l, v) = answer(rows);
    assert_eq!(l, latex, "{rows:?}");
    let v = v.unwrap_or_else(|| panic!("{rows:?}: 小数の値が無い"));
    assert!((v - value).abs() < 1e-12 * value.abs().max(1.0), "{rows:?}: {v} ≠ {value}");
}

fn latex(rows: &[&str]) -> String {
    answer(rows).0
}

fn sheet(rows: &[&str]) -> Sheet {
    let lines: Vec<&str> = rows.iter().copied().filter(|r| !r.starts_with('$')).collect();
    rows.iter().filter_map(|r| r.strip_prefix('$')?.split_once('=')).fold(Sheet::new(&lines).set("line", true), |s, (n, v)| s.param(n, v.parse().unwrap()))
}

/// 終わりの行の種類の文と注
fn told(rows: &[&str]) -> String {
    let last = rows.iter().filter(|r| !r.starts_with('$')).count() - 1;
    match sheet(rows).read(last) {
        Ok(l) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            format!("{} ‖ {notes}", l.kind)
        }
        Err(e) => format!("誤り: {e}"),
    }
}

fn is_true(rows: &[&str]) {
    assert!(told(rows).starts_with("成り立つ（真）"), "{rows:?}: {}", told(rows));
}

fn is_false(rows: &[&str]) {
    assert!(told(rows).starts_with("成り立たない（偽）"), "{rows:?}: {}", told(rows));
}

fn int(v: i64) -> Term {
    Term::int(v)
}

fn ln(v: i64) -> Term {
    call(Func::Ln, vec![int(v)])
}

fn root(n: i64, d: u64) -> Term {
    pow(Term::rat(n, d), Term::rat(1, 2))
}

/// 差が 0 か（式の形によらない）
fn same(a: &Term, b: &Term) {
    let d = sub(a.clone(), b.clone());
    assert_eq!(graph_core::exact::ball::is_zero(&d, &mut Vec::new()), Some(true), "{a:?} と {b:?}");
}

fn all_same(a: &[Term], b: &[Term]) {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).for_each(|(a, b)| same(a, b));
}

// ---------------------------------------------------------------------------
// 芯（形と、行優先の成分を手で書く）
// ---------------------------------------------------------------------------

#[test]
fn states_split_into_two_parts() {
    // (e11 + e22)/√2: ρ = I/2・1 ビット
    let h = root(1, 2);
    let bell = split(&[2, 2], &[h.clone(), int(0), int(0), h.clone()], &[1]).unwrap();
    same(&bell.norm, &int(1));
    all_same(&bell.rho, &[Term::rat(1, 2), int(0), int(0), Term::rat(1, 2)]);
    same(bell.bits.as_ref().unwrap(), &int(1));
    // e1⊗e2 は 0 ビット
    let plain = split(&[2, 2], &[int(0), int(1), int(0), int(0)], &[1]).unwrap();
    all_same(plain.values.as_ref().unwrap(), &[int(1), int(0)]);
    same(plain.bits.as_ref().unwrap(), &int(0));
    // 共役を忘れると (1/2)(1 − 1) = 0 になる状態 (e11 + i e12)/√2: ρ₁₁ = 1
    let i = Term::Atom(graph_core::exact::term::Atom::I);
    let turned = split(&[2, 2], &[h.clone(), mul(vec![h.clone(), i.clone()]), int(0), int(0)], &[1]).unwrap();
    same(&turned.rho[0], &int(1));
    // (e11 + i e21)/√2: ρ₁₂ = ψ₁₁ conj(ψ₂₁) = −i/2
    let phase = split(&[2, 2], &[h.clone(), int(0), mul(vec![h, i.clone()]), int(0)], &[1]).unwrap();
    same(&phase.rho[1], &mul(vec![Term::rat(-1, 2), i]));
    same(phase.bits.as_ref().unwrap(), &int(0));
}

#[test]
fn three_part_states_and_unnormalized_ones() {
    let at = |list: &[usize], c: Term| (0..8).map(|k| if list.contains(&k) { c.clone() } else { int(0) }).collect::<Vec<_>>();
    // GHZ: (1/2, 1/2)、W: (2/3, 1/3)。どの 1 つを分けても同じ
    let (ghz, w) = (at(&[0, 7], root(1, 2)), at(&[1, 2, 4], root(1, 3)));
    for k in 1..=3 {
        let g = split(&[2, 2, 2], &ghz, &[k]).unwrap();
        all_same(g.values.as_ref().unwrap(), &[Term::rat(1, 2), Term::rat(1, 2)]);
        let p = split(&[2, 2, 2], &w, &[k]).unwrap();
        all_same(p.values.as_ref().unwrap(), &[Term::rat(2, 3), Term::rat(1, 3)]);
        // −(2/3)log₂(2/3) − (1/3)log₂(1/3) = log₂3 − 2/3
        same(p.bits.as_ref().unwrap(), &sub(div(ln(3), ln(2)), Term::rat(2, 3)));
    }
    // 12 | 3 と 3 | 12 の 0 でない固有値は同じ
    let two = split(&[2, 2, 2], &w, &[1, 2]).unwrap();
    all_same(two.values.as_ref().unwrap(), &[Term::rat(2, 3), Term::rat(1, 3), int(0), int(0)]);
    // 規格化していない 3 倍の状態
    let big = split(&[2, 2, 2], &at(&[1, 2, 4], int(3)), &[1]).unwrap();
    same(&big.norm, &int(27));
    all_same(big.values.as_ref().unwrap(), &[Term::rat(2, 3), Term::rat(1, 3)]);
    // 0・分け方の誤り
    assert!(split(&[2, 2], &at(&[], int(0))[..4], &[1]).unwrap_err().contains("成分が全部 0"));
    for bad in [&[][..], &[1, 2, 3], &[4], &[1, 1]] {
        assert!(split(&[2, 2, 2], &w, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn unequal_dimensions_keep_the_index_order() {
    // ψ_{ij}（2×3）= [1 2 0; 0 0 2]/3: ρ_A = [5 0; 0 4]/9
    let third = |v: &[i64]| v.iter().map(|v| Term::rat(*v, 3)).collect::<Vec<_>>();
    let s = split(&[2, 3], &third(&[1, 2, 0, 0, 0, 2]), &[1]).unwrap();
    all_same(&s.rho, &[Term::rat(5, 9), int(0), int(0), Term::rat(4, 9)]);
    // もう片方の ρ_B = [1 2 0; 2 4 0; 0 0 4]/9 の固有値は 5/9・4/9・0
    let t = split(&[2, 3], &third(&[1, 2, 0, 0, 0, 2]), &[2]).unwrap();
    assert_eq!(t.size, 3);
    same(&t.rho[1], &Term::rat(2, 9));
    all_same(t.values.as_ref().unwrap(), &[Term::rat(5, 9), Term::rat(4, 9), int(0)]);
}

#[test]
fn traction_on_a_plane() {
    let n = |a: Term, b: Term| vec![a, b];
    let sigma: Vec<Term> = [5, 2, 2, -1].map(int).to_vec();
    // θ = 30°: σₙ = 7/2 + √3、τ = 1 − 3√3/2
    let t = traction(&[2, 2], &sigma, &n(mul(vec![Term::rat(1, 2), root(3, 1)]), Term::rat(1, 2))).unwrap();
    same(&t.normal, &add(vec![Term::rat(7, 2), root(3, 1)]));
    same(&t.shear, &sub(int(1), mul(vec![Term::rat(3, 2), root(3, 1)])));
    // 主応力 2 ± √13
    all_same(&principal(&[2, 2], &sigma).unwrap(), &[add(vec![int(2), root(13, 1)]), sub(int(2), root(13, 1))]);
    // 立体: σ = [3 1 0; 1 3 0; 0 0 5]、n = (1,1,1)/√3: t = (4, 4, 5)/√3、σₙ = 13/3、τ² = 19 − 169/9 = 2/9
    let solid: Vec<Term> = [3, 1, 0, 1, 3, 0, 0, 0, 5].map(int).to_vec();
    let t = traction(&[3, 3], &solid, &[root(1, 3), root(1, 3), root(1, 3)]).unwrap();
    same(&t.force[2], &mul(vec![int(5), root(1, 3)]));
    same(&t.normal, &Term::rat(13, 3));
    same(&t.shear, &mul(vec![Term::rat(1, 3), root(2, 1)]));
    all_same(&principal(&[3, 3], &solid).unwrap(), &[int(5), int(4), int(2)]);
    // 静水圧は、どの面でもせん断 0
    let water: Vec<Term> = [-2, 0, 0, -2].map(int).to_vec();
    let t = traction(&[2, 2], &water, &n(Term::rat(3, 5), Term::rat(4, 5))).unwrap();
    same(&t.normal, &int(-2));
    same(&t.shear, &int(0));
    // 長さ 1 でない法線・形の違う応力
    assert!(traction(&[2, 2], &water, &n(int(1), int(1))).unwrap_err().contains("長さが 1"));
    assert!(traction(&[2, 3], &solid[..6], &n(int(1), int(0))).is_err());
}

#[test]
fn attention_weights() {
    // 点数 [ln3 0; 0 ln3]（K = √2 ln3 I、d = 2）: W = [3/4 1/4; 1/4 3/4]、V = diag(4, 8)
    let k = mul(vec![root(2, 1), ln(3)]);
    let q: Vec<Term> = [1, 0, 0, 1].map(int).to_vec();
    let a = attention(([2, 2], &q), ([2, 2], &[k.clone(), int(0), int(0), k]), ([2, 2], &[4, 0, 0, 8].map(int))).unwrap();
    all_same(&a.weights, &[Term::rat(3, 4), Term::rat(1, 4), Term::rat(1, 4), Term::rat(3, 4)]);
    all_same(&a.output, &[int(3), int(2), int(1), int(6)]);
    assert!(attention(([2, 2], &q), ([1, 3], &q[..3]), ([1, 1], &q[..1])).unwrap_err().contains("列の数"));
    assert!(attention(([2, 2], &q), ([2, 2], &q), ([1, 1], &q[..1])).unwrap_err().contains("行の数"));
}
