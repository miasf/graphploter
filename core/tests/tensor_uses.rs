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
    assert!(split(&[2, 2], &at(&[], int(0))[..4], &[1]).unwrap_err().contains("成分がすべて 0"));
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

// ---------------------------------------------------------------------------
// 行（定義の式のまま）
// ---------------------------------------------------------------------------

const TRACE: &str = "{rho}_(ii')=@sumset(j; ⊤) {psi}_(ij) conj({psi}_(i'j))";
/// log₂3 − 2/3 と、2 − (3/4)log₂3
const W_BITS: (&str, f64) = (r"\frac{\ln 3}{\ln 2}-\frac{2}{3}", 0.9182958340544896);
const QUARTER_BITS: (&str, f64) = (r"2-\frac{3\ln 3}{4\ln 2}", 0.8112781244591328);

/// 部分トレースの定義の行から、固有値・エントロピーまで続ける
#[test]
fn partial_traces_from_the_definition() {
    let bell = "psi =((1)/(sqrt(2))) ⟦1,0;0,1⟧";
    assert_eq!(latex(&[bell, TRACE]), r"\begin{pmatrix}\frac{1}{2} & 0\\0 & \frac{1}{2}\end{pmatrix}");
    gives(&[bell, TRACE, "{entropy} ( rho )"], "1", 1.0);
    gives(&[bell, TRACE, "- @tr ( rho @logbase(2) rho )"], "1", 1.0);
    gives(&[bell, TRACE, "- @sum(k,1,2) {lambda}_(k)( rho ) @logbase(2) {lambda}_(k)( rho )"], "1", 1.0);
    // [√3/2 0; 0 i/2]: 固有値 3/4・1/4
    let tilted = "psi = ⟦(sqrt(3))/(2),0;0,(i)/(2)⟧";
    for row in ["{entropy} ( rho )", "- @tr ( rho @logbase(2) rho )", "- @sumset(k; ⊤) {lambda}_(k)( rho ) @logbase(2) {lambda}_(k)( rho )"] {
        gives(&[tilted, TRACE, row], QUARTER_BITS.0, QUARTER_BITS.1);
    }
    // 共役: ψ = (e11 + i e21)/√2 なら ρ₁₂ = −i/2。共役を忘れた和は、密度行列にならない
    let phase = "psi =((1)/(sqrt(2))) ⟦1,0;i,0⟧";
    is_true(&[phase, TRACE, "{rho}_12=-((i)/(2))"]);
    is_false(&[phase, TRACE, "{rho}_12=((i)/(2))"]);
    assert!(told(&[phase, "{rho}_(ii')=@sumset(j; ⊤) {psi}_(ij) {psi}_(i'j)", "{entropy} ( rho )"]).contains("エルミート"));
    // 名前と番号の文字を変えても同じ
    assert_eq!(latex(&["M= ⟦0,1;0,0⟧", "R_(ab)=@sum(c,1,2) M_(ac) conj(M_(bc))"]), r"\begin{pmatrix}1 & 0\\0 & 0\end{pmatrix}");
}

/// 固有値 0 のある行列の log は無いが、ρ log ρ のトレースは 0 log 0 = 0 と約束した値
#[test]
fn pure_states_have_no_entropy() {
    let pure = "rho = ⟦1/2,1/2;1/2,1/2⟧";
    for row in ["- @tr ( rho @logbase(2) rho )", "{entropy} ( rho )", "- @tr ( rho ln rho )"] {
        let (l, v) = answer(&[pure, row]);
        assert_eq!(l, "0", "{row}");
        assert!(v.unwrap().abs() < 1e-14, "{row}: {v:?}");
        assert!(told(&[pure, row]).contains("0 log 0 = 0"), "{}", told(&[pure, row]));
    }
    // log だけ・固有値が負のトレースは、今までどおり無い
    assert!(told(&[pure, "@tr ( ln rho )"]).starts_with("誤り"));
    assert!(told(&["A= ⟦-1,0;0,0⟧", "@tr (A ln A)"]).starts_with("誤り"));
}

#[test]
fn entropy_refuses_what_is_not_a_density() {
    gives(&["rho = ⟦2/3,0;0,1/3⟧", "{entropy} ( rho )"], W_BITS.0, W_BITS.1);
    gives(&["rho = ⟦1/2,(i)/(4);-(i)/(4),1/2⟧", "{entropy} ( rho )"], QUARTER_BITS.0, QUARTER_BITS.1);
    gives(&["{entropy} ((1/2,1/4,1/4))"], r"\frac{3}{2}", 1.5);
    for (rho, why) in [("⟦2,0;0,1⟧", "規格化されていません（トレースが 1 でなく 3）"), ("⟦1/2,1/4;0,1/2⟧", "エルミート"), ("⟦3/2,0;0,-1/2⟧", "負の固有値")] {
        let got = told(&[&format!("rho = {rho}"), "{entropy} ( rho )"]);
        assert!(got.contains(why), "{rho}: {got}");
    }
    assert!(told(&["{entropy} ((1/2,1/4))"]).contains("和が 1 でなく 0.75"));
    // 0・1 の関数の情報の量は、今までどおり
    assert_eq!(latex(&["{entropy} (x⊕y)"]), "1");
}

#[test]
fn spectral_sums() {
    let a = "A= ⟦3,1;1,3⟧";
    gives(&[a, "@sum(k,1,2) {lambda}_(k)(A)^(2)"], "20", 20.0);
    gives(&[a, "@sumset(k; ⊤) {sigma}_(k)(A)^(2)"], "20", 20.0);
    is_true(&[a, "@prod(k,1,2) {lambda}_(k)(A)= @det A"]);
    is_false(&[a, "@sum(k,1,2) {lambda}_(k)(A)= @det A"]);
    // λ という名前の並びは、固有値でない
    gives(&["{lambda} =(2/3,1/3)", "- @sumset(k; ⊤) {lambda}_(k) @logbase(2) {lambda}_(k)"], W_BITS.0, W_BITS.1);
}

/// 図の命令は、定義の行と同じ値
#[test]
fn split_state_pictures() {
    for psi in ["((1)/(sqrt(2)))(e_1⊗e_1+e_2⊗e_2)", "((1)/(sqrt(2)))(e_11+e_22)", "((1)/(sqrt(2))) ⟦1,0;0,1⟧"] {
        let got = told(&[&format!("psi ={psi}"), "{schmidt} ( psi )"]);
        assert!(got.contains("規格化されています") && got.contains("ρ の固有値（係数の 2 乗）: 1/2, 1/2") && got.contains("= 1 ビット"), "{psi}: {got}");
    }
    let w = "chi =((1)/(sqrt(3)))(e_112+e_121+e_211)".replace("chi", "{chi}");
    let got = told(&[&w, "{schmidt} ({chi})"]);
    assert!(got.contains("2/3, 1/3") && got.contains("1: 0.918、2: 0.918、3: 0.918"), "{got}");
    assert!(told(&[&w, "{schmidt} ({chi},⦃1,2⦄)"]).starts_with("12 ∣ 3"));
    // 積の状態・規格化していない状態・分け方の無いもの
    assert!(told(&["{schmidt} (e_1⊗e_2)"]).contains("= 0 ビット（2 つの部分の積"));
    assert!(told(&["{schmidt} (e_112+e_121+e_211)"]).contains("規格化されていません（Σ|ψ|² = 3）"));
    assert!(told(&["{schmidt} ((1,2))"]).starts_with("誤り: 状態の番号の分け方が決まりません"));
    // 成分で決めた 3 つの番号の状態（e111 + e222）/√2
    let ghz = "{psi}_(ijk)=((1)/(sqrt(2))) @cdiff(ij) @cdiff(jk),1<=i,j,k<=2";
    let got = told(&[ghz, "{schmidt} ( psi )"]);
    assert!(got.contains("1/2, 1/2") && got.contains("1: 1、2: 1、3: 1"), "{got}");
    // スライダーを動かしても、説明の行の数は同じ
    let psi = "psi = cos (a)e_1⊗e_1+ sin (a)e_2⊗e_2";
    let count = |a: f64| sheet(&[&format!("$a={a}"), psi, "{schmidt} ( psi )"]).scene(1).notes.len();
    assert!([0.0, 0.3, 0.7853981633974483, 1.5].iter().all(|a| count(*a) == count(1.0)));
}

/// 計算で作った行列の成分・番号 1 つのベクトル・和の記号の省略
#[test]
fn components_of_computed_matrices() {
    let a = "A= ⟦3,1;1,3⟧";
    gives(&[a, "B=A^(2)", "B_12"], "6", 6.0);
    gives(&[a, "B=A^(2)", "@sumset((i,j); ⊤) B_(ij)^(2)"], "272", 272.0);
    gives(&["F= ⟦1,1;0,1⟧", "(R,U)= {polar} (F)", "U_22"], r"\frac{3\sqrt{5}}{5}", 3.0 / 5f64.sqrt());
    // t = σn: 番号の式・省略した式・行列の積が同じベクトル
    let (s, n) = ("sigma = ⟦5,2;2,-1⟧", "n=(3/5,4/5)");
    for t in ["t_(i)= @sum(j,1,2) {sigma}_(ij)n_(j)", "t_(i)= @sumset(j; ⊤) {sigma}_(ij)n_(j)", "t_(i)= {sigma}_(ij)n_(j)", "t= sigma n"] {
        assert_eq!(latex(&[s, n, t]), r"\left(\frac{23}{5},\frac{2}{5}\right)", "{t}");
        // n·t = (69 + 8)/25
        gives(&[s, n, t, "n*t"], r"\frac{77}{25}", 3.08);
    }
    assert!(told(&[s, n, "t_(i)= {sigma}_(ij)n_(j)"]).contains("2 回出る番号 j について足しました"));
    let b = "B= ⟦0,1;1,1⟧";
    is_true(&[a, b, "C_(ij)=A_(ik)B_(kj)", "C-AB=O"]);
    is_false(&[a, b, "C_(ij)=A_(ik)B_(kj)", "C-BA=O"]);
    // 括弧の中の和は、項ごとに足す: E = (FᵀF − I)/2 の δ は 1 回だけ
    let f = "F= ⟦1,((1)/(2));0,1⟧";
    assert_eq!(latex(&[f, "E_(ij)=((1)/(2))(F_(ki)F_(kj)- @cdiff(ij))"]), latex(&[f, "E=((1)/(2))(F^(T)F-I)"]));
    // a_i(b_i + c_i) は、外と中で 2 回
    gives(&["A= ⟦1,2;3,4⟧", "b=(1,2)", "c=(3,4)", "d_(i)=A_(ij)(b_(j)+c_(j))", "d_2"], "36", 36.0);
    // 番号の i と虚数単位・数列は、そのまま
    gives(&["b=(1,2)", "a_(k)=2b_(k)", "a_2"], "4", 4.0);
    gives(&["a_(n)=n^(2)", "a_3"], "9", 9.0);
    assert_eq!(latex(&["2i i"]), "-2");
}

#[test]
fn stress_rows() {
    let s = "sigma = ⟦3,1;1,3⟧";
    let n = "n=((1)/(sqrt(2)))(1,1)";
    // σ_n の n はベクトルの名前なので、番号ではない
    gives(&[s, n, "{sigma}_(n)=n^(T) sigma n", "{sigma}_(n)"], "4", 4.0);
    gives(&[s, n, "{sigma}_(n)=n^(T) sigma n", "{sigma}_12"], "1", 1.0);
    gives(&[s, "(({lambda}_1( sigma )- {lambda}_2( sigma ))/(2))"], "1", 1.0);
    let got = told(&["sigma = ⟦5,2;2,-1⟧", "{mohr} ( sigma ,((pi)/(6)))"]);
    assert!(got.contains("主応力 σ₁ = 2+√13 ≈ 5.61、σ₂ = 2−√13 ≈ −1.61。引張が正"), "{got}");
    assert!(got.contains("σₙ = (7+2√3)/2 ≈ 5.23、せん断成分 τ = (2−3√3)/2 ≈ −1.6"), "{got}");
    let got = told(&["S= ⟦3,1,0;1,3,0;0,0,5⟧", "{mohr} (S,(1,1,1))"]);
    assert!(got.contains("σ₁ = 5、σ₂ = 4、σ₃ = 2") && got.contains("σₙ = 13/3、せん断成分 τ = √2/3"), "{got}");
    assert!(told(&["P= ⟦-2,0;0,-2⟧", "{mohr} (P,1)"]).contains("1 点 (−2, 0) になります"));
    for (bad, why) in [("⟦1,2;3,1⟧", "対称行列"), ("⟦1,i;i,1⟧", "実数"), ("⟦1,2,3;4,5,6⟧", "2×2 か 3×3")] {
        let got = told(&[&format!("S= {bad}"), "{mohr} (S)"]);
        assert!(got.starts_with("誤り") && got.contains(why), "{bad}: {got}");
    }
    assert!(told(&["S= ⟦1,2;2,1⟧", "{mohr} (S,(0,0))"]).contains("法線のベクトルが 0"));
}

/// ▶ で n を回すと、円の上の点は逆の向きに 2 倍の角だけ回る
#[test]
fn the_point_on_the_circle_turns_twice_as_fast() {
    let s = sheet(&["sigma = ⟦4,2;2,-1⟧", "{mohr} ( sigma ,0.4)"]).scene(1);
    let f = s.frames.as_ref().unwrap();
    let dots = f.tracks.iter().find(|t| matches!(t.target, graph_core::scene::Target::Points(_))).unwrap();
    let c = 1.5;
    let angle = |k: usize| (dots.data[3 * k + 1]).atan2(dots.data[3 * k] - c);
    for k in 1..f.times.len() {
        let turn = (angle(k) - angle(k - 1)).rem_euclid(std::f64::consts::TAU) - std::f64::consts::TAU;
        assert!((turn.to_degrees() + 2.0 * (f.times[k] - f.times[k - 1])).abs() < 1e-9, "{k}: {}", turn.to_degrees());
    }
    // 半径は √(2.5² + 2²)
    assert!(((dots.data[0] - c).hypot(dots.data[1]) - 10.25f64.sqrt()).abs() < 1e-12);
}

#[test]
fn strain_rows() {
    let u = "u(x,y)=(xy,x^(2))";
    let small = "{varepsilon} =((1)/(2))( @grad u+ @grad u^(T))";
    let parts = "{varepsilon}_(ij)=((1)/(2))(((∂u_(i))/(∂x_(j)))+((∂u_(j))/(∂x_(i))))";
    // (1,2) で [y, 3x/2; 3x/2, 0] = [2, 3/2; 3/2, 0]
    assert_eq!(latex(&[u, small, "{varepsilon} (1,2)"]), r"\begin{pmatrix}2 & \frac{3}{2}\\\frac{3}{2} & 0\end{pmatrix}");
    // u = (y/2, x/4) なら ε₁₂ = (1/2 + 1/4)/2 = 3/8
    gives(&["u(x,y)=(((y)/(2)),((x)/(4)))", parts, "{varepsilon}_12"], r"\frac{3}{8}", 0.375);
    assert_eq!(latex(&[u, "((∂u_1)/(∂y))"]), "x");
    assert_eq!(latex(&[u, "@diff(x_2) u_1"]), "x");
    gives(&[u, "@argat(@diff(x) u_2,3,1)"], "6", 6.0);
    assert_eq!(latex(&["u(x,y)=(x^(2),xy)", "@sumset(i; ⊤) ((∂u_(i))/(∂x_(i)))"]), "3x");
    assert!(told(&[u, "((∂u_3)/(∂y))"]).contains("i が 1 から 2"));
    // 90° の回転 u = Rx − x: F = I + J_u は回転で U = I、小さいひずみは −I（0 でない）
    let turn = "u(x,y)=(-x-y,x-y)";
    is_true(&[turn, "F=I+J_(u)", "F^(T)F=I"]);
    is_true(&[turn, "F=I+J_(u)", "sqrt(F^(T)F)=I"]);
    is_false(&[turn, small, "{varepsilon} =O"]);
    is_true(&[turn, small, "{varepsilon} +I=O"]);
    // ∇u は J_u の転置（ずらす変形 u = (y/2, 0)）
    let shear = "u(x,y)=(((y)/(2)),0)";
    gives(&[shear, "F=I+ @grad u^(T)", "F_12"], r"\frac{1}{2}", 0.5);
    gives(&[shear, "F=I+ @grad u", "F_21"], r"\frac{1}{2}", 0.5);
    assert!(told(&[shear, "F=I+ @grad u"]).contains("J_u の転置"));
    // 極分解: F = RU、U² = FᵀF
    let f = "F= ⟦2,1;0,1⟧";
    is_true(&[f, "U= sqrt(F^(T)F)", "R=FU^(-1)", "RU=F"]);
    is_false(&[f, "U= sqrt(F^(T)F)", "R=FU^(-1)", "UR=F"]);
    // スカラーの ∇f・1 つの成分の微分は、今までどおり
    assert!(told(&["f(x,y)=x^(2)y", "@grad f"]).starts_with("ベクトル場"));
}

#[test]
fn attention_rows() {
    let (q, k) = ("Q= ⟦1,0;0,1⟧", "K= ⟦sqrt(2) ln 3,0;0, sqrt(2) ln 3⟧");
    let v = "V= ⟦4,0;0,8⟧";
    let want = r"\begin{pmatrix}3 & 2\\1 & 6\end{pmatrix}";
    // 定義の和と softmax が同じ
    let score = "S=((QK^(T))/(sqrt(2)))";
    let weights = "W_(ij)=((e^(S_(ij)))/(@sumset(k; ⊤) e^(S_(ik))))";
    assert_eq!(latex(&[q, k, score, weights]), r"\begin{pmatrix}\frac{3}{4} & \frac{1}{4}\\\frac{1}{4} & \frac{3}{4}\end{pmatrix}");
    assert_eq!(latex(&[q, k, v, score, weights, "A=WV"]), want);
    assert_eq!(latex(&[q, k, v, "A= {softmax} (((QK^(T))/(sqrt(2))))V"]), want);
    assert!(told(&[q, k, v, "{attention} (Q,K,V,2)"]).contains("重み: 1/4, 3/4 / 出力 Σ_{j} W_{2j}V_{j} = (1, 6)"));
    assert!(told(&[q, k, v, "{attention} (Q,K,V,3)"]).contains("1 から 2 まで"));
    // 列ごとではなく、行ごと
    let s = "S= ⟦1,2;3,5⟧";
    is_true(&[s, "W_(ij)=((e^(S_(ij)))/(@sumset(k; ⊤) e^(S_(ik))))", "W-{softmax} (S)=O"]);
    is_false(&[s, "W_(ij)=((e^(S_(ij)))/(@sumset(k; ⊤) e^(S_(kj))))", "W-{softmax} (S)=O"]);
    // 全部に同じ数を足しても変わらないが、掛けると変わる
    is_true(&[s, "{softmax} (S+7 ⟦1,1;1,1⟧)= {softmax} (S)"]);
    is_false(&[s, "{softmax} (2S)= {softmax} (S)"]);
}

#[test]
fn large_scores_do_not_overflow() {
    // 1/(1 + e)
    let small = 1.0 / (1.0 + std::f64::consts::E);
    let s = "s=(1000,1001)";
    for row in ["((e^(s_1))/(e^(s_1)+e^(s_2)))", "((e^(s_1))/(@sum(k,1,2) e^(s_(k))))", "((exp (s_1))/( exp (s_1)+ exp (s_2)))"] {
        let v = answer(&[s, row]).1.unwrap();
        assert!((v - small).abs() < 1e-15, "{row}: {v}");
    }
    // 小さすぎる側・スライダーで足した数
    for c in [-1000.0, 0.0, 1000.0] {
        let v = answer(&[&format!("$c={c}"), "((e^(c))/(e^(c)+e^(c+1)))"]).1.unwrap();
        assert!((v - small).abs() < 1e-12, "{c}: {v}");
    }
    let v = answer(&["p= {softmax} (1000,1001)", "p_2"]).1.unwrap();
    assert!((v - (1.0 - small)).abs() < 1e-15);
    is_true(&["S= ⟦1000,0;0,1000⟧", "@sum(j,1,2) ((e^(S_(1j)))/(@sum(k,1,2) e^(S_(1k))))=1"]);
}

/// 今まで正しく答えていた行は変わらない
#[test]
fn neighbours_stay_right() {
    gives(&["((e^(2))/(e^(2)+e^(3)))"], r"\frac{e^{2}}{e^{2}+e^{3}}", 1.0 / (1.0 + std::f64::consts::E));
    gives(&["A= ⟦2,1;0,3⟧", "{lambda}_1(A)"], "3", 3.0);
    gives(&["A= ⟦1,2;3,4⟧", "A_21"], "3", 3.0);
    is_true(&["A= ⟦3,1;1,3⟧", "A_(ij)=A_(ji)"]);
    is_false(&["A= ⟦3,1;2,3⟧", "A_(ij)=A_(ji)"]);
    // 関数 σ(x,y) の σ_x は、偏微分のまま
    assert_eq!(latex(&["sigma (x,y)=x^(2)y", "{sigma_x}"]), latex(&["sigma (x,y)=x^(2)y", "{sigma}_(x)"]));
    // 数列の番号の n は、ベクトルでない
    gives(&["{sigma}_(n)=n^(2)", "{sigma}_3"], "9", 9.0);
}

/// 行列として使う $u\otimes v$ は $uv^{\mathsf T}$。成分を並べたベクトルとしての等式（クロネッカー積）も、そのまま
#[test]
fn dyads_act_as_matrices() {
    let u = "u=(1,2,3)";
    let v = "v=(4,5,6)";
    let kind = |rows: &[&str]| {
        let s = sheet(rows);
        format!("{}", s.kind(rows.len() - 1))
    };
    for (rows, right) in [
        (vec![u, v, "w=(1,0,1)", "(u⊗v)w=u(v*w)"], true),
        (vec![u, v, "w=(1,0,1)", "(u⊗v)w=v(u*w)"], false),
        (vec![u, v, "@tr (u⊗v)=u*v"], true),
        (vec![u, v, "@tr (u⊗v)=33"], false),
        (vec![u, v, "@det (u⊗v)=0"], true),
        (vec![u, v, "@det (u⊗v)=1"], false),
        (vec![u, v, "(u⊗v)^(T)=v⊗u"], true),
        (vec![u, v, "(u⊗v)^(T)=u⊗v"], false),
        (vec!["n=(1,0,0)", "H=I-2n⊗n", "H^(2)=I"], true),
        (vec!["n=(1,1,0)", "H=I-2n⊗n", "H^(2)=I"], false),
        (vec!["a=(1,2)", "b=(4,5)", "K=a⊗b", "@tr K=14"], true),
        (vec!["a=(1,2)", "b=(4,5)", "K=a⊗b", "@tr K=13"], false),
        (vec!["@tr ((1,2)⊗(4,5))=14"], true),
        (vec!["@tr ((1,2)⊗(4,5))=10"], false),
        // ベクトルのまま: 左からの行列・内積
        (vec!["C=⟦1,0,0,0;0,1,0,0;0,0,0,1;0,0,1,0⟧", "a=(0,1)", "b=(1,0)", "C(a⊗b)=a⊗a"], true),
        (vec!["C=⟦1,0,0,0;0,1,0,0;0,0,0,1;0,0,1,0⟧", "a=(0,1)", "b=(1,0)", "C(a⊗b)=a⊗b"], false),
        (vec!["A=⟦1,2;3,4⟧", "B=⟦0,1;1,1⟧", "a=(1,2)", "b=(4,5)", "(A⊗B)(a⊗b)=(Aa)⊗(Bb)"], true),
        (vec!["A=⟦1,2;3,4⟧", "B=⟦0,1;1,1⟧", "a=(1,2)", "b=(4,5)", "(A⊗B)(a⊗b)=(Ba)⊗(Ab)"], false),
    ] {
        let k = kind(&rows);
        assert!(k.contains(if right { "成り立つ" } else { "成り立たない" }), "{rows:?}: {k}");
    }
}
