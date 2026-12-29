//! スライダーを動かすたびの組み立て直しで、覚えておく答え（字句・集合の印付けの見分け・文字のままの式の整理）を使い回しても、
//! 値を替えた答えが古いままにならないこと（`docs/perf/eval.md`）。真の行と、スライダーの値か定義を変えて偽になる行の対。答えは手計算

#[path = "common/rows.rs"]
mod rows;

use graph_core::equation::rot_dims;
use graph_core::{definitions, mesh, plot};

const T: &str = "真";
const F: &str = "偽";

const PAIRS: [[(&str, &str, &str); 2]; 20] = [
    // 縁に沿った積分 ∮ x dy は面積
    pair("$a=1", "$a=2", "{omega}=x dy ; D=⦃(x,y)∣x^(2)+y^(2)<=a⦄", "@intset((x,y),(x,y)∈∂(D); {form})({omega})=pi"),
    // 離れた 2 つの円は 2π、重なると減る
    pair("$c=5", "$c=1", "{omega}=x dy ; D=⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; E=⦃(x,y)∣(x-c)^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈D∪E; {form})(d {omega})=2pi"),
    // (1 + i)⁴ = −4、(2 + i)⁴ = −7 + 24i
    pair("$a=1", "$a=2", "", "(a+i)^(4)=-4"),
    // 1/(1 + i) = (1 − i)/2
    pair("$a=1", "$a=2", "", "(a+i)^(-1)=(1-i)/2"),
    // (1 + 2i)⁵ = 41 − 38i
    pair("$b=2", "$b=1", "g(z)=z^(5)", "g(1+b i)=41-38i"),
    pair("$a=1", "$a=2", "f(x)=x^(5)-a x", "f(2)=30"),
    pair("$a=2", "$a=3", "", "(-a)^(3)=-8"),
    // 2⁻³ = 1/8、2⁻² = 1/4
    pair("$n=3", "$n=2", "", "2^(-n)=1/8"),
    pair("$c=0", "$c=1", "f(z)=z^(2)+c", "f(1+i)=2i"),
    pair("$a=3", "$a=1", "f(x)=@cases(x^(2), x<a; 0)", "f(2)=4"),
    // 1 + 8 + 27 + 64 = 100
    pair("$n=4", "$n=5", "", "@sum(k,1,n) k^(3)=100"),
    // 4! = 24
    pair("$n=5", "$n=4", "", "gamma(n)=24"),
    pair("$a=2", "$a=1", "", "@int(x,0,a) x^(3)=4"),
    pair("$a=1", "$a=2", "{vec_p}=(1,1,1,a)", "abs({vec_p})=2"),
    pair("$a=2", "$a=1", "{vec_u}=(1,a) ; {vec_v}=(2,-1)", "{vec_u}*{vec_v}=0"),
    pair("$a=1", "$a=-1", "", "@forall(x∈ℝ) x^(6)+a>0"),
    // 左上だけ a の三重対角（2 と −1）の行列式は 1 + n(a − 1)。4 次
    pair("$a=1", "$a=1.5", "M=⟦a,-1,0,0;-1,2,-1,0;0,-1,2,-1;0,0,-1,2⟧", "@det M=1"),
    // [0, a] + [0, 1] = [0, a + 1]
    pair("$a=2", "$a=1", "A=⦃x∣0<=x<=a⦄ ; B=⦃x∣0<=x<=1⦄ ; C=A+B", "3∈C"),
    // 倍率と集合の見分け
    pair("$k=3", "$k=2", "A=⦃x∣0<=x<=1⦄ ; C=k A", "2.5∈C"),
    // 主値の Log は、自分で決めれば自分の定義（同じ文の字句が変わる）
    [("", "{Log}(-1)=pi i", T), ("{Log}(x)=x^(2)", "{Log}(-1)=pi i", F)],
];

/// 答えの欄には、真になるスライダー・偽になるスライダーを置く（[`cases`] が真・偽に直す）
const fn pair(yes: &'static str, no: &'static str, defs: &'static str, row: &'static str) -> [(&'static str, &'static str, &'static str); 2] {
    [(defs, row, yes), (defs, row, no)]
}

/// 表の組を (定義, 行, 答え) に
fn cases() -> Vec<(String, &'static str, &'static str)> {
    let joined = |slider: &str, defs: &str| [slider, defs].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ; ");
    PAIRS
        .iter()
        .flat_map(|p| {
            p.iter().enumerate().map(|(k, (defs, row, with))| {
                if with.starts_with('$') { (joined(with, defs), *row, if k == 0 { T } else { F }) } else { (defs.to_string(), *row, *with) }
            })
        })
        .collect()
}

/// 1 本のスレッドで、真・偽を行き来しながら続けて読む（前の値の答えが残っていれば、どれかが落ちる）
#[test]
fn answers_follow_the_sliders() {
    let all = cases();
    let mut bad = Vec::new();
    for (round, list) in [all.iter().collect::<Vec<_>>(), all.iter().rev().collect(), all.iter().collect()].iter().enumerate() {
        for (defs, row, want) in list {
            if let Some(e) = rows::wrong(defs, row, want) {
                bad.push(format!("{round} 回目 [{defs}] {row}: {want} のはずが {e}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 輪郭の線分は、起動ごとに種の変わるハッシュの表の順に出てくる（`examples/mesh_bits.rs` の `any_order`）。NaN で区切った線分を並べ直す
fn any_order(line: &[f32]) -> Vec<f32> {
    let bits: Vec<[u32; 3]> = line.chunks_exact(3).map(|p| [p[0], p[1], p[2]].map(f32::to_bits)).collect();
    let mut pieces: Vec<&[[u32; 3]]> = bits.split(|p| f32::from_bits(p[0]).is_nan()).collect();
    pieces.sort_unstable();
    pieces.iter().flat_map(|p| p.iter().flatten().map(|b| f32::from_bits(*b)).chain([f32::NAN])).collect()
}

/// 図の頂点と線のビット
fn picture(defs: &str, row: &str, dims: usize, turned: f64, a: f64) -> Vec<u32> {
    mesh::set_fixed_timing(true);
    definitions(&format!("{defs}\n{row}"));
    let m = rot_dims(dims);
    let mut rot = vec![0.0; m * (m - 1) / 2];
    if let Some(r) = rot.last_mut() {
        *r = turned;
    }
    let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    let tau = std::f64::consts::TAU;
    let mut out = plot(
        row, &view, 40, 24, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], "a", &[a, 0.0], "", dims as u32, &[0, 1, 2], &vec![0.0; dims], &vec![f64::NAN; 2 * dims], "", &[],
        16, &rot, &vec![0.0; m], 0.0, 0, false, false, 1, false, 1,
    )
    .ok()
    .expect("描けない");
    let lines = [any_order(&out.take_outline()), out.take_extra(), out.take_scene_data()];
    out.positions().iter().chain(lines.iter().flatten()).map(|v| v.to_bits()).chain(out.indices()).collect()
}

/// 値を動かしてから戻した図が、初めて描いた図（新しいスレッド。何も覚えていない）とビットまで同じで、値が違えば図も違う
#[test]
fn pictures_after_moving_are_the_same_bits() {
    let rows = [
        ("", "z=(x^(2)+a y)^(5)/40", 3, 0.0),
        ("f(x)=x^(3)-a x\ng(x)=f(f(x))/9", "z=g(x)-y", 3, 0.0),
        ("", "z=abs((x+i y)^(3)-a)/9", 3, 0.0),
        ("", "((2+cos v)cos u,(2+a cos v)sin u,a sin v)", 3, 0.0),
        ("", "(cos u,sin u,a cos v,sin v)", 4, 0.7),
        ("", "z=@sum(k,1,5) sin(k a x)cos(y)/k", 3, 0.0),
    ];
    for (defs, row, dims, turned) in rows {
        let cold = |a: f64| std::thread::scope(|s| s.spawn(move || picture(defs, row, dims, turned, a)).join().unwrap());
        let (one, two) = (cold(0.75), cold(1.25));
        assert!(!one.is_empty() && one != two, "{row}: 値を替えても図が同じ");
        for (a, want) in [(0.75, &one), (1.25, &two), (0.75, &one)] {
            assert!(picture(defs, row, dims, turned, a) == *want, "{row}（a = {a}）");
        }
    }
}
