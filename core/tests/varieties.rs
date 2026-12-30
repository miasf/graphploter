//! 複素数の座標が 2 つ以上ある零点の集合を、代数と幾何の両方から調べる行（`core/src/varieties.rs`）。
//!
//! 文は `latexToSetText` の出力。答えは手計算。真の行には、式・係数・名前・次元を変えた偽の行を置く。`…_right` は、直す前から正しかった行。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::scene::Scene;
use num_complex::Complex64;

struct Read {
    kind: String,
    exact: String,
    scene: Option<Scene>,
}

/// 前の行は ` ; ` で区切り、`$a=2` はスライダー。`dims` 次元の画面で読む
fn read_in(line: &str, dims: usize, settings: &str) -> Read {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
    }
    let mut own = [rows.pop().unwrap().to_string()];
    let all = rows.iter().map(|r| r.to_string()).chain([own[0].clone()]).collect::<Vec<_>>().join("\n");
    let _defs = match graph_core::generic::install(&all, &mut own, &params) {
        Ok(d) => d,
        Err(e) => return Read { kind: format!("誤り: {e}"), exact: String::new(), scene: None },
    };
    let space = if dims == 3 { Space::standard() } else { Space::basic(dims, [0, 1, 2], vec![0.0; dims]) };
    let (kind, scene) = match graph_core::views::look(&own[0], &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], dims == 2, settings) {
        Ok(l) => (l.kind, if let Plot::Scene(s) = l.plot { Some(*s) } else { None }),
        Err(e) => (format!("誤り: {e}"), None),
    };
    let r = graph_core::exact::evaluate(&own[0], &params);
    Read { kind, exact: if matches!(r.outcome, Outcome::Found(_)) { r.latex } else { String::new() }, scene }
}

fn said(line: &str) -> String {
    let r = read_in(line, 3, "line=true");
    format!("{}{}", r.kind, r.scene.map_or(String::new(), |s| s.notes.join(" / ")))
}

fn decided(yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    for (list, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for r in list {
            let got = said(r);
            if !got.starts_with(want) {
                wrong.push(format!("{r}\n   {got} ≠ {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 行の文に、どの語も入っている
fn tells(list: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (r, words) in list {
        let got = said(r);
        for w in *words {
            if !got.contains(w) {
                wrong.push(format!("{r}\n   {got}\n   に「{w}」が無い"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---------------------------------------------------------------------------
// 1. 既約と成分
// ---------------------------------------------------------------------------

#[test]
fn irreducible_over_each_field() {
    decided(
        &[
            "z^(2)+w^(2) は ℝ[z,w] で既約", "z^(2)+w^(2) は ℂ[z,w] で可約", "z^(2)+w^(2)-1 は ℂ[z,w] で既約", "z^(3)-w^(2) は ℂ[z,w] で既約", "z^(2)w-w^(3) は ℚ[z,w] で可約",
            "z^(2)-2w^(2) は ℚ[z,w] で既約", "x^(3)-2y^(3) は ℚ[x,y] で既約", "x^(2)+y^(2)+z^(2) は ℂ[x,y,z] で既約", "z^(4)+4w^(4) は ℚ[z,w] で可約",
            "z^(4)+w^(4) は ℚ[z,w] で既約", "xy-1 は ℂ[x,y] で既約", "iz^(2)+w は ℂ[z,w] で既約", "g(z,w)=z^(3)-w^(2) ; g は ℂ[z,w] で既約", "x^(2)+1 は ℂ @gauss(x) で可約",
            "z^(2)+w^(2) は ℂ 上既約ではない", "z^(2)+w^(2) は既約", "$q=0 ; z^(2)+w^(2)+q は ℝ[z,w] で既約",
        ],
        &[
            "z^(2)+w^(2) は ℂ[z,w] で既約", "z^(2)+w^(2) は ℝ[z,w] で可約", "z^(2)-w^(2) は ℂ[z,w] で既約", "z^(2)w-w^(3) は ℚ[z,w] で既約", "z^(2)-2w^(2) は ℝ[z,w] で既約",
            "x^(3)-2y^(3) は ℝ[x,y] で既約", "x^(2)+y^(2)+2xy は ℝ[x,y] で既約", "z^(4)+w^(4) は ℝ[z,w] で既約", "xy は ℂ[x,y] で既約", "2x^(2)+2y^(2) は ℤ[x,y] で既約",
            "x^(2)-2 は ℚ @gauss(x) で可約", "g(z,w)=z^(3)-zw^(2) ; g(z,w) は ℂ[z,w] で既約", "$q=1 ; z^(2)+w^(2)-q は ℂ[z,w] で可約",
        ],
    );
    tells(&[
        ("z^(2)+w^(2) は ℝ[z,w] で既約", &["ℂ の上では可約 (z + iw)(z − iw)", "ℚ の上では既約"]),
        ("z^(2)-2w^(2) は ℚ[z,w] で既約", &["(z + √2w)(z − √2w)"]),
        ("z^(2)w-w^(3) は ℂ[z,w] で既約", &["w(z + w)(z − w)"]),
        ("x^(3)-2y^(3) は ℚ[x,y] で既約", &["ℝ の上では 2 個", "ℂ の上では 3 個"]),
        ("iz^(2)+w は ℝ[z,w] で既約", &["誤り: 係数に ℝ の元でない数があります"]),
        ("z^(2)+w^(2) は既約", &["体が書いていないので、ℚ の上で"]),
    ]);
}

#[test]
fn zero_sets_equal_unions_of_images() {
    decided(
        &[
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄=⦃(t,t)∣t∈ℂ⦄∪⦃(t,-t)∣t∈ℂ⦄",
            "⦃(t,t)∣t∈ℂ⦄ ⊂ ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄",
            "⦃(t,t)∣t∈ℂ⦄ ⊊ ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄≠⦃(t,t)∣t∈ℂ⦄",
            "⦃(u,v)∣((u,v)∈ℂ^(2))∧(uv=0)⦄=⦃(s,0)∣s∈ℂ⦄∪⦃(0,s)∣s∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄=⦃(t^(2),t^(3))∣t∈ℂ⦄",
            // t² が ℂ の全部を動くので、同じ曲線
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄=⦃(t^(4),t^(6))∣t∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)=w^(3)+w^(2))⦄=⦃(t^(3)-t,t^(2)-1)∣t∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄=⦃(t,((1)/(t)))∣t∈ℂ∖⦃0⦄⦄",
            "⦃(a,b,c)∣((a,b,c)∈ℂ^(3))∧(a^(2)=b^(2))⦄=⦃(s,s,t)∣s,t∈ℂ⦄∪⦃(s,-s,t)∣s,t∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=2w^(3))⦄=⦃(z,w)∣((z,w)∈ℂ^(2))∧(4w^(3)=2z^(3))⦄",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)=w^(2))⦄ ; L= ⦃(t,t)∣t∈ℂ⦄ ; M= ⦃(t,-t)∣t∈ℂ⦄ ; V=L∪M",
            "F(z,w)=z^(2)+w^(2) ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(F(z,w)=0)⦄=⦃t(1,i)∣t∈ℂ⦄∪⦃t(1,-i)∣t∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z=±w)⦄=⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)=w^(2))⦄",
            "⦃(z,w)∣z,w∈ℂ, z^(2)-w^(2)=0⦄=⦃(t,t)∣t∈ℂ⦄∪⦃(t,-t)∣t∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄∩⦃(z,w)∣((z,w)∈ℂ^(2))∧(z=1)⦄=⦃(1,1),(1,-1)⦄",
            "⦃t(1,i)∣t∈ℂ⦄∩⦃t(1,-i)∣t∈ℂ⦄=⦃(0,0)⦄",
            "⦃t(-i,1)∣t∈ℂ⦄ ⊊ℂ^(2)",
        ],
        &[
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄=⦃(t,t)∣t∈ℂ⦄",
            "⦃(u,v)∣((u,v)∈ℂ^(2))∧(uv=0)⦄=⦃(s,0)∣s∈ℂ⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄=⦃(t^(3),t^(2))∣t∈ℂ⦄",
            // 尖点 (0,0) だけが抜ける
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄=⦃(t^(2),t^(3))∣t∈ℂ∖⦃0⦄⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄=⦃(t,((1)/(t)))∣t∈ℂ, t≠0, t≠1⦄",
            // 有理式の表示では (−1, 0) が t → ∞ の先にある
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄=⦃(((1-t^(2))/(1+t^(2))),((2t)/(1+t^(2))))∣t∈ℂ⦄",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)=w^(2))⦄ ; L= ⦃(t,t)∣t∈ℂ⦄ ; V=L",
            "⦃t(1,i)∣t∈ℂ⦄∩⦃t(1,i)∣t∈ℂ⦄=⦃(0,0)⦄",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄∩⦃(z,w)∣((z,w)∈ℂ^(2))∧(z=1)⦄=⦃(1,1)⦄",
            "F(z,w)=z^(2)+w^(2) ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(F(z,w)=0)⦄=⦃t(1,i)∣t∈ℂ⦄",
        ],
    );
    tells(&[
        ("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=0)⦄=⦃(t,t)∣t∈ℂ⦄", &["反例: (−1, 1) は左にあって右にありません", "左の成分: z − w = 0 ／ z + w = 0"]),
        ("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄=⦃(((1-t^(2))/(1+t^(2))),((2t)/(1+t^(2))))∣t∈ℂ⦄", &["反例: (−1, 0)"]),
    ]);
}

// ---------------------------------------------------------------------------
// 2. 複素数の係数で張る集合
// ---------------------------------------------------------------------------

#[test]
fn complex_spans_and_kernels() {
    decided(
        &[
            "@ker ⟦1,i;i,-1⟧=⦃t(-i,1)∣t∈ℂ⦄", "⦃t(-i,1)∣t∈ℂ⦄={scalars} (ℂ) @span((1,i))", "⦃t(-i,1)∣t∈ℝ⦄ ⊂ @ker ⟦1,i;i,-1⟧", "@ker ⟦1,i,0;i,-1,0;0,0,1⟧=⦃t(-i,1,0)∣t∈ℂ⦄",
            "A= ⟦1,i;i,-1⟧ ; @ker A=⦃t(-i,1)∣t∈ℂ⦄", "B= ⟦1,i,0,0;0,0,1,-i;0,0,0,0;0,0,0,0⟧ ; @ker B=⦃s(-i,1,0,0)+t(0,0,i,1)∣s,t∈ℂ⦄",
            "@ker ⟦sqrt(2),1;2,sqrt(2)⟧=⦃t(1,- sqrt(2))∣t∈ℂ⦄", "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z+iw=0)⦄=⦃t(-i,1)∣t∈ℂ⦄",
            "⦃(1,0)+s(i,1)∣s∈ℂ⦄=⦃(z,w)∣((z,w)∈ℂ^(2))∧(z=1+iw)⦄", "⦃t(-i,1)∣t∈ℝ⦄=⦃2t(-i,1)∣t∈ℝ⦄", "⦃s(1,i)+t(i,-1)∣s,t∈ℝ⦄={scalars} (ℂ) @span((1,i))",
        ],
        &[
            "@ker ⟦1,i;i,-1⟧=⦃t(i,1)∣t∈ℂ⦄", "⦃t(-i,1)∣t∈ℂ⦄={scalars} (ℂ) @span((1,-i))", "@ker ⟦1,i;i,-1⟧ ⊂ ⦃t(-i,1)∣t∈ℝ⦄", "@ker ⟦1,i,0;i,-1,0;0,0,0⟧=⦃t(-i,1,0)∣t∈ℂ⦄",
            "B= ⟦1,i,0,0;0,0,1,-i;0,0,0,0;0,0,0,0⟧ ; @ker B=⦃s(-i,1,0,0)∣s∈ℂ⦄", "⦃(1,0)+s(i,1)∣s∈ℂ⦄=⦃(z,w)∣((z,w)∈ℂ^(2))∧(z=iw)⦄",
            "⦃t(-i,1)∣t∈ℝ⦄=⦃t(1,i)∣t∈ℝ⦄", "⦃s(1,i)∣s∈ℝ⦄={scalars} (ℂ) @span((1,i))",
        ],
    );
}

/// 前は t(1,i) を t の呼び出しと読んで、どの点も入らないと答えていた
#[test]
fn members_of_scaled_vectors() {
    decided(
        &["(1,i)∈⦃t(1,i)∣t∈ℂ⦄", "(0,0)∈⦃t(1,i)∣t∈ℂ⦄", "(2,2i)∈⦃t(1,i)∣t∈ℂ⦄", "(1,i,3)∈⦃s(1,i,0)+t(0,0,1)∣s,t∈ℂ⦄", "L=⦃t(1,i)∣t∈ℂ⦄ ; (1,i)∈L", "(1,1)∉⦃t(1,i)∣t∈ℂ⦄"],
        &["(1,1)∈⦃t(1,i)∣t∈ℂ⦄", "(1,-i)∈⦃t(1,i)∣t∈ℂ⦄", "(1,1,3)∈⦃s(1,i,0)+t(0,0,1)∣s,t∈ℂ⦄", "L=⦃t(1,i)∣t∈ℂ⦄ ; (i,1)∈L"],
    );
}

#[test]
fn spans_were_right() {
    decided(&["@ker ⟦1,i;i,-1⟧ = {scalars} (ℂ) @span((1,i))", "(1,i)∈ @ker ⟦1,i;i,-1⟧"], &["{scalars} (ℝ) @span((1,i))={scalars} (ℂ) @span((1,i))"]);
    tells(&[("@ker ⟦1,i;i,-1⟧", &["span_ℂ{(1, i)}", "1 次元"]), ("$a=2 ; $b=0.5 ; A= ⟦a,1;1,b⟧ ; @ker A", &["span{(1, −2)}"])]);
}

// ---------------------------------------------------------------------------
// 3. 文字の入った行列
// ---------------------------------------------------------------------------

#[test]
fn kernels_split_by_the_letters() {
    tells(&[
        ("A= ⟦z,1;1,w⟧ ; @ker A", &["zw ≠ 1 なら {0}", "zw = 1 なら span{(1, −z)}"]),
        ("A= ⟦a,1;1,b⟧ ; @ker A", &["ab ≠ 1 なら {0}", "ab = 1 なら span{(1, −a)}"]),
        ("A= ⟦z,1;1,w⟧ ; @rank A", &["zw ≠ 1 なら 2", "zw = 1 なら 1"]),
        ("@dim @ker ⟦z,1;1,w⟧", &["zw ≠ 1 なら 0", "zw = 1 なら 1"]),
        ("M= ⟦z,w;0,z⟧ ; @ker M", &["z ≠ 0 なら {0}", "z = 0, w ≠ 0 なら span{(1, 0)}", "z = 0, w = 0 なら 全体"]),
        ("M= ⟦1,z;0,1⟧ ; @ker M", &["ker M = {0}（z がどんな値でも）"]),
        ("@ker ⟦1,z,z^(2);1,w,w^(2)⟧", &["z ≠ w なら span{(zw, −z − w, 1)}"]),
        ("@ker ⟦{lambda},1,0;0,{lambda},1;0,0,{lambda}⟧", &["λ ≠ 0 なら {0}", "λ = 0 なら span{(1, 0, 0)}"]),
        ("@ker ⟦a,b;b,a⟧", &["a = b, a ≠ 0 なら span{(1, −1)}", "a = −b, a ≠ 0 なら span{(1, 1)}"]),
        ("@ker ⟦z,1;1,w⟧ = @fracpart(0)", &["zw ≠ 1 なら成り立ち", "zw = 1 なら成り立ちません"]),
        // スライダーの値は入れてから
        ("$a=2 ; @ker ⟦a,1;1,w⟧", &["w = 1/2 なら span{(1, −2)}"]),
    ]);
}

// ---------------------------------------------------------------------------
// 4. 偏角だけの方程式
// ---------------------------------------------------------------------------

#[test]
fn angles_are_solved_exactly() {
    tells(&[
        ("⦃( theta , phi )∣(( theta , phi )∈[0,2 pi ]×[0,2 pi ])∧(1+e^(i theta)+e^(i phi)=0)⦄", &["有限集合（2 個", "(2π/3, 4π/3)", "(4π/3, 2π/3)"]),
        ("1+2e^(i theta)+2e^(i phi)=0, 0<= theta <=2 pi , 0<= phi <=2 pi", &["有限集合（2 個", "arccos(−1/4)"]),
        ("1+e^(i theta)+e^(i phi)=0, ( theta , phi )∈[0,2 pi ]×[0,2 pi ]", &["有限集合（2 個"]),
        ("⦃( {alpha} , {beta} )∣(( {alpha} , {beta} )∈[0,2 pi )×[0,2 pi ))∧(e^(i {alpha})+e^(i {beta})=i)⦄", &["(π/6, 5π/6)", "(5π/6, π/6)"]),
        // 端の 0 と 2π は、角としては同じ点
        ("⦃( theta , phi )∣(( theta , phi )∈[0,2 pi ]×[0,2 pi ])∧(e^(i theta)+e^(i phi)=2)⦄", &["角としては 1 個"]),
        ("⦃( theta , phi )∣(( theta , phi )∈[0,2 pi ]×[0,2 pi ])∧(e^(i theta)+e^(i phi)=3)⦄", &["空集合", "解はありません"]),
        // |1+u+v|² − 1 = (u+v)(1+u)(1+v)/(uv)
        ("⦃( theta , phi )∣(( theta , phi )∈[0,2 pi ]×[0,2 pi ])∧(abs(1+e^(i theta)+e^(i phi))=1)⦄", &["φ = π", "θ = π", "θ − φ = −π, π"]),
        ("⦃( {alpha} , {beta} , {gamma} )∣(( {alpha} , {beta} , {gamma} )∈[0,2 pi ]×[0,2 pi ]×[0,2 pi ])∧(1+e^(i {alpha})+e^(i {beta})+e^(i {gamma})=0)⦄", &["γ = π かつ α − β = −π, π", "3 個の直線"]),
        ("⦃( {alpha} , {beta} , {gamma} )∣(( {alpha} , {beta} , {gamma} )∈[0,2 pi )×[0,2 pi )×[0,2 pi ))∧(e^(i {alpha})+e^(i {beta})+3e^(i {gamma})=i)⦄", &["(3π/2, 3π/2, π/2) の 1 個"]),
        ("abs( ⦃( {alpha} , {beta} )∣(( {alpha} , {beta} )∈[0,2 pi )×[0,2 pi ))∧(1+2e^(i {alpha})+2e^(i {beta})=0)⦄ )", &["個数"]),
        // 範囲の無い等式は、確かめる等式のまま
        ("1+e^(i theta)+e^(i phi)=0", &["いつでも成り立つ式ではありません（偽）"]),
    ]);
    let list = "⦃( theta , phi )∣(( theta , phi )∈[0,2 pi )×[0,2 pi ))∧(1+e^(i theta)+e^(i phi)=0)⦄";
    decided(&[&format!("{list}=⦃(((2 pi)/(3)),((4 pi)/(3))),(((4 pi)/(3)),((2 pi)/(3)))⦄")], &[&format!("{list}=⦃(((2 pi)/(3)),((4 pi)/(3)))⦄")]);
    assert_eq!(read_in(&format!("abs( {list} )"), 3, "").exact, "2");
    assert_eq!(read_in(&format!("S= {list} ; abs(S)"), 3, "").exact, "2");
}

// ---------------------------------------------------------------------------
// 5. 折り返しと向き
// ---------------------------------------------------------------------------

#[test]
fn folds_have_three_sizes() {
    let d = "D=⦃(x,y)∣(x,y)∈[0,1]×[0,pi]⦄";
    let phi = "phi (u,v)=(u, sin v)";
    for (row, want) in [
        (format!("{phi} ; {d} ; @intset((x,y),(x,y)∈D; {{d_u}},{{d_v}})(@det D phi)"), "0"),
        (format!("{phi} ; {d} ; @intset((x,y),(x,y)∈D; {{d_u}},{{d_v}})(abs( @det D phi ))"), "2"),
        (format!("{phi} ; {d} ; {{area}} ( phi (D))"), "1"),
        (format!("{phi} ; @intset((u,v),0<=u<=1,0<=v<=pi; {{d_u}},{{d_v}})(@det D phi)"), "0"),
        (format!("{phi} ; @intset((u,v),0<=u<=1,0<=v<=pi; {{d_u}},{{d_v}})(abs( @det D phi ))"), "2"),
        (format!("{phi} ; abs( phi ([0,1]×[0, pi ]))"), "1"),
        ("F(x,y)=(x, sin y) ; @int(y,0,pi)(@int(x,0,1)(abs( @det DF)))".into(), "2"),
        ("G(s,t)=(s,t^(2)) ; {Area} (G([0,1]×[-1,1]))".into(), "1"),
        ("phi (u,v)=(v^(3)-3v,u) ; D=⦃(x,y)∣(x,y)∈[0,1]×[-2,2]⦄ ; {Area} ( phi (D))".into(), "4"),
        ("phi (u,v)=(2u,-3v) ; D=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄ ; @intset((x,y),(x,y)∈D; {d_u},{d_v})(@det D phi)".into(), "-6"),
    ] {
        assert_eq!(read_in(&row, 3, "").exact, want, "{row}");
    }
    tells(&[
        (&format!("{phi} ; {d} ; {{area}} ( phi (D))"), &["∬ det Dφ = 0", "∬ |det Dφ| = 2", "像の面積（重なりは 1 回）= 1", "折り返しがあります"]),
        ("phi (u,v)=(v^(3)-3v,u) ; D=⦃(x,y)∣(x,y)∈[0,1]×[-2,2]⦄ ; {Area} ( phi (D))", &["∬ det Dφ = −4", "∬ |det Dφ| = 12"]),
        ("phi (u,v)=(2u,-3v) ; D=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄ ; @intset((x,y),(x,y)∈D; {d_u},{d_v})(@det D phi)", &["折り返しも重なりもない"]),
    ]);
    decided(&[&format!("{phi} ; {d} ; {{Area}} ( phi (D))=1")], &[&format!("{phi} ; {d} ; {{Area}} ( phi (D))=2")]);
}

// ---------------------------------------------------------------------------
// 6. 殻で切る
// ---------------------------------------------------------------------------

fn shell(f: &str, square: &str) -> Read {
    read_in(&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧({f}, abs(z)^(2)+ abs(w)^(2)={square})⦄"), 4, "line=true")
}

#[test]
fn shells_say_where_the_count_changes() {
    for (f, square, count, table) in [
        // ρ² = 1 は、実の円 x² + y² = 1
        ("z^(2)+w^(2)=1", "4", "成分の数: 2 本", "ρ < 1 で空 ／ ρ = 1 で円 1 つ ／ ρ > 1 で 2 本"),
        ("z^(2)+w^(2)=1", "1", "成分の数: 円 1 つ", "ρ = 1 で円 1 つ"),
        ("z^(2)+w^(2)=1", "((1)/(4))", "成分の数: 0 本。球面は曲線と交わりません（厳密）", "ρ < 1 で空"),
        ("z^(2)-w^(2)=1", "1", "成分の数: 円 1 つ", "ρ < 1 で空 ／ ρ = 1 で円 1 つ ／ ρ > 1 で 2 本"),
        // |z|² + 1/|z|² ≥ 2
        ("zw=1", "1", "成分の数: 0 本。", "ρ < √2 で空 ／ ρ = √2 で円 1 つ ／ ρ > √2 で 2 本"),
        ("zw=1", "2", "成分の数: 円 1 つ", "ρ = √2 で円 1 つ"),
        ("zw=1", "4", "成分の数: 2 本", "ρ > √2 で 2 本"),
        // 最小は 5 点 (e^{2πik/3}, 0) と (0, ±1)。x² + 1 − x³ の停留点 x = 2/3 で ρ² = 31/27。
        // 種数 1・無限遠点 1 個でオイラー標数は −1 = 5 − 6
        ("z^(3)+w^(2)=1", "4", "成分の数: 1 本", "ρ = 1 で点 5 個 ／ 1 < ρ < √93/9 で 5 本 ／ ρ = √93/9 で曲線が 6 点で交わり、5 本から 1 本に変わる"),
        ("z^(3)+w^(3)=1", "4", "成分の数: 3 本", "2^(1/6) で曲線が 9 点で交わり、6 本から 3 本に変わる"),
        // 楕円: 近いほうの頂点 (0, ±1/2)。遠いほうの頂点 (±1, 0) では、本数は同じだが曲線が交わる
        ("z^(2)+4w^(2)=1", "1", "成分の数: 曲線が 2 点で交わる（前後とも 2 本）", "ρ = 1/2 で点 2 個"),
        ("z^(2)+4w^(2)=1", "((1)/(9))", "成分の数: 0 本。", "ρ < 1/2 で空"),
    ] {
        let r = shell(f, square);
        let s = r.scene.expect("図");
        assert!(s.notes[0].starts_with(count), "{f} {square}: {}", s.notes[0]);
        assert!(s.notes.iter().any(|n| n.contains(table)), "{f} {square}: {:?}", s.notes);
        if count.contains("円") {
            // 半径 ρ の円: 線 1 本
            assert_eq!(s.lines.len(), 1);
        }
    }
    // 絶対値だけの条件は、曲線とは違う 3 次元の集合
    let r = read_in("⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z^(2)+w^(2))=1)⦄", 4, "line=true");
    assert!(r.kind.contains("実の次元が 3 の集合"), "{}", r.kind);
    // 半径を決めていない行は、表そのもの
    tells(&[("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1, abs(z)^(2)+ abs(w)^(2)= rho ^(2))⦄", &["ρ < 1 で空 ／ ρ = 1 で円 1 つ ／ ρ > 1 で 2 本"])]);
}

// ---------------------------------------------------------------------------
// 7. 法線と接錐
// ---------------------------------------------------------------------------

#[test]
fn gradients_and_cones() {
    for (row, want) in [
        ("H(z,w)=z^(2)+w^(2)-1 ; @grad Re H(1,0)", r"\left(2,0,0,0\right)"),
        // H_w = 2w = 2i: ∇Im H = (Im H_z, Re H_z, Im H_w, Re H_w) = (0, 0, 2, 0)
        ("H(z,w)=z^(2)+w^(2)-1 ; @grad Im H(0,i)", r"\left(0,0,2,0\right)"),
        ("H(z,w)=z^(2)-w^(3) ; @grad Re H(1,1)* @grad Re H(1,1)", "13"),
        // 実数の文字の、値が複素数の関数（前は 0 と答えていた）
        ("F(x,y)=x^(2)+iy ; @grad Re F(1,0)", r"\left(2,0\right)"),
        ("H(z,w)=z^(2)-w^(3) ; @lim(t,0) ((H(tz,tw))/(t^(2)))", "z^{2}"),
    ] {
        assert_eq!(read_in(row, 3, "").exact, want, "{row}");
    }
    decided(
        &["H(z,w)=z^(2)-w^(3) ; @grad Re H(1,1)* @grad Im H(1,1)=0", "H(z,w)=z^(2)-w^(3) ; @lim(t,0) ((H(tz,tw))/(t^(2)))=z^(2)"],
        &["H(z,w)=z^(2)-w^(3) ; @grad Re H(1,1)* @grad Im H(1,1)=1"],
    );
    tells(&[
        ("H(z,w)=z^(2)-w^(3) ; @grad Re H(0,0)", &["dH = 0", "法平面を張りません"]),
        ("H(z,w)=z^(2)+w^(2)-1 ; @grad Re H(1,0)", &["dH ≠ 0", "法平面（2 次元）を張ります"]),
        ("H(z,w)=z^(2)-w^(3) ; @lim(t,0) ((H(tz,tw))/(t^(3)))", &["極限はありません", "一番低い次数の部分は z²"]),
    ]);
}

/// 見せ方の並びの、既約な成分・法線・接錐
#[test]
fn pictures_of_components_normals_and_cones() {
    let row = |f: &str, mode: &str| read_in(&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧({f}=0)⦄"), 4, mode).scene.expect("図");
    let s = row("z^(2)w-w^(3)", "cz=parts");
    // 成分ごとに違う色
    let mut tones: Vec<u8> = s.fills.iter().map(|l| l.tone).collect();
    tones.dedup();
    assert_eq!(tones, [1, 2, 3], "{:?}", s.notes);
    assert!(s.notes[0].contains("3 個"));
    assert_eq!(row("z^(2)+w^(2)-1", "cz=parts").fills.len(), 1);
    // 係数が平方根で書けない成分も描く
    assert_eq!(row("z^(3)-2w^(3)", "cz=parts").fills.len(), 3);

    let s = row("z^(2)+w^(2)-1", "cz=normal\nczx=1\nczy=0\nczu=0\nczv=0");
    assert_eq!(s.arrows.len(), 2);
    assert!(s.notes.iter().any(|n| n.contains("∇Re F = (2, 0, 0, 0), ∇Im F = (0, 2, 0, 0)")), "{:?}", s.notes);
    let s = row("z^(2)-w^(3)", "cz=normal\nczx=0\nczy=0\nczu=0\nczv=0");
    assert!(s.arrows.is_empty() && s.notes.iter().any(|n| n.contains("法平面を張らない")), "{:?}", s.notes);

    let s = row("z^(2)-w^(2)+z^(3)", "cz=cone\ncze=0.2");
    assert_eq!(s.fills.len(), 2);
    assert!(s.notes[0].contains("d = 2") && s.notes[0].contains("z² − w²"), "{:?}", s.notes);
    assert!(row("z^(2)+w^(2)-1", "cz=cone").notes[0].contains("原点は零点の集合の点ではありません"));
}

/// 階数を小数で決めた行は、使ったしきい値を書く。分数で正確に決めた行には書かない
#[test]
fn ranks_by_decimals_state_the_threshold() {
    let how = "最大の特異値の 10⁻⁹ 倍以下の特異値を 0 とみなす";
    tells(&[
        ("@ker(⟦pi,1;pi^(2),pi⟧)", &["ker A = span{", how]),
        ("@rank(⟦pi,1;pi^(2),pi⟧)", &["rank = 1（", how]),
        ("@rank(⟦sqrt(2),1;1,sqrt(3)⟧)", &["rank = 2（", how]),
    ]);
    for r in ["@ker(⟦2,1;1,0.5⟧)", "$a=2 ; @rank(⟦a,1;1,a⟧)", "$a=2 ; @ker(⟦a,1;4,a⟧)"] {
        assert!(!said(r).contains("とみなす"), "{r}: {}", said(r));
    }
}
