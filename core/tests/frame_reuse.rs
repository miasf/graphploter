//! スライダーの 1 コマを速くした直し（`docs/perf/frames.md`）で、答えと図が変わらないこと。
//!
//! 1 回の頼みの中で使い回す答え（式の値・陰関数の曲線・先に計算した部分）が、スライダーの値をまたいで残らないことを、
//! 値を替えて真と偽が入れ替わる対と、描き直した図のビットで見る。答えは手計算

#[path = "common/rows.rs"]
mod rows;

use graph_core::{definitions, eval_range, last_used_params, mesh, plot, MeshResult};
use std::f64::consts::{PI, TAU};

/// (定義, 行, 真になるスライダー, 偽になるスライダー)
const PAIRS: [(&str, &str, &str, &str); 24] = [
    // 成分の偏微分: u = (a x y, y²) の ∂u_1/∂y = a x
    ("u(x,y)=(a x y,y^(2))", "((∂u_1)/(∂y))(1,2)=2", "$a=2", "$a=3"),
    // div u = a + 2
    ("u(x,y)=(a x,2y)", "@sumset(i; ⊤) ((∂u_(i))/(∂x_(i)))=5", "$a=3", "$a=2"),
    // 名前の違う場: p = (3x, a x y) の ∂p_2/∂y = a x
    ("p(x,y)=(3x,a x y)", "((∂p_2)/(∂y))(2,5)=8", "$a=4", "$a=1"),
    // ベクトル場の括弧: X = a∂x, Y = x∂y なら [X, Y] = a∂y。xy に掛けて a x
    ("X=a @diff(x) ; Y=x @diff(y)", "X(Y(x y))-Y(X(x y))=2x", "$a=2", "$a=1"),
    // 番号の端・並べた数
    ("", "@sum(k,1,n) k=15", "$n=5", "$n=6"),
    ("", "@prod(k,1,n) k=24", "$n=4", "$n=3"),
    ("h(n)=@sum(k,1,n) a k", "h(3)=12", "$a=2", "$a=1"),
    ("", "@sumset(k; k∈⦃1,2,4⦄) a k=21", "$a=3", "$a=2"),
    ("", "@forall(k∈⦃1,2,3⦄) k<a", "$a=4", "$a=3"),
    ("", "@exists(k∈⦃0,2,5⦄) k=a", "$a=5", "$a=4"),
    // f(z) = (z − a)² z: 1 での位数
    ("f(z)=(z-a)^(2)z", "{ord}_1f=2", "$a=1", "$a=2"),
    // 定数を底にした累乗
    ("", "e^(a)<8", "$a=2", "$a=3"),
    ("", "2^(a)=1024", "$a=10", "$a=9"),
    ("f(x)=3^(a x)", "f(2)=81", "$a=2", "$a=1"),
    ("", "@int(x,0,1) e^(a x)=e-1", "$a=1", "$a=2"),
    // 数だけの端の積分と、スライダーの端
    ("", "@int(t,0,2 pi) a=4pi", "$a=2", "$a=1"),
    ("", "@int(t,0,a) 1=2", "$a=2", "$a=3"),
    // 集合の数・ふつうの四則
    ("A=⦃0,1,a⦄", "2∈A", "$a=2", "$a=1"),
    ("A=⦃x∣0<=x<=a⦄", "3∈A", "$a=4", "$a=2"),
    ("", "((1)/(4))+((1)/(4))=((a)/(2))", "$a=1", "$a=2"),
    // π は、関数の名前に替えなければ円周率
    ("", "sin(a pi)=0", "$a=2", "$a=0.5"),
    // 行列と連立
    ("M=⟦a,1;1,2⟧", "@det M=5", "$a=3", "$a=2"),
    ("g(n)=@sum(k,1,n) k^(2)", "g(a)=14", "$a=3", "$a=4"),
    // ζ(2) = π²/6
    ("", "zeta(a)=pi^(2)/6", "$a=2", "$a=4"),
];

/// 1 本のスレッドで、真・偽を行き来しながら続けて読む（前の値の答えが残っていれば落ちる）
#[test]
fn answers_follow_the_sliders() {
    let mut bad = Vec::new();
    for round in 0..3 {
        for (defs, row, yes, no) in PAIRS {
            let order = if round % 2 == 0 { [(yes, "真"), (no, "偽")] } else { [(no, "偽"), (yes, "真")] };
            for (slider, want) in order {
                let defs = if defs.is_empty() { slider.to_string() } else { format!("{slider} ; {defs}") };
                if let Some(e) = rows::wrong(&defs, row, want) {
                    bad.push(format!("{round} 回目 [{defs}] {row}: {want} のはずが {e}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn range(text: &str, defs: &str, a: f64) -> f64 {
    definitions(defs);
    eval_range(text, "a", &[a, 0.0]).ok().expect(text)
}

/// 範囲の端: 数だけの文は、定義の有り無しで変わらない。名前・関数を使う文は、定義とスライダーの値で決まる
#[test]
fn ends_of_ranges() {
    for defs in ["", "f(x)=x^(2)+a", "A=⦃1,2⦄\nf(x)=sin(2 pi x)", "pi(x,y)=x\nf(x)=x"] {
        for (text, want) in [("0", 0.0), ("-4.5", -4.5), ("((3)/(4))", 0.75), ("-((7)/(2))", -3.5)] {
            assert_eq!(range(text, defs, 1.0), want, "{text} [{defs}]");
            assert_eq!(last_used_params(), "", "{text}");
        }
    }
    for (text, want) in [("2 pi", TAU), ("- pi", -PI), ("((pi)/(2))", PI / 2.0)] {
        assert_eq!(range(text, "f(x)=x", 1.0), want, "{text}");
    }
    for a in [1.0, 2.5, 1.0] {
        assert_eq!(range("a", "", a), a);
        assert_eq!(last_used_params(), "a");
        assert_eq!(range("2a pi", "", a), 2.0 * a * PI);
        assert_eq!(range("f(2)", "f(x)=x^(2)+a", a), 4.0 + a);
    }
    // 前の頼みの定義は残らない
    assert_eq!(range("0", "f(x)=x", 1.0), 0.0);
    assert!(std::panic::catch_unwind(|| range("f(2)", "", 1.0)).is_err());
}

fn draw(defs: &str, row: &str, dims: usize, flat: bool, hidden: bool, a: f64) -> MeshResult {
    mesh::set_fixed_timing(true);
    if hidden {
        // 隠れた座標 w を −4〜4 で 5 枚重ねる
        graph_core::hidden_style(vec![1.0, 5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, -4.0, 4.0]);
    }
    definitions(&format!("{defs}\n{row}"));
    let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    plot(
        row, &view, 40, 24, "t,u,v", &[0.0, TAU, 0.0, TAU, 0.0, TAU], "a", &[a, 0.0], "", dims as u32, &[0, 1, 2], &vec![0.0; dims], &vec![f64::NAN; 2 * dims], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 1,
    )
    .ok()
    .expect("描けない")
}

/// 動かして戻した図が、初めて描いた図（何も覚えていないスレッド）とビットまで同じで、値が違えば図も違う
#[test]
fn pictures_after_moving_are_the_same_bits() {
    let rows = [
        // 実部と虚部の曲線の交点（同じ曲線を 2 度使う）
        ("", "(x+i y)^(3)=a", 3, true, false),
        ("", "zeta(x+a+i y)=0", 3, true, false),
        // 底が定数の累乗
        ("", "⦃(x,y)∣e^(a x)+e^(a y)>=1,e^(a x)<=1+e^(a y)⦄", 3, true, false),
        ("", "z=2^(a x)-e^(y)/3", 3, false, false),
        // 条件を満たす最大値
        ("", "y= max ⦃t∣t^(3)-a t<=x⦄", 3, true, false),
        // 平面 3 枚の点
        ("", "(x,y,z)=(a,1,-a)", 3, false, false),
        // 隠れた座標で重ねた等値面
        ("", "w=x^(2)+a y^(2)+z^(2)", 4, false, true),
    ];
    for (defs, row, dims, flat, hidden) in rows {
        let bits = move |a: f64| {
            let mut m = draw(defs, row, dims, flat, hidden, a);
            let lines = [m.take_outline(), m.take_extra()];
            m.positions().iter().chain(lines.iter().flatten()).map(|v| v.to_bits()).chain(m.indices()).collect::<Vec<u32>>()
        };
        let cold = |a: f64| std::thread::scope(|s| s.spawn(move || bits(a)).join().unwrap());
        let (one, two) = (cold(0.75), cold(1.25));
        assert!(!one.is_empty() && one != two, "{row}: 値を替えても図が同じ");
        for (a, want) in [(0.75, &one), (1.25, &two), (0.75, &one)] {
            assert!(bits(a) == *want, "{row}（a = {a}）");
        }
    }
}

/// 平面だけの連立は、交点がちょうど 1 つ。範囲の外なら点は無い
#[test]
fn crossings_of_planes() {
    let points = |row: &str| {
        let m = draw("", row, 3, false, false, 1.0);
        m.positions().chunks_exact(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>()
    };
    let all = |row: &str, want: [f32; 3]| {
        let p = points(row);
        assert!(!p.is_empty() && p.iter().all(|p| *p == want), "{row}: {p:?}");
    };
    all("x=2,y=-1,z=0.5", [2.0, -1.0, 0.5]);
    all("x+y=3,x-y=1,z=x", [2.0, 1.0, 2.0]);
    assert!(points("x=2,y=5,z=0").is_empty());
}
