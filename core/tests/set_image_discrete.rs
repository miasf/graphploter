//! 有限・整数の入力の像と、複素数の要素（文書 26 の SN9）。答えはどれも手で計算した値。

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Shape, Sets, P3};
use std::f64::consts::PI;

fn at(points: &[(f64, f64)]) -> Vec<P3> {
    points.iter().map(|p| [p.0, p.1, 0.0]).collect()
}

fn line(xs: &[f64]) -> Vec<P3> {
    xs.iter().map(|&x| [x, 0.0, 0.0]).collect()
}

/// 描いた点がちょうど `want` だけ（線・面は無い）
#[track_caller]
fn only_points(s: &Sets, row: &str, want: &[P3]) -> Shape {
    let g = s.shape(row);
    assert!(same_points(&g.points, want), "{row}: 点が違う\n  描いた点 {} 個 {:?}\n  正しい点 {} 個 {want:?}", g.points.len(), g.points, want.len());
    assert!(g.ends.is_empty() && g.solid == 0.0 && g.triangles == 0 && g.holes.is_empty(), "{row}: 点のほかがある {g:?}");
    g
}

/// 種類の文に「入力 … → 点 … 個」がある
#[track_caller]
fn counts(g: &Shape, inputs: usize, points: usize) {
    let text = |n: usize| graph_core::timing::count_text(n as f64);
    assert!(g.kind.contains(&format!("入力 {} 組 → 点 {} 個", text(inputs), text(points))), "{}", g.kind);
}

/// `lo..=hi` の整数を並べた文
fn list(lo: i32, hi: i32) -> String {
    format!("⦃{}⦄", (lo..=hi).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

/// 2D の三角形のどれかに点が入るか
fn covered(s: &Sets, row: &str, p: (f64, f64)) -> bool {
    let m = s.mesh(row);
    let (pos, idx) = (m.positions(), m.indices());
    let v = |i: u32| (pos[3 * i as usize] as f64, pos[3 * i as usize + 1] as f64);
    idx.chunks_exact(3).any(|t| {
        let (a, b, c) = (v(t[0]), v(t[1]), v(t[2]));
        let side = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let d = [side(a, b), side(b, c), side(c, a)];
        // 1 点に潰れた三角形（平面の領域の図の、縁の余り）は、何も覆わない
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        area != 0.0 && (d.iter().all(|&d| d >= -1e-9) || d.iter().all(|&d| d <= 1e-9))
    })
}

fn close(a: f64, b: f64, rate: f64) -> bool {
    (a - b).abs() <= rate * b.abs()
}

// ---------------------------------------------------------------------------
// 指示書の節の例
// ---------------------------------------------------------------------------

#[test]
fn grid_sheared_by_one_step() {
    let want: Vec<(f64, f64)> = (-5..=5).flat_map(|m| (-5..=5).map(move |n| ((m + n) as f64, n as f64))).collect();
    assert_eq!(want.len(), 121);
    let l = list(-5, 5);
    only_points(&Sets::new().half(12.0), &format!("⦃(m+n,n)∣m∈{l},n∈{l}⦄"), &at(&want));
    // 条件が付いても（番号の族の道を通らない）、64 個を超えてよい
    let g = only_points(&Sets::new().half(12.0), &format!("⦃(m+n,n)∣m∈{l},n∈{l},gcd(m,n)>=0⦄"), &at(&want));
    counts(&g, 121, 121);
}

#[test]
fn products_and_quotients_on_the_line() {
    let s = Sets::new().half(20.0);
    let g = only_points(&s, "⦃m*n∣m∈⦃1,2,3⦄,n∈⦃1,2,3⦄⦄", &line(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0]));
    counts(&g, 9, 6);
    // 1/4, 1/3, 1/2, 2/3, 3/4, 1, 4/3, 3/2, 2, 3, 4
    let want = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 1.0, 4.0 / 3.0, 1.5, 2.0, 3.0, 4.0];
    let g = only_points(&s, "⦃m/n∣m∈⦃1,2,3,4⦄,n∈⦃1,2,3,4⦄⦄", &line(&want));
    counts(&g, 16, 11);
}

#[test]
fn one_integer_input() {
    let want = at(&[(-2.0, 4.0), (-1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (2.0, 4.0)]);
    only_points(&Sets::new(), "⦃(k,k^2)∣k∈ℤ,abs(k)<=2⦄", &want);
    let powers: Vec<f64> = (0..=10).map(|k| f64::from(1 << k)).collect();
    only_points(&Sets::new().half(1100.0), &format!("⦃2^k∣k∈{}⦄", list(0, 10)), &line(&powers));
    let g = only_points(&Sets::new().half(1100.0), &format!("⦃(2^k,k)∣k∈{},k≠3⦄", list(0, 10)), &at(&(0..=10).filter(|&k| k != 3).map(|k| (f64::from(1 << k), f64::from(k))).collect::<Vec<_>>()));
    counts(&g, 10, 10);
}

#[test]
fn pairs_in_order() {
    only_points(&Sets::new(), "⦃(a,b)∣(a,b)∈⦃0,1,2⦄×⦃0,1,2⦄,a<b⦄", &at(&[(0.0, 1.0), (0.0, 2.0), (1.0, 2.0)]));
    only_points(&Sets::new(), "⦃(a+b,b)∣(a,b)∈⦃0,1,2⦄×⦃0,1,2⦄,a<b⦄", &at(&[(1.0, 1.0), (2.0, 2.0), (3.0, 2.0)]));
    only_points(&Sets::new(), "⦃a+b∣(a,b)∈⦃(0,1),(2,5),(3,3)⦄,a≠b⦄", &line(&[1.0, 7.0]));
}

#[test]
fn coprime_pairs() {
    // 互いに素な組は (1,1),(1,2),(1,3),(2,1),(2,3),(3,1),(3,2)
    let want = at(&[(2.0, 1.0), (3.0, 2.0), (4.0, 3.0), (3.0, 1.0), (5.0, 3.0), (4.0, 1.0), (5.0, 2.0)]);
    let g = only_points(&Sets::new().half(8.0), "⦃(k+j,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd(k,j)=1⦄", &want);
    counts(&g, 7, 7);
}

/// 0 以上 1 以下で、分母が 8 以下の分数（ファレイ数列 F₈。1 + φ(1) + … + φ(8) = 23 個）
fn farey() -> Vec<f64> {
    let gcd = |mut a: i32, mut b: i32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    (1..=8).flat_map(|q| (0..=q).filter(move |&p| gcd(p, q) == 1).map(move |p| f64::from(p) / f64::from(q))).collect()
}

#[test]
fn fractions_are_counted_once() {
    let want = farey();
    assert_eq!(want.len(), 23);
    // 組は q + 1 個ずつで 2 + 3 + … + 9 = 44
    for q in ["q∈⦃1,2,3,4,5,6,7,8⦄", "q∈ℤ,1<=q<=8", "q∈ℕ,q<9"] {
        let g = only_points(&Sets::new(), &format!("⦃p/q∣p∈ℤ,{q},0<=p<=q⦄"), &line(&want));
        counts(&g, 44, 23);
        // 頂点も重ならない（点 1 つは同じ点 2 つと切れ目）
        assert_eq!(Sets::new().mesh(&format!("⦃p/q∣p∈ℤ,{q},0<=p<=q⦄")).positions().chunks(3).filter(|p| p[0].is_finite()).count(), 46);
        // 平面でも同じ
        let g = only_points(&Sets::new(), &format!("⦃(p/q,2p/q)∣p∈ℤ,{q},0<=p<=q⦄"), &at(&want.iter().map(|&x| (x, 2.0 * x)).collect::<Vec<_>>()));
        counts(&g, 44, 23);
    }
}

#[test]
fn some_inputs_are_finite() {
    let g = Sets::new().shape("⦃(m,t)∣m∈⦃0,1,2⦄,t∈[0,1]⦄");
    assert!(close(g.solid, 3.0, 1e-4) && g.ends.len() == 6 && g.points.is_empty(), "{g:?}");
    let g = Sets::new().shape("⦃(m*t,t)∣m∈⦃-1,0,1⦄,t∈[0,1]⦄");
    assert!(close(g.solid, 1.0 + 2.0 * 2f64.sqrt(), 1e-4), "{g:?}");
    // 有限の側だけの条件: m = 0, 2 の線分 2 本
    for cond in ["mod(m,2)=0", "m≠1", "gcd(m,2)=2"] {
        let g = Sets::new().shape(&format!("⦃(m+t,t)∣m∈⦃0,1,2⦄,0<=t<=1,{cond}⦄"));
        assert!(close(g.solid, 2.0 * 2f64.sqrt(), 1e-3), "{cond}: {g:?}");
        assert!(same_points(&g.ends, &at(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0), (3.0, 1.0)])), "{cond}: {g:?}");
    }
    // 範囲が番号で変わる: 長さ 0 + 1 + 2（m = 0 は原点の 1 点）
    let g = Sets::new().shape("⦃(m,t)∣m∈⦃0,1,2⦄,0<=t<=m⦄");
    assert!(close(g.solid, 3.0, 1e-3), "{g:?}");
}

#[test]
fn many_lines_with_a_condition() {
    // 6 と互いに素な 1〜200 の整数は 67 個（1〜198 に 66 個と 199）。前は 64 個を超えると誤り
    let g = Sets::new().shape("⦃(t,k/100)∣k∈ℤ,1<=k<=200,0<=t<=1,gcd(k,6)=1⦄");
    assert!(close(g.solid, 67.0, 1e-4) && g.ends.len() == 134, "{} {}", g.solid, g.ends.len());
    // 入力 4 つ（有限 2 つと区間 2 つ）: 1 辺 1 の正方形 4 枚
    let g = Sets::new().half(8.0).shape("⦃(3a+s,3b+t)∣a∈⦃0,1⦄,b∈⦃0,1⦄,0<=s<=1,0<=t<=1⦄");
    assert!(close(g.area, 4.0, 1e-3), "{g:?}");
}

// ---------------------------------------------------------------------------
// 複素数の要素
// ---------------------------------------------------------------------------

#[test]
fn complex_elements() {
    let s = Sets::new();
    let g = s.shape("⦃e^(i*t)∣0<=t<=pi⦄");
    assert!(close(g.solid, PI, 1e-3) && same_points(&g.ends, &at(&[(1.0, 0.0), (-1.0, 0.0)])) && g.kind.contains("複素平面"), "{g:?}");
    // 名前は t でなくてもよい
    s.names("⦃e^(i*$)∣0<=$<=pi⦄", &["t", "s", "θ", "k"]);
    let strip = "⦃s+t*i∣s>=0,0<=t<=1⦄";
    for (p, want) in [((2.0, 0.5), true), ((4.5, 0.9), true), ((-1.0, 0.5), false), ((2.0, 1.2), false), ((2.0, -0.2), false)] {
        assert_eq!(covered(&s, strip, p), want, "{p:?}");
    }
    let g = s.shape("⦃r*e^(i*θ)∣0<=r<=1,0<=θ<=pi/2⦄");
    assert!(close(g.area, PI / 4.0, 5e-3), "{g:?}");
    // 実部・虚部を組で書いたものと同じ
    s.same("⦃e^(i*t)∣0<=t<=pi⦄", "⦃(cos(t),sin(t))∣0<=t<=pi⦄");
    s.same("⦃(1+2i)*t∣0<=t<=1⦄", "⦃(t,2t)∣0<=t<=1⦄");
    s.same("⦃(s+i)^2∣-1<=s<=1⦄", "⦃(s^2-1,2s)∣-1<=s<=1⦄");
    s.same("⦃1/(s+i)∣-1<=s<=1⦄", "⦃(s/(s^2+1),-1/(s^2+1))∣-1<=s<=1⦄");
    s.same("⦃x+y*i∣x^2+y^2<=1⦄", "⦃(x,y)∣x^2+y^2<=1⦄");
    // 虚部がいつも 0 でも、複素平面の上（実軸の線分）
    s.same("⦃i^2*t∣0<=t<=1⦄", "⦃(-t,0)∣0<=t<=1⦄");
    // i のない式は数直線のまま
    assert!(s.shape("⦃t^2∣0<=t<=1⦄").kind.contains("数直線"));
}

#[test]
fn complex_points() {
    let s = Sets::new();
    let g = only_points(&s, "⦃m+n*i∣m∈⦃0,1,2⦄,n∈⦃0,1,2⦄,m<=n⦄", &at(&[(0.0, 0.0), (0.0, 1.0), (0.0, 2.0), (1.0, 1.0), (1.0, 2.0), (2.0, 2.0)]));
    assert!(g.kind.contains("複素平面"), "{}", g.kind);
    // 1 の 6 乗根の積は 1 の 6 乗根（j ≦ k の 21 組 → 6 個。sin・cos の丸めで分かれない）
    let roots: Vec<(f64, f64)> = (0..6).map(|k| (f64::from(k) * PI / 3.0).sin_cos()).map(|(y, x)| (x, y)).collect();
    let l = list(0, 5);
    let g = only_points(&s, &format!("⦃e^(pi*i*j/3)*e^(pi*i*k/3)∣j∈{l},k∈{l},j<=k⦄"), &at(&roots));
    counts(&g, 21, 6);
}

#[test]
fn complex_inputs() {
    // z ↦ (1 + i) z + 1 は √2 倍と 45° の回転: 半径 √2 の円板。前は z を実数と読んで、数直線の線分
    let s = Sets::new();
    let row = "⦃(1+i)*z+1∣z∈ℂ,abs(z)<=1⦄";
    let g = s.shape(row);
    assert!(close(g.area, 2.0 * PI, 5e-3), "{g:?}");
    assert!(covered(&s, row, (1.0, 1.4)) && !covered(&s, row, (1.0, 1.43)) && !covered(&s, row, (-0.45, 0.0)));
    // 値が実数でないスライダーも同じ: c = 1 + 2i の線分
    let mut params = graph_core::eval::Params::new();
    params.insert("c".into(), num_complex::Complex64::new(1.0, 2.0));
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let look = graph_core::views::look("⦃c*t∣0<=t<=1⦄", &params, &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap();
    assert!(look.kind.contains("複素平面") && look.used_params == ["c"], "{} {:?}", look.kind, look.used_params);
    // z² = i の解は ±(1 + i)/√2
    let h = 0.5f64.sqrt();
    only_points(&s, "⦃z∣z∈ℂ,z^2=i⦄", &at(&[(h, h), (-h, -h)]));
    // 値が実数の式は数直線: |z| は 0 から 1
    s.same("⦃abs(z)∣z∈ℂ,abs(z)<=1⦄", "⦃x∣0<=x<=1⦄");
}

// ---------------------------------------------------------------------------
// 自分で考えた例
// ---------------------------------------------------------------------------

/// 要素が名前だけの組で、条件だけに出る入力 c（前は 0 点）
#[test]
fn an_input_only_in_the_condition() {
    let s = Sets::new();
    let l = list(1, 5);
    // 斜辺 5 以下の直角三角形は 3・4・5 だけ
    let want = at(&[(3.0, 4.0), (4.0, 3.0)]);
    for row in [
        format!("⦃(a,b)∣a∈{l},b∈{l},c∈{l},a^2+b^2=c^2⦄"),
        format!("⦃(p,q)∣p∈{l},q∈{l},r∈{l},p^2+q^2=r^2⦄"),
        format!("⦃(a,b)∣(a,b)∈{l}×{l},c∈{l},a^2+b^2=c^2⦄"),
    ] {
        only_points(&s, &row, &want);
    }
    // ∃ で書いた c は、今までの道のまま
    only_points(&s, &format!("⦃(a,b)∣a∈{l},b∈{l},@exists(c∈{l}) a^2+b^2=c^2⦄"), &want);
}

#[test]
fn right_triangles() {
    // 斜辺が 30 以下、直角をはさむ辺が 20 以下: (3,4),(6,8),(5,12),(9,12),(8,15),(12,16),(15,20) とその入れ替え
    let half = [(3.0, 4.0), (6.0, 8.0), (5.0, 12.0), (9.0, 12.0), (8.0, 15.0), (12.0, 16.0), (15.0, 20.0)];
    let want: Vec<(f64, f64)> = half.iter().flat_map(|&(a, b)| [(a, a + b), (b, a + b)]).collect();
    let g = only_points(&Sets::new().half(40.0), &format!("⦃(a,a+b)∣a∈{},b∈{},c∈{},a^2+b^2=c^2⦄", list(1, 20), list(1, 20), list(1, 30)), &at(&want));
    counts(&g, 14, 14);
}

#[test]
fn four_inputs() {
    let b = "⦃0,1⦄";
    let g = only_points(&Sets::new(), &format!("⦃a+b+c+d∣a∈{b},b∈{b},c∈{b},d∈{b}⦄"), &line(&[0.0, 1.0, 2.0, 3.0, 4.0]));
    counts(&g, 16, 5);
}

#[test]
fn equal_values_by_different_roots() {
    // √m √n = √(mn): 1, √2, √3, 2, √6, 3, √12, √18, 6。√2·√3 と √6 は丸めが違う
    let l = "⦃1,2,3,6⦄";
    let want = [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 12.0, 18.0, 36.0].map(f64::sqrt);
    let g = only_points(&Sets::new().half(8.0), &format!("⦃sqrt(m)*sqrt(n)∣m∈{l},n∈{l}⦄"), &line(&want));
    counts(&g, 16, 9);
    // 条件でも同じ: √m √n = √6 は (1,6),(6,1),(2,3),(3,2)
    let g = only_points(&Sets::new().half(8.0), &format!("⦃(m,n)∣m∈{l},n∈{l},sqrt(m)*sqrt(n)=sqrt(6),m+n>0⦄"), &at(&[(1.0, 6.0), (6.0, 1.0), (2.0, 3.0), (3.0, 2.0)]));
    assert_eq!(g.points.len(), 4);
}

#[test]
fn close_values_stay_apart() {
    // 10⁻¹² ずつ離れた点は、近いだけで別の点
    counts(&Sets::new().shape("⦃k+j/10^12∣k∈⦃0,1⦄,j∈⦃0,1,2⦄⦄"), 6, 6);
    // √2 と、その 13 桁の小数も別の点
    counts(&Sets::new().shape("⦃k*sqrt(2)+(1-k)*1.4142135623731∣k∈⦃0,1⦄⦄"), 2, 2);
    // 0.1 + 0.2 と 0.3 は同じ数
    counts(&Sets::new().shape("⦃a+b∣(a,b)∈⦃(0.1,0.2),(0.3,0)⦄⦄"), 2, 1);
}

#[test]
fn integers_bounded_by_a_curve() {
    // p² + q² ≦ 9 の整数の組は 29 個。(p + q, p − q) は 1 対 1
    let want: Vec<(f64, f64)> = (-3i32..=3).flat_map(|p| (-3..=3).filter(move |q| p * p + q * q <= 9).map(move |q| (f64::from(p + q), f64::from(p - q)))).collect();
    assert_eq!(want.len(), 29);
    let g = only_points(&Sets::new().half(8.0), "⦃(p+q,p-q)∣p∈ℤ,q∈ℤ,p^2+q^2<=9⦄", &at(&want));
    counts(&g, 29, 29);
    // 端の開閉
    for (range, n) in [("0<=k<=3", 4), ("0<k<=3", 3), ("0<=k<3", 3), ("0<k<3", 2)] {
        let g = Sets::new().half(8.0).shape(&format!("⦃(k,j)∣k∈ℤ,{range},j∈⦃0,1⦄,k+j>=0⦄"));
        assert_eq!(g.points.len(), 2 * n, "{range}");
    }
}

#[test]
fn undefined_pairs_have_no_point() {
    // 1/(a − b) は a = b で値が無い: ±1, ±1/2 の 4 点。条件の中でも、値が無ければ成り立たない
    let l = "⦃0,1,2⦄";
    only_points(&Sets::new(), &format!("⦃1/(a-b)∣a∈{l},b∈{l}⦄"), &line(&[-1.0, -0.5, 0.5, 1.0]));
    only_points(&Sets::new(), &format!("⦃(a,a+b)∣a∈{l},b∈{l},c∈⦃1⦄,1/(a-b)>=c⦄"), &at(&[(1.0, 1.0), (2.0, 3.0)]));
}

#[test]
fn large_inputs_say_how_far_they_went() {
    // 上限は無い: 5000 個の並び（10⁴ 以下の偶数）
    let evens = format!("⦃{}⦄", (1..=5000).map(|k| (2 * k).to_string()).collect::<Vec<_>>().join(","));
    counts(&Sets::new().shape(&format!("⦃(k/2000,mod(k,3))∣k∈{evens},k≠1⦄")), 5000, 5000);
    // 10¹² 組は時間で区切り、どこまで調べたかを書く
    let kind = Sets::new().read("⦃(mod(a,7),mod(b,5))∣a∈ℤ,b∈ℤ,1<=a<=10^6,1<=b<=10^6,a+b>0⦄").unwrap();
    // b が先に動くので、調べた a の値 1 つごとに、b の余り 0〜4 の 5 点が全部出る（a の余りは 7 通り）
    let whole = (1..=7).any(|a| kind.contains(&format!("→ 点 {} 個", 5 * a)));
    assert!(kind.contains("まで") && kind.contains("調べた") && whole, "{kind}");
}

/// 時間（区切りで測る）: 100³ 組のピタゴラスの組が 1.5 秒以内（クラウドの実測は記録に）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで node scripts/timing.mjs")]
fn a_million_inputs_are_fast() {
    let l = "∈ℤ,1<=";
    let row = format!("⦃(a,a+b)∣a{l}a<=100,b{l}b<=100,c{l}c<=100,a^2+b^2=c^2⦄");
    let start = std::time::Instant::now();
    let kind = Sets::new().read(&row).unwrap();
    println!("{} ms {kind}", start.elapsed().as_millis());
    // 斜辺が 100 以下の直角三角形は 52 個、向きを分けて 104 組
    assert!(kind.contains("入力 104 組 → 点 104 個") && start.elapsed().as_millis() < 1500, "{kind}");
}

// ---------------------------------------------------------------------------
// 性質（文書 26 の 2.5）
// ---------------------------------------------------------------------------

#[test]
fn names_do_not_matter() {
    let s = Sets::new().half(8.0);
    for row in ["⦃($+j,j)∣$∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd($,j)=1⦄", "⦃$/q∣$∈ℤ,q∈⦃1,2,3,4⦄,0<=$<=q⦄", "⦃($+u,u)∣$∈⦃0,1,2⦄,0<=u<=1,mod($,2)=0⦄"] {
        s.names(row, &["k", "t", "s", "i", "y", "a", "m"]);
        // 同じ名前のスライダーがあっても同じ
        let plain = s.shape(&row.replace('$', "k"));
        let slid = s.clone().slider("k", 2.0).shape(&row.replace('$', "k"));
        assert_eq!(plain.bits, slid.bits, "{row}");
    }
}

#[test]
fn order_of_conditions_does_not_matter() {
    let s = Sets::new().half(8.0);
    let parts = [vec!["k∈⦃1,2,3⦄", "j∈⦃1,2,3⦄", "gcd(k,j)=1"], vec!["k∈ℤ", "1<=k<=3", "j∈⦃1,2,3⦄", "k<=j"], vec!["k∈⦃1,2,3⦄", "0<=j<=1", "gcd(k,2)=1"]];
    for p in parts {
        let first = format!("⦃(k+j,j)∣{}⦄", p.join(","));
        for turn in 1..p.len() {
            let mut q = p.clone();
            q.rotate_left(turn);
            s.same(&first, &format!("⦃(k+j,j)∣{}⦄", q.join(",")));
        }
        let back: Vec<&str> = p.iter().rev().copied().collect();
        s.same(&first, &format!("⦃(k+j,j)∣{}⦄", back.join(",")));
    }
}

#[test]
fn named_ranges_are_the_same() {
    let direct = "⦃(k+j,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd(k,j)=1⦄";
    for def in ["A=⦃1,2,3⦄", "A=⦃n∣n∈ℤ,1<=n<=3⦄", "A=⦃n+1∣n∈⦃0,1,2⦄⦄", "A=⦃1,2⦄∪⦃3⦄", "A=⦃n∣n∈ℤ,0<=n<=3⦄∖⦃0⦄"] {
        let s = Sets::new().half(8.0).def(def);
        s.same("⦃(k+j,j)∣k∈A,j∈A,gcd(k,j)=1⦄", direct);
        s.same("⦃(k+j,j)∣(k,j)∈A×A,gcd(k,j)=1⦄", direct);
    }
    let s = Sets::new().half(8.0).def("A=⦃0,1,2⦄");
    s.same("⦃(m+t,t)∣m∈A,0<=t<=1,m≠1⦄", "⦃(m+t,t)∣m∈⦃0,2⦄,0<=t<=1⦄");
}

#[test]
fn ways_of_writing_are_the_same() {
    let s = Sets::new().half(12.0);
    let direct = "⦃1,2,3,4,6,9⦄".trim_matches(|c| c == '⦃' || c == '⦄').split(',').map(|v| v.parse().unwrap()).collect::<Vec<f64>>();
    only_points(&s, "⦃m*n∣(m,n)∈⦃1,2,3⦄×⦃1,2,3⦄⦄", &line(&direct));
    only_points(&s, "⦃m*n∣m∈ℕ,n∈ℕ,m<=3,n<=3⦄", &line(&direct));
    only_points(&s, "⦃m*n∣m∈ℤ,n∈ℤ,0<m<4,(n=1)∨(n=2)∨(n=3)⦄", &line(&direct));
}

#[test]
fn empty_ranges_are_empty() {
    let s = Sets::new();
    for row in ["⦃(k,1)∣k∈∅⦄", "⦃k+j∣k∈∅,j∈⦃1,2⦄⦄", "⦃(k+j,j)∣k∈⦃1,2⦄,j∈⦃1,2⦄,k+j>9⦄", "⦃k+j∣k∈ℤ,k^2<0,j∈⦃1,2⦄⦄", "⦃(k+t,t)∣k∈⦃1,2⦄,0<=t<=1,k^2>9⦄"] {
        assert!(s.shape(row).is_empty(), "{row}: {:?}", s.shape(row));
    }
}

#[test]
fn one_more_point_is_one_more_point() {
    let s = Sets::new().half(8.0);
    let a = s.shape("⦃(k+j,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd(k,j)=1⦄");
    let b = s.shape("⦃(k+j,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd(k,j)=1⦄∪⦃(-2,-2)⦄");
    assert_eq!((a.points.len() + 1, b.ends.len(), b.triangles), (b.points.len(), 0, 0));
}

#[test]
fn fineness_does_not_matter() {
    for row in ["⦃(k+j,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,gcd(k,j)=1⦄", "⦃(m+t,t)∣m∈⦃0,1,2⦄,0<=t<=1,mod(m,2)=0⦄", "⦃e^(i*t)∣0<=t<=pi⦄"] {
        Sets::new().half(8.0).steady(row);
    }
}

#[test]
fn sliders_in_the_set_are_reported() {
    let s = Sets::new().half(8.0).slider("c", 2.0);
    only_points(&s, "⦃(c*k,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,k+j=c+1⦄", &at(&[(2.0, 2.0), (4.0, 1.0)]));
    let params: graph_core::eval::Params = [("c".to_string(), num_complex::Complex64::new(2.0, 0.0))].into_iter().collect();
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let look = graph_core::views::look("⦃(k,j)∣k∈⦃1,2,3⦄,j∈⦃1,2,3⦄,k+j<c+1,gcd(k,j)=1⦄", &params, &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap();
    assert_eq!(look.used_params, ["c"]);
}
