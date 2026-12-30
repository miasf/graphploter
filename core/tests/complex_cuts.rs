//! 複素数の座標が 2 つ以上ある方程式と写像を、切り方・閉路・計量・変数の役目を変えて調べる行（`core/src/views/complex_cuts.rs`・`braids/circuits.rs`・`braids/lifts.rs`）。
//!
//! 文は `latexToSetText` の出力。答えは手計算。真の行には、角・式・向き・順番を変えた偽の行を置く

#[path = "common/view.rs"]
#[allow(dead_code)]
mod view;

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use num_complex::Complex64;

/// 前の行は ` ; ` で区切り、`$theta=0.7` はスライダー。種類の文と絵
fn read(line: &str, dims: usize) -> (String, Option<Scene>) {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
    }
    let mut own = [rows.pop().unwrap().to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return (format!("誤り: {e}"), None),
    };
    let space = if dims == 3 { Space::standard() } else { Space::basic(dims, [0, 1, 2], vec![0.0; dims]) };
    match graph_core::views::look(&own[0], &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], dims == 2, "line=true") {
        Ok(l) => {
            let over = l.over.iter().flat_map(|s| s.notes.clone()).collect::<Vec<_>>().join(" / ");
            let scene = if let Plot::Scene(s) = l.plot { Some(*s) } else { None };
            (format!("{} {} {over}", l.kind, scene.as_ref().map_or(String::new(), |s| s.notes.join(" / "))), scene)
        }
        Err(e) => (format!("誤り: {e}"), None),
    }
}

fn decided(yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    for (list, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for r in list {
            let got = read(r, 3).0;
            if !got.starts_with(want) {
                wrong.push(format!("{r}\n   {got} ≠ {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 行の文に、どの語も入っている
fn tells(dims: usize, list: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (r, words) in list {
        let got = read(r, dims).0;
        for w in *words {
            if !got.contains(w) {
                wrong.push(format!("{r}\n   {got}\n   に「{w}」が無い"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 回した実平面。$e^{2i\theta}(s^2+t^2)=1$ は、$\sin2\theta\ne0$ なら $s^2+t^2=0$ と $0=1$ に分かれて空
#[test]
fn turned_real_planes() {
    decided(
        &[
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(is,it)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i((pi)/(3)))s,e^(i((pi)/(3)))t)∣s,t∈ℝ⦄=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "$theta=1.5707963267948966 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=-1)⦄∩⦃(s,t)∣s,t∈ℝ⦄=∅",
            "$theta=0 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄≠∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄∩⦃(is,it)∣s,t∈ℝ⦄=⦃(0,0)⦄",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=⦃(0,0)⦄",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; P= ⦃(is,it)∣s,t∈ℝ⦄ ; V∩P=∅",
            "⦃(x,y,z)∣((x,y,z)∈ℂ^(3))∧(x^(2)+y^(2)+z^(2)=1)⦄∩⦃(is,it,iu)∣s,t,u∈ℝ⦄=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)+z=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)+w^(3)=1)⦄∩⦃(s,0)∣s∈ℝ⦄=⦃(1,0)⦄",
            "theta =((pi)/(2)) ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; P= ⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄ ; theta =((pi)/(2)) ; V∩P=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩iℝ^(2)=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩e^(i theta)ℝ^(2)=∅",
        ],
        &[
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(s,t)∣s,t∈ℝ⦄=∅",
            "$theta=0 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "$theta=3.141592653589793 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=-1)⦄∩⦃(is,it)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃(s,it)∣s,t∈ℝ⦄=∅",
            "$theta=0 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=1)⦄∩⦃(is,it)∣s,t∈ℝ⦄=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄∩⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄=∅",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; P= ⦃(s,t)∣s,t∈ℝ⦄ ; V∩P=∅",
            "⦃(x,y,z)∣((x,y,z)∈ℂ^(3))∧(x^(2)+y^(2)+z^(2)=1)⦄∩⦃(s,t,u)∣s,t,u∈ℝ⦄=∅",
            "$theta=0.7 ; ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄∩⦃(e^(i theta)s,e^(-i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄∩⦃(e^(i theta)s,e^(-i theta)t)∣s,t∈ℝ⦄=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=2)⦄∩⦃(s,0)∣s∈ℝ⦄=∅",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; P= ⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄ ; theta = pi ; V∩P=∅",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩ℝ^(2)=∅",
        ],
    );
}

/// 引き戻した集合 $\{(s,t)\in\mathbb R^2\mid F(e^{i\theta}s,e^{i\theta}t)=0\}$ も同じ答え
#[test]
fn pulled_back_sets() {
    decided(
        &[
            "⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧((is)^(2)+(it)^(2)=1)⦄=∅",
            "⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧((e^(i((pi)/(4)))s)^(2)+(e^(i((pi)/(4)))t)^(2)=1)⦄=∅",
            "$theta=0.7 ; ⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧((e^(i theta)s)^(2)+(e^(i theta)t)^(2)=1)⦄=∅",
            "$theta=0.7 ; F(z,w)=z^(3)-w^(2) ; ⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧(F(e^(i theta)s,e^(i theta)t)=0)⦄=⦃(0,0)⦄",
            "⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧((e^(i((pi)/(4)))s)(e^(i((pi)/(4)))t)=1)⦄=∅",
            "⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧((x+iy)^(2)=2i)⦄=⦃(1,1),(-1,-1)⦄",
            "$theta=0 ; @exists(s) @exists(t) (e^(i theta)s)^(2)+(e^(i theta)t)^(2)=1",
            "$theta=0.7 ; @forall(s) @forall(t) (e^(i theta)s)^(2)+(e^(i theta)t)^(2)≠1",
        ],
        &[
            "⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧((is)^(2)+(it)^(2)=-1)⦄=∅",
            "$theta=0.7 ; F(z,w)=z^(3)-w^(2) ; ⦃(s,t)∣((s,t)∈[-∞,∞]×[-∞,∞])∧(F(e^(i theta)s,e^(i theta)t)=0)⦄=⦃(1,1)⦄",
            "⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧((x+iy)^(2)=2i)⦄=⦃(1,1)⦄",
            "$theta=0.7 ; @exists(s) @exists(t) (e^(i theta)s)^(2)+(e^(i theta)t)^(2)=1",
        ],
    );
}

/// 点 $p$・向き $v$ の複素の直線。$v=(1,i)$ は $z^2+w^2$ の部分が 0 なので、次数が落ちる
#[test]
fn complex_lines() {
    decided(
        &[
            "F(z,w)=z^(2)+w^(2)-1 ; p=(0,0) ; v=(1,i) ; ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄=∅",
            "F(z,w)=z^(2)+w^(2)-1 ; p=(1,1) ; v=(1,i) ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄ )=1",
            "F(z,w)=z^(2)+w^(2)-1 ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(1+ {lambda} ,1+i {lambda} )=0)⦄ )=1",
            "F(z,w)=z^(2)+w^(2)-1 ; p=(1,1) ; v=(1,1) ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄ )=2",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃{lambda} (1,i)∣{lambda} ∈ℂ⦄=∅",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; L= ⦃(1,1)+ {lambda} (1,i)∣{lambda} ∈ℂ⦄ ; abs(V∩L)=1",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; L= ⦃(1,0)+ {lambda} (0,1)∣{lambda} ∈ℂ⦄ ; V∩L=⦃(1,0)⦄",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)+w^(3)=1)⦄ ; L= ⦃{lambda} (1,1)∣{lambda} ∈ℂ⦄ ; abs(V∩L)=3",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)+w^(3)=1)⦄ ; L= ⦃{lambda} (1,-1)∣{lambda} ∈ℂ⦄ ; V∩L=∅",
            "F(z,w)=z^(2)+w^(2)-1 ; p=(2,0) ; v=( cos theta , sin theta ) ; theta =((pi)/(6)) ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄ )=1",
            "$theta=0.5235987755982988 ; F(z,w)=z^(2)+w^(2)-1 ; p=(2,0) ; v=( cos theta , sin theta ) ; ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄=⦃- sqrt(3)⦄",
        ],
        &[
            "F(z,w)=z^(2)+w^(2)-1 ; p=(1,1) ; v=(1,i) ; ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄=∅",
            "F(z,w)=z^(2)+w^(2)-1 ; p=(1,1) ; v=(1,i) ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄ )=2",
            "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄∩⦃{lambda} (1,2i)∣{lambda} ∈ℂ⦄=∅",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; L= ⦃(1,1)+ {lambda} (1,i)∣{lambda} ∈ℂ⦄ ; abs(V∩L)=2",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; L= ⦃(1,0)+ {lambda} (0,1)∣{lambda} ∈ℂ⦄ ; V∩L=⦃(0,1)⦄",
            "F(z,w)=z^(2)+w^(2)-1 ; p=(2,0) ; v=( cos theta , sin theta ) ; theta =((pi)/(4)) ; abs( ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄ )=1",
        ],
    );
}

/// 入力ごとの出力の個数。$z^3-3z=w$ は $w=\pm2$ で重根
#[test]
fn inputs_and_outputs() {
    decided(
        &[
            "@forall(w∈ℂ∖⦃0⦄) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=2",
            "@forall(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )<=2",
            "@exists(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=1",
            "@forall(w∈ℂ∖⦃2,-2⦄) abs( ⦃z∣(z∈ℂ)∧(z^(3)-3z=w)⦄ )=3",
            "@forall(z∈ℂ) abs( ⦃w∣(w∈ℂ)∧(w=e^(z))⦄ )=1",
            "@forall(z∈ℂ) abs( ⦃w∣(w∈ℂ)∧(w^(2)=e^(z))⦄ )=2",
            "z=-4 ; ⦃w∣(w∈ℂ)∧(w^(2)=z)⦄=⦃2i,-2i⦄",
            "w=0 ; ⦃z∣(z∈ℂ)∧(e^(z)=w)⦄=∅",
            "w=1+i ; abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=2",
            "@forall(w) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )>=1",
            "@forall(w) abs( ⦃z∣(z∈ℂ)∧(z^(2)+1=iw)⦄ )=2",
            "$a=2 ; @forall(w∈ℂ∖⦃0⦄) abs( ⦃z∣(z∈ℂ)∧(e^(az)=w)⦄ )>=5",
            "@forall(w∈ℂ∖⦃0⦄) abs( ⦃z∣(z∈ℂ)∧(e^(2 pi iz)=w)⦄ )>=5",
            "@forall(w∈ℂ^(×)) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=2",
        ],
        &[
            "@forall(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=2",
            "@exists(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(2)=w)⦄ )=3",
            "@forall(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(3)-3z=w)⦄ )=3",
            "@forall(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(e^(z)=w)⦄ )>=1",
            "z=-4 ; ⦃w∣(w∈ℂ)∧(w^(2)=z)⦄=⦃2,-2⦄",
            "w=1 ; ⦃z∣(z∈ℂ)∧(e^(z)=w)⦄=∅",
            "@forall(w∈ℂ) abs( ⦃z∣(z∈ℂ)∧(z^(2)+1=iw)⦄ )=2",
        ],
    );
}

/// 閉路に沿った根の置換。$w^3=z$ は $z=1$ から 1 周で 120° 回る。$w^3-3w=z$ の 2 つの互換は可換でない
#[test]
fn permutations_along_loops() {
    decided(
        &[
            "w^(3)=z ; {gamma} (t)=e^(it) ; {sigma_gamma} =(1 2 3)",
            "w^(3)=z ; {gamma} (t)=e^(-it) ; {Mon} ( {gamma} )=(1 3 2)",
            "w^(3)=z ; {gamma} (t)=e^(it) ; {Mon} ( {gamma} ^(-1))=(1 3 2)",
            "w^(2)=z ; {gamma} (t)= @cases(e^(it),0<=t<=2 pi) ; {Mon} ( {gamma} )=(1 2)",
            "w^(2)=z ; {gamma} (t)= @cases(e^(it),0<=t<=4 pi) ; {Mon} ( {gamma} )=e",
            "w^(4)=z ; {gamma} (t)=e^(it) ; {sigma_gamma} ^(2)=(1 3)(2 4)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; abs( @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) )=6",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {sigma}_({gamma}_1 {gamma}_2)= {sigma}_({gamma}_2) {sigma}_({gamma}_1)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {sigma}_(( {gamma}_1 {gamma}_2)^(-1))=( {sigma}_({gamma}_1 {gamma}_2))^(-1)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {sigma}_1= {sigma}_({gamma}_1) ; {sigma}_2= {sigma}_({gamma}_2) ; abs( @dot({sigma}_1,{sigma}_2) )=6",
            "w^(3)=z(z-1) ; {gamma}_1(t)=((1)/(2))e^(it) ; {gamma}_2(t)=1-((1)/(2))e^(it) ; {sigma}_({gamma}_1) {sigma}_({gamma}_2)= {sigma}_({gamma}_2) {sigma}_({gamma}_1)",
            "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(w^(3)-3w=z)⦄ ; {gamma}_1(t)=2-2e^(it) ; {sigma}_({gamma}_1)=(1 3)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) =S_3",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; abs( @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) )=3!",
        ],
        &[
            "w^(3)=z ; {gamma} (t)=e^(it) ; {sigma_gamma} =(1 3 2)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {sigma}_({gamma}_1) {sigma}_({gamma}_2)= {sigma}_({gamma}_2) {sigma}_({gamma}_1)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; abs( @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) )=3",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {sigma}_({gamma}_1 {gamma}_2)= {sigma}_({gamma}_1) {sigma}_({gamma}_2)",
            "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; {rho}:{pi}_1(ℂ∖⦃-2,2⦄,0)→S_3 ; rho ( {gamma}_1) rho ( {gamma}_2)= rho ( {gamma}_2) rho ( {gamma}_1)",
            "w^(3)=z(z-1) ; {gamma}_1(t)=((1)/(2))e^(it) ; {gamma}_2(t)=1-((1)/(2))e^(it) ; abs( @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) )=6",
            "w^(3)=z(z-1) ; {gamma}_1(t)=((1)/(2))e^(it) ; {gamma}_2(t)=1-((1)/(2))e^(it) ; @dot({sigma}_({gamma}_1),{sigma}_({gamma}_2)) =S_3",
        ],
    );
}

/// 続けた根 $W(t)$ の定義の式。$W(t)=e^{it/2}$ は $2\pi$ で $-1$、$4\pi$ で元に戻る
#[test]
fn continued_roots() {
    decided(
        &[
            "{gamma} (t)=e^(it) ; W(t)^(2)= {gamma} (t) ; W(0)=1 ; W(2 pi )=-1",
            "{gamma} (t)=e^(it) ; W(t)^(2)= {gamma} (t),W(0)=1 ; W(4 pi )=1",
            "W(t)^(3)=e^(it),W(0)=1 ; W(2 pi )=e^(((2 pi i)/(3)))",
        ],
        &[
            "{gamma} (t)=e^(it) ; W(t)^(2)= {gamma} (t) ; W(0)=1 ; W(2 pi )=1",
            "{gamma} (t)=e^(it) ; W(t)^(2)= {gamma} (t),W(0)=-1 ; W(2 pi )=-1",
            "W(t)^(3)=e^(it),W(0)=1 ; W(2 pi )=e^(-((2 pi i)/(3)))",
        ],
    );
}

/// 引き戻した計量。$\lvert F'(z)\rvert^2=1+\lvert2z\rvert^2$
#[test]
fn pulled_back_metrics() {
    decided(
        &[
            "F(z)=(z,z^(2)) ; abs(dF)^(2)=(1+4 abs(z)^(2)) abs(dz)^(2)",
            "F(z)=(z,z^(2)) ; @norm(dF) ^(2)=(1+4 abs(z)^(2)) abs(dz)^(2)",
            "F(z)=(z,z^(2)) ; F^(∗)g=(1+4 abs(z)^(2)) abs(dz)^(2)",
            "F(z)=(z,z^(3)) ; ds^(2)=(1+9 abs(z)^(4)) abs(dz)^(2)",
            "G(s)=(s,s^(2),is) ; abs(dG)^(2)=(2+4 abs(s)^(2)) abs(ds)^(2)",
            "G(s)=(s,e^(s)) ; abs(dG)^(2)=(1+ abs(e^(s))^(2)) abs(ds)^(2)",
        ],
        &[
            "F(z)=(z,z^(2)) ; abs(dF)^(2)=(1+2 abs(z)^(2)) abs(dz)^(2)",
            "F(z)=(z,z^(2)) ; F^(∗)( abs(dz)^(2)+ abs(dw)^(2))=(1+2 abs(z)^(2)) abs(dz)^(2)",
            "F(z)=(z,z^(3)) ; ds^(2)=(1+3 abs(z)^(4)) abs(dz)^(2)",
            "G(s)=(s,s^(2),is) ; abs(dG)^(2)=(1+4 abs(s)^(2)) abs(ds)^(2)",
        ],
    );
}

/// θ を決めない行は、θ の場合分け。$z^3=w^2$ は $e^{i\theta}$ が実数の所だけ曲線
#[test]
fn the_angle_may_stay_open() {
    let plane = "⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄";
    tells(
        3,
        &[
            (&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ∩ {plane}"), &["θ = 0 で曲線 s² + t² = 1", "θ = π/2 で空集合", "ほかの θ では空集合", "切る平面のほうを回した"]),
            (&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)-w^(2)=1)⦄ ∩ {plane}"), &["θ = 0 で曲線 s² − t² = 1", "θ = π/2 で曲線 s² − t² = −1", "ほかの θ では空集合"]),
            (&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(3)=w^(2))⦄ ∩ {plane}"), &["θ = 0 で曲線 s³ − t² = 0", "ほかの θ では点 (0, 0)"]),
            // cos² + sin² = 1 で θ が消える
            ("⦃{lambda}∣({lambda}∈ℂ)∧(( {lambda} cos theta )^(2)+( {lambda} sin theta )^(2)-1=0)⦄", &["点 2 個: 1, −1", "θ によらない"]),
        ],
    );
}

/// 交わりの図: 円は曲線、点は点。4 次元の表示では、全部の座標が出る
#[test]
fn the_crossing_is_drawn() {
    let v = "⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄";
    let (kind, s) = read(&format!("$theta=0 ; {v} ∩ ⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄"), 4);
    let s = s.unwrap();
    assert!(kind.starts_with("交わりは曲線"), "{kind}");
    assert!(s.lines[0].len() > 20);
    // z = s・w = t なので、Re z と Re w の 2 乗の和が 1（軸は x = Re z, y = Im z, z = Re w）
    for p in s.lines[0].points.chunks(3).filter(|p| p[0].is_finite()) {
        assert!((p[0] * p[0] + p[2] * p[2] - 1.0).abs() < 1e-9 && p[1].abs() < 1e-12, "{p:?}");
    }
    let (kind, s) = read(&format!("{v} ∩ ⦃(1+ {{lambda}} ,1+i {{lambda}} )∣{{lambda}} ∈ℂ⦄"), 4);
    assert!(kind.contains("点 1 個: (3/4 + (1/4)i, 3/4 − (1/4)i)"), "{kind}");
    assert_eq!(s.unwrap().points[0].len(), 1);
}

/// 次数の落ちる向きと、重根になる向き。$z^3=w^2$ の点 (1,1) では、接線 3/2・特異点 (0,0) を通る 1・ほかの点で接する −3
/// （$z^3-(4-3z)^2=(z-1)(z-4)^2$）
#[test]
fn directions_of_the_line() {
    let f = "F(z,w)=z^(2)+w^(2)-1";
    let set = "⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄";
    tells(
        3,
        &[
            (&format!("{f} ; p=(1,1) ; v=(1,i) ; {set}"), &["−1/4+(1/4)i", "λ の 1 次方程式（F は 2 次）: 重複を込めて 1 個", "根が減る向き（F の 2 次の部分が 0 になる v）は v = (1, −i), (1, i)", "v = (1, 0), (0, 1)"]),
            (&format!("{f} ; p=(0,0) ; v=(1,i) ; {set}"), &["空集合", "0 でない定数"]),
            (&format!("{f} ; p=(1,0) ; v=(0,1) ; {set}"), &["重複を込めて 2 個、違う根は 1 個"]),
            (&format!("$theta=0.3 ; {f} ; p=(2,0) ; v=( cos theta , sin theta ) ; {set}"), &["点 2 個", "(1, −√3/3), (1, √3/3)"]),
            (&format!("F(z,w)=z^(3)-w^(2) ; p=(1,1) ; v=(1,1) ; {set}"), &["点 2 個: 0, −1", "v = (1, 3/2), (1, 1), (1, −3)"]),
        ],
    );
}

/// 入力の文字を決めていない集合と、宣言した関係の行
#[test]
fn counts_for_each_input() {
    tells(
        3,
        &[
            ("⦃z∣(z∈ℂ)∧(z^(2)=w)⦄", &["要素は 2 個（w = 0 では 1 個）"]),
            ("⦃z∣(z∈ℂ)∧(e^(z)=w)⦄", &["要素は限りなく多い（w = 0 では無し（0 個））"]),
            ("⦃z∣(z∈ℂ)∧( sin z=w)⦄", &["要素は限りなく多い。"]),
            ("z=4 ; ⦃w∣(w∈ℂ)∧(w^(2)=z)⦄", &["点 2 個: 2, −2", "z = 4 の行の値"]),
        ],
    );
    let both = "(z,w)∈ℂ^(2)";
    tells(
        4,
        &[
            (&format!("{both} ; w^(2)=z"), &["z を入力にすると w は 2 個（z = 0 では 1 個）。w を入力にすると z は 1 個"]),
            (&format!("{both} ; w=e^(z)"), &["w を入力にすると z は限りなく多い（w = 0 では無し（0 個））"]),
            (&format!("$c=1 ; {both} ; w=z^(2)+c"), &["w を入力にすると z は 2 個（w = 1 では 1 個）"]),
        ],
    );
    assert!(!read(&format!("{both} ; z^(2)+w^(2)=1"), 4).0.contains("入力にすると"));
    // a = 0 なら、z に依らない式
    let flat = read("$a=0 ; @forall(w∈ℂ∖⦃0⦄) abs( ⦃z∣(z∈ℂ)∧(e^(az)=w)⦄ )>=5", 3).0;
    assert!(!flat.starts_with("成り立つ（真）"), "{flat}");
}

const LOOPS: &str = "w^(3)-3w=z ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it)";

/// 置換の表・分岐点を通る閉路・閉じていない道・始めの点の違う 2 つの道
#[test]
fn tables_and_refusals() {
    tells(
        2,
        &[
            (&format!("{LOOPS} ; {{Mon}} ( {{gamma}}_1, {{gamma}}_2)"), &["γ₁: (1 3) ／ γ₂: (1 2)", "γ₁ の後に γ₂: (1 3 2) ／ γ₂ の後に γ₁: (1 2 3)", "元は 6 個で、可換ではありません", "τ を先に当てる", "z = 2（1 周）"]),
            ("w^(3)=z(z-1) ; {gamma}_1(t)=((1)/(2))e^(it) ; {gamma}_2(t)=1-((1)/(2))e^(it) ; {Mon} ( {gamma}_1, {gamma}_2)", &["元は 3 個で、可換です"]),
            ("w^(3)-3w=z ; {gamma} (t)=2e^(it) ; {Mon} ( {gamma} )", &["誤り", "z = 2 を通ります", "分岐点"]),
            ("w^(3)-3w=z ; {gamma} (t)=t ; 0<=t<=1 ; {Mon} ( {gamma} )", &["誤り", "閉じていない"]),
            ("w^(3)-3w=z ; {gamma}_1(t)=3e^(it) ; {gamma}_2(t)=2-2e^(it) ; {Mon} ( {gamma}_1, {gamma}_2)", &["誤り", "始めの点"]),
            ("{gamma} (t)=e^(it) ; {Mon} ( {gamma} )", &["誤り", "方程式の行が要ります"]),
            // z の平面の道の並びでも、c の道と同じ組みひもの図
            ("z= {gamma}_1* {gamma}_2 ; {gamma}_1(t)=2-2e^(it) ; {gamma}_2(t)=-2+2e^(it) ; w^(3)-3w=z", &["組みひも", "置換 (1 3 2)"]),
            ("{gamma} (t)=e^(it) ; W(t)^(2)= {gamma} (t) ; W(0)=2 ; W(2 pi )", &["誤り", "満たしません"]),
            ("W(t)^(2)=t,W(-1)=i ; W(1)", &["誤り", "根が重なる"]),
        ],
    );
    let (_, s) = read(&format!("{LOOPS} ; {{Mon}} ( {{gamma}}_1, {{gamma}}_2)"), 2);
    // 見出し・道 2 つ・逆向き 2 つ・順番 2 つの 7 行、道・置換・3 本の根の 5 列
    let c = s.unwrap().cells.unwrap();
    assert_eq!((c.raster.w, c.raster.h, c.texts.len()), (5, 7, 35));
    assert_eq!(c.texts[30..32], ["道", "置換"]);
}

/// 長さ: 媒介平面の線分 (t,t) の像は $\int_0^1\sqrt{2+16t^2}\,dt=\frac{3\sqrt2}2+\frac{\ln(2\sqrt2+3)}4$
#[test]
fn lengths_in_the_metric() {
    let want = 1.5 * 2f64.sqrt() + (2.0 * 2f64.sqrt() + 3.0).ln() / 4.0;
    let sum = "@int(t,0,1)(sqrt(@sumset((i,j); ⊤) g_(ij)x'^(i)x'^(j)))";
    for (defs, row) in [
        ("phi (u,v)=(u,v,u^(2)+v^(2)) ; g_(ij)= (@diff(i) phi) * @diff(j) phi ; x(t)=(t,t)", sum),
        ("phi (u,v)=(u,v,u^(2)+v^(2)) ; x(t)=(t,t)", "@int(t,0,1)(sqrt(g_(ij)x'^(i)x'^(j)))"),
        ("f(x,y)=x^(2)+y^(2) ; x(t)=(t,t)", sum),
        ("phi (u,v)=(u,v,u^(2)+v^(2)) ; g_(ij)= (@diff(i) phi) * @diff(j) phi ; x(t)=(t,t)", "@int(t,0,1)(sqrt(@sum(i,1,2) @sum(j,1,2) g_(ij)(x(t))x'^(i)(t)x'^(j)(t)))"),
    ] {
        let mut own = [row.to_string()];
        let params = Params::new();
        let _defs = graph_core::generic::install(&defs.replace(" ; ", "\n"), &mut own, &params).unwrap();
        let got = graph_core::equation::eval_constant_with(&own[0], &params).unwrap().0;
        assert!((got - want).abs() < 1e-9, "{defs}: {got} ≠ {want}");
    }
}

/// 両端を結ぶ測地線: 球面の緯度 45° の 2 点は角 π/3、上半平面の (0,1)・(1,1) は arcosh(3/2)、平面は線分、
/// $z=x^2-y^2$ の (1,0)・(0,1) は面の中の直線（√6）
#[test]
fn geodesics_between_two_points() {
    let ball = "phi (u,v)=( sin u cos v, sin u sin v, cos u)";
    let quarter = "((pi)/(4))";
    let long = |t: &str| -> [f64; 2] {
        let k = read(t, 3).0;
        let after = |w: &str| k.split(w).nth(1).unwrap_or_else(|| panic!("{t}: {k}")).chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().parse::<f64>().unwrap();
        [after("（近似）: 長さ ≈ "), after("線分の長さ ≈ ")]
    };
    let near = |t: &str, want: [f64; 2]| {
        let got = long(t);
        assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-6), "{t}: {got:?} ≠ {want:?}");
    };
    near(&format!("{ball} ; {{geodesic}} ( phi ,({quarter},0),({quarter},((pi)/(2))))"), [std::f64::consts::FRAC_PI_3, std::f64::consts::PI / 8f64.sqrt()]);
    near("g(x,y)=⟦((1)/(y^(2))),0;0,((1)/(y^(2)))⟧ ; {geodesic} (g,(0,1),(1,1))", [1.5f64.acosh(), 1.0]);
    near("phi (u,v)=(u,v,0) ; {geodesic} ( phi ,(0,0),(3,4))", [5.0, 5.0]);
    near("f(x,y)=x^(2)-y^(2) ; {geodesic} (f,(1,0),(0,1))", [6f64.sqrt(); 2]);
    // 定義の式 ∇_ċ ċ = 0 と両端の条件でも同じ
    let bowl = "phi (u,v)=(u,v,u^(2)+v^(2))";
    let command = long(&format!("{bowl} ; {{geodesic_phi}} ((1,0),(0,1))"));
    assert!(command[0] < command[1] - 0.1, "{command:?}");
    assert_eq!(command, long(&format!("{bowl} ; @bdiff(c') c'=0,c(0)=(1,0),c(1)=(0,1)")));
    assert_eq!(command, long(&format!("{bowl} ; c''^(k)+ {{Gamma}}_(ij)^(k)c'^(i)c'^(j)=0,c(0)=(1,0),c(1)=(0,1)")));
    tells(3, &[(&format!("{bowl} ; {{geodesic}} ( phi ,(1,0),(0,1))"), &["局所的な解かもしれない", "最短とは言い切れません"])]);
}

/// 使ったスライダーを覚える（動かしたときに計算し直すため）。向き・道・点の行を通して使った分も
#[test]
fn sliders_are_remembered() {
    let used = |line: &str| -> Vec<String> {
        let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
        let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
        let mut own = [rows.pop().unwrap().to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], false, "line=true").unwrap().used_params
    };
    let v = "V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄ ; P= ⦃(e^(i theta)s,e^(i theta)t)∣s,t∈ℝ⦄";
    for (line, name) in [
        (format!("$theta=0 ; {v} ; V∩P"), "theta"),
        (format!("$theta=0.7 ; {v} ; V∩P=∅"), "theta"),
        ("$q=1 ; F(z,w)=z^(2)+w^(2)-1 ; p=(2,0) ; v=(1,qi) ; ⦃{lambda}∣({lambda}∈ℂ)∧(F(p+ {lambda} v)=0)⦄".into(), "q"),
        ("$r=2 ; w^(2)=z(z-1) ; {gamma} (t)=re^(it) ; {Mon} ( {gamma} )".into(), "r"),
        ("$r=2 ; w^(2)=z(z-1) ; {gamma} (t)=re^(it) ; {sigma_gamma} =(1 2)".into(), "r"),
        ("$a=1 ; phi (u,v)=(u,v,u^(2)+v^(2)) ; {geodesic} ( phi ,(a,0),(0,1))".into(), "a"),
        ("$b=2 ; phi (u,v)=(u,v,b*u*v) ; {geodesic} ( phi ,(1,0),(0,1))".into(), "b"),
        ("$r=1 ; {gamma} (t)=re^(it) ; W(t)^(2)= {gamma} (t) ; W(0)=1 ; W(2 pi )=-1".into(), "r"),
    ] {
        assert!(used(&line).iter().any(|n| n == name), "{line}: {:?}", used(&line));
    }
}

/// 続けた根 W(t) の行に「ランベルトの W 関数と読みました」を出さない。ほんとうに W 関数の行には出す
#[test]
fn a_continued_root_is_not_the_lambert_function() {
    let sheet = view::Sheet::new(&["{gamma} (t)=e^(it)", "W(t)^(2)= {gamma} (t)", "W(0)=1", "W(2 pi )=-1", "y=W(x)"]);
    for k in 1..4 {
        assert_eq!(sheet.mesh(k).ellipsis_reading(), "", "{k}");
    }
    assert!(sheet.mesh(4).ellipsis_reading().contains("ランベルト"));
}
