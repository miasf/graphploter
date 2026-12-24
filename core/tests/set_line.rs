//! 数直線の芯（文書 26 の SN4）: 変数 1 つの条件・像を、点と区間の並びとして描く。
//! 答えは手計算。箱は ±5（区間が箱の縁まで続くときは、少し外まで描く）

#[path = "common/sets.rs"]
mod sets;

use sets::{openings, Sets, Shape};
use std::f64::consts::{E, FRAC_PI_2, PI};

const INF: f64 = f64::INFINITY;

/// 数直線の図: 点・線分（箱の外まで続く端は ±∞）・○
#[derive(Debug, Clone, PartialEq)]
struct Line {
    points: Vec<f64>,
    spans: Vec<(f64, f64)>,
    holes: Vec<f64>,
}

fn line_of(g: &Shape, half: f64) -> Line {
    let far = |x: f64| if x >= half { INF } else if x <= -half { -INF } else { x };
    assert!(g.points.iter().chain(&g.ends).chain(&g.holes).all(|p| p[1] == 0.0 && p[2] == 0.0), "数直線の外にある: {g:?}");
    let ends: Vec<f64> = g.ends.iter().map(|p| far(p[0])).collect();
    assert_eq!(ends.len() % 2, 0, "{g:?}");
    Line {
        points: g.xs().into_iter().filter(|x| x.abs() <= half).collect(),
        spans: ends.chunks(2).map(|c| (c[0], c[1])).collect(),
        holes: g.holes.iter().map(|p| p[0]).filter(|x| x.abs() <= half).collect(),
    }
}

/// 図の座標は 32 ビット
fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-6 * b.abs().max(1e-3)
}

#[track_caller]
fn check(s: &Sets, row: &str, points: &[f64], spans: &[(f64, f64)], holes: &[f64]) {
    check_in(s, 5.0, row, points, spans, holes)
}

#[track_caller]
fn check_in(s: &Sets, half: f64, row: &str, points: &[f64], spans: &[(f64, f64)], holes: &[f64]) {
    let g = s.shape(row);
    let got = line_of(&g, half);
    let all = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| same(*p, *q));
    // 道具の線の端は、同じ点で終わる 2 本の線（○ をはさむ [0, 1) と (1, 2]）を 1 本につなぐので、答えも同じようにする
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for &(lo, hi) in spans {
        match joined.last_mut() {
            Some(last) if last.1 == lo => last.1 = hi,
            _ => joined.push((lo, hi)),
        }
    }
    let flat = |v: &[(f64, f64)]| v.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<_>>();
    assert!(
        all(&got.points, points) && all(&flat(&got.spans), &flat(&joined)) && all(&got.holes, holes),
        "{row}\n  図: {got:?}\n  答え: 点 {points:?}・線 {joined:?}・○ {holes:?}"
    );
}

type Case = (&'static str, Vec<f64>, Vec<(f64, f64)>, Vec<f64>);

/// 節の表の左の列（条件）
fn conditions() -> Vec<Case> {
    vec![
        ("⦃x∣cos(x)=0⦄", vec![-3.0 * FRAC_PI_2, -FRAC_PI_2, FRAC_PI_2, 3.0 * FRAC_PI_2], vec![], vec![]),
        ("⦃x∣sin(x)=1⦄", vec![-3.0 * FRAC_PI_2, FRAC_PI_2], vec![], vec![]),
        ("⦃x∣abs(x-1)=2⦄", vec![-1.0, 3.0], vec![], vec![]),
        ("⦃x∣2^x=8⦄", vec![3.0], vec![], vec![]),
        ("⦃x∣(x+2)^2<=0⦄", vec![-2.0], vec![], vec![]),
        ("⦃x∣x^2*(x-3)>=0⦄", vec![0.0], vec![(3.0, INF)], vec![]),
        ("⦃x∣x^2*(x-1)^2>0⦄", vec![], vec![(-INF, 0.0), (0.0, 1.0), (1.0, INF)], vec![0.0, 1.0]),
        ("⦃x∣sqrt(x-1)<=1⦄", vec![], vec![(1.0, 2.0)], vec![]),
        ("⦃x∣1/x>0⦄", vec![], vec![(0.0, INF)], vec![0.0]),
        ("⦃x∣x^2<0⦄", vec![], vec![], vec![]),
    ]
}

/// 右の列の上（ℤ・ℕ）
fn integers() -> Vec<Case> {
    vec![
        ("⦃x∣x∈ℤ,x^2<10⦄", vec![-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0], vec![], vec![]),
        ("⦃x∣x∈ℤ,x^2≠4⦄", vec![-5.0, -4.0, -3.0, -1.0, 0.0, 1.0, 3.0, 4.0, 5.0], vec![], vec![]),
        ("⦃x∣x∈ℤ,sin(x)>0⦄", vec![-5.0, -4.0, 1.0, 2.0, 3.0], vec![], vec![]),
        ("⦃x∣x∈ℕ,x<4⦄", vec![1.0, 2.0, 3.0], vec![], vec![]),
        ("⦃n∣n∈ℤ,3∣n⦄", vec![-3.0, 0.0, 3.0], vec![], vec![]),
    ]
}

/// 右の列の下（像）
fn images() -> Vec<Case> {
    vec![
        ("⦃t^2∣-1<t<2⦄", vec![], vec![(0.0, 4.0)], vec![4.0]),
        ("⦃t/sqrt(1+t^2)∣t∈ℝ⦄", vec![], vec![(-1.0, 1.0)], vec![-1.0, 1.0]),
        ("⦃t/(1+t^2)∣t∈ℝ⦄", vec![], vec![(-0.5, 0.5)], vec![]),
        ("⦃1/(1+t^2)∣t∈ℝ⦄", vec![], vec![(0.0, 1.0)], vec![0.0]),
        ("⦃1/t∣0<t<=1⦄", vec![], vec![(1.0, INF)], vec![]),
    ]
}

#[test]
fn table_conditions() {
    for (row, p, l, h) in conditions() {
        check(&Sets::new(), row, &p, &l, &h);
    }
}

#[test]
fn table_integers() {
    for (row, p, l, h) in integers() {
        check(&Sets::new(), row, &p, &l, &h);
    }
}

#[test]
fn table_images() {
    for (row, p, l, h) in images() {
        check(&Sets::new(), row, &p, &l, &h);
    }
}

/// 2.5 の「細かさ」: 点・線の端・○ の数が、陰関数の細かさ 6 通りで同じ
#[test]
fn table_is_steady() {
    for (row, ..) in conditions().into_iter().chain(integers()).chain(images()) {
        Sets::new().steady(row);
    }
}

/// 表示範囲を変えても、見えている所の答えは同じ（端・○ の位置と数）
#[test]
fn the_view_does_not_move_the_answer() {
    for half in [2.5, 5.0, 7.3, 40.0] {
        let s = Sets::new().half(half);
        let zeros: Vec<f64> = (-100..100).map(|k| (k as f64 + 0.5) * PI).filter(|x| x.abs() <= half).collect();
        check_in(&s, half, "⦃x∣cos(x)=0⦄", &zeros, &[], &[]);
        let ints: Vec<f64> = (-100..=100).map(f64::from).filter(|x| x.abs() <= half && x.rem_euclid(3.0) == 0.0).collect();
        check_in(&s, half, "⦃n∣n∈ℤ,3∣n⦄", &ints, &[], &[]);
        check_in(&s, half, "⦃t/sqrt(1+t^2)∣t∈ℝ⦄", &[], &[(-1.0, 1.0)], &[-1.0, 1.0]);
        check_in(&s, half, "⦃x∣x^2*(x-1)^2>0⦄", &[], &[(-INF, 0.0), (0.0, 1.0), (1.0, INF)], &[0.0, 1.0]);
    }
}

/// 2.5 の「端」: 4 通りで、端の開閉だけが変わる（長さは同じ）
#[test]
fn openings_change_only_the_ends() {
    let s = Sets::new();
    for (range, a, b) in openings("-1", "2") {
        let (lo, hi) = (if a { "<" } else { "<=" }, if b { "<" } else { "<=" });
        let holes = |x: f64, y: f64| {
            let mut v: Vec<f64> = [(a, x), (b, y)].iter().filter(|h| h.0).map(|h| h.1).collect();
            v.sort_by(f64::total_cmp);
            v
        };
        check(&s, &format!("⦃x∣x∈{range}⦄"), &[], &[(-1.0, 2.0)], &holes(-1.0, 2.0));
        check(&s, &format!("⦃t∣-1{lo}t{hi}2⦄"), &[], &[(-1.0, 2.0)], &holes(-1.0, 2.0));
        // 減る像（端が入れ替わる）・折り返す像（下の端 0 は内側で取られる）・曲がった像
        check(&s, &format!("⦃1-t∣t∈{range}⦄"), &[], &[(-1.0, 2.0)], &holes(2.0, -1.0));
        check(&s, &format!("⦃t^2∣t∈{range}⦄"), &[], &[(0.0, 4.0)], &if b { vec![4.0] } else { vec![] });
        check(&s, &format!("⦃2^t∣t∈{range}⦄"), &[], &[(0.5, 4.0)], &holes(0.5, 4.0));
        // 1 次でない条件の端
        check(&s, &format!("⦃x∣-1{lo}x^3{hi}8⦄"), &[], &[(-1.0, 2.0)], &holes(-1.0, 2.0));
        check(&s, &format!("⦃x∣1/2{lo}2^x{hi}4⦄"), &[], &[(-1.0, 2.0)], &holes(-1.0, 2.0));
    }
}

/// 2.5 の「書き方」: ∃・像・直接の条件が同じ図
#[test]
fn spellings_agree() {
    let s = Sets::new();
    s.same("⦃t^2∣t∈[0,2]⦄", "⦃x∣0<=x<=4⦄");
    s.same("⦃x∣@exists(t,0,2) x=t^2⦄", "⦃x∣0<=x<=4⦄");
    s.same("⦃t^2∣t∈⦃-1,0,2⦄⦄", "⦃x∣x∈⦃0,1,4⦄⦄");
    s.same("⦃x∣x^2=2⦄", "⦃x∣x^4=4⦄");
    s.same("⦃x∣x^2=2⦄", "⦃x∣(x^2-2)^2<=0⦄");
    s.same("⦃x∣abs(x)>1⦄", "⦃x∣x<-1∨x>1⦄");
    s.same("⦃x∣¬(x^2<=1)⦄", "⦃x∣x^2>1⦄");
    s.same("⦃x∣x∈ℤ,abs(x)<=2⦄", "⦃x∣x∈⦃-2,-1,0,1,2⦄⦄");
    s.same("⦃n∣n∈ℤ,mod(n,2)=0,abs(n)<5⦄", "⦃2k∣k∈ℤ,-2<=k<=2⦄");
    s.same("⦃x∣0<=x<1∨1<=x<=2⦄", "⦃x∣0<=x<=2⦄");
}

/// 2.5 の「名前」: 座標の名前でも、ほかの文字でも、ビットまで同じ
#[test]
fn names_do_not_matter() {
    let s = Sets::new();
    for row in ["⦃$∣$∈ℤ,$^2<10⦄", "⦃$∣$∈ℤ,3∣$⦄", "⦃$∣0<$<=2⦄", "⦃$^2∣-1<$<2⦄", "⦃$/(1+$^2)∣$∈ℝ⦄", "⦃$∣$∈[-3,3],cos($)=0⦄"] {
        s.names(row, &["x", "t", "s", "k", "y", "a"]);
    }
}

/// 数の判定・大小の条件の整数の集合も、どの文字でも数直線の上の点
#[test]
fn integers_with_any_letter() {
    let s = Sets::new().half(10.0);
    for n in ["x", "n", "i"] {
        let at = |row: &str| s.shape(&row.replace('$', n)).xs();
        assert_eq!(at("⦃$∣$∈ℤ,isprime ($)=1⦄"), [2.0, 3.0, 5.0, 7.0]);
        assert_eq!(at("⦃$∣$∈ℤ,$>7⦄"), [8.0, 9.0, 10.0]);
        assert_eq!(at("⦃$∣$∈ℕ,gcd($,6)=1⦄"), [1.0, 5.0, 7.0]);
    }
}

/// 2.5 の「孤立点」: 点を 1 つ足すと、点が 1 つ増えるだけ
#[test]
fn an_extra_point_adds_one_point() {
    let s = Sets::new();
    let (a, b) = (s.shape("⦃x∣0<x<1⦄"), s.shape("⦃x∣0<x<1∨x=3⦄"));
    assert_eq!((&a.ends, &a.holes, a.solid), (&b.ends, &b.holes, b.solid));
    assert_eq!((a.xs(), b.xs()), (vec![], vec![3.0]));
}

/// 空の集合は誤りにしない
#[test]
fn empty_sets() {
    let s = Sets::new();
    for row in ["⦃x∣x^2+1=0⦄", "⦃x∣cos(x)=2⦄", "⦃x∣x∈ℤ,x^2=2⦄", "⦃x∣x∈ℤ,0<x,x^2<1⦄", "⦃t^2∣t∈(1,1)⦄", "⦃t^2∣2<t<1⦄", "⦃x∣ln(x)<0,x<0⦄", "⦃x∣x^2=2,x<-2⦄"] {
        assert!(s.shape(row).is_empty(), "{row}: {:?}", s.shape(row));
    }
}

/// 節に無い例: 重解・接する点・値の無い所・跳ぶ関数・三角と多項式の混ざり
#[test]
fn other_conditions() {
    let s = Sets::new();
    // 展開した 3 重解・5 重解（数値だと 0.01 ほどの幅が 0 に見える）
    check(&s, "⦃x∣x^3-3x^2+3x-1=0⦄", &[1.0], &[], &[]);
    check(&s, "⦃x∣x^5-5x^4+10x^3-10x^2+5x-1>=0⦄", &[], &[(1.0, INF)], &[]);
    // x − sin x は 0 で 3 次に接する。x² + cos x ≤ 1 は等号が 0 だけ
    check(&s, "⦃x∣x-sin(x)=0⦄", &[0.0], &[], &[]);
    check(&s, "⦃x∣x^2+cos(x)<=1⦄", &[0.0], &[], &[]);
    check(&s, "⦃x∣e^x=x+1⦄", &[0.0], &[], &[]);
    check(&s, "⦃x∣e^x>x+1⦄", &[], &[(-INF, 0.0), (0.0, INF)], &[0.0]);
    // 値の無い所: 縁が入る・入らない
    check(&s, "⦃x∣ln(x)<=0⦄", &[], &[(0.0, 1.0)], &[0.0]);
    check(&s, "⦃x∣sqrt(4-x^2)>=0⦄", &[], &[(-2.0, 2.0)], &[]);
    check(&s, "⦃x∣1/sqrt(4-x^2)>0⦄", &[], &[(-2.0, 2.0)], &[-2.0, 2.0]);
    check(&s, "⦃x∣x/x=1⦄", &[], &[(-INF, 0.0), (0.0, INF)], &[0.0]);
    check(&s, "⦃x∣sqrt(x)*sqrt(x)=x⦄", &[], &[(0.0, INF)], &[]);
    // 跳ぶ関数
    check(&s, "⦃x∣floor(x)=2⦄", &[], &[(2.0, 3.0)], &[3.0]);
    check(&s, "⦃x∣floor(x)>=2⦄", &[], &[(2.0, INF)], &[]);
    check(&s, "⦃x∣tan(x)=1,abs(x)<4⦄", &[-3.0 * PI / 4.0, PI / 4.0, 5.0 * PI / 4.0], &[], &[]);
    check(&s, "⦃x∣tan(x)>=0,0<x<4⦄", &[], &[(0.0, FRAC_PI_2), (PI, 4.0)], &[0.0, FRAC_PI_2, 4.0]);
    check(&s, "⦃x∣tan(x)>x,abs(x)<2⦄", &[], &[(-2.0, -FRAC_PI_2), (0.0, FRAC_PI_2)], &[-2.0, -FRAC_PI_2, 0.0, FRAC_PI_2]);
    // 等式が区間で成り立つ
    check(&s, "⦃x∣abs(x)=x⦄", &[], &[(0.0, INF)], &[]);
    check(&s, "⦃x∣abs(x)+abs(x-1)=1⦄", &[], &[(0.0, 1.0)], &[]);
    check(&s, "⦃x∣sin(x)^2+cos(x)^2=1⦄", &[], &[(-INF, INF)], &[]);
    // 2 つの条件の端が同じ点（丸めが違っても、入る・入らないは条件のとおり）
    check(&s, "⦃x∣x^2=2,x<sqrt(2)⦄", &[-(2f64.sqrt())], &[], &[]);
    check(&s, "⦃x∣x^2=2,x<=sqrt(2)⦄", &[-(2f64.sqrt()), 2f64.sqrt()], &[], &[]);
    check(&s, "⦃x∣x^2<=2,x>=sqrt(2)⦄", &[2f64.sqrt()], &[], &[]);
    // ≠ は 1 点だけ除く。除いた点が集合の外なら ○ を付けない
    check(&s, "⦃x∣0<=x<=2,x≠1⦄", &[], &[(0.0, 1.0), (1.0, 2.0)], &[1.0]);
    check(&s, "⦃x∣0<=x<=2,x≠3⦄", &[], &[(0.0, 2.0)], &[]);
    check(&s, "⦃x∣x∉ℤ,0<=x<=2⦄", &[], &[(0.0, 1.0), (1.0, 2.0)], &[0.0, 1.0, 2.0]);
}

/// 節に無い像: 極・跳び・振動・対数・定数・条件つき
#[test]
fn other_images() {
    let s = Sets::new();
    check(&s, "⦃sin(t)∣t∈ℝ⦄", &[], &[(-1.0, 1.0)], &[]);
    check(&s, "⦃sin(1/t)∣0<t<1⦄", &[], &[(-1.0, 1.0)], &[]);
    check(&s, "⦃1/t∣-1<=t<=1⦄", &[], &[(-INF, -1.0), (1.0, INF)], &[]);
    check(&s, "⦃e^t∣t∈ℝ⦄", &[], &[(0.0, INF)], &[0.0]);
    check(&s, "⦃atan(t)∣t∈ℝ⦄", &[], &[(-FRAC_PI_2, FRAC_PI_2)], &[-FRAC_PI_2, FRAC_PI_2]);
    check(&s, "⦃e^(-t^2)∣t∈ℝ⦄", &[], &[(0.0, 1.0)], &[0.0]);
    check(&s, "⦃e^t∣-1<=t<=1⦄", &[], &[(1.0 / E, E)], &[]);
    check(&s, "⦃floor(t)∣0<=t<3⦄", &[0.0, 1.0, 2.0], &[], &[]);
    check(&s, "⦃floor(t)∣0<=t<=3⦄", &[0.0, 1.0, 2.0, 3.0], &[], &[]);
    check(&s, "⦃3∣0<=t<=3⦄", &[3.0], &[], &[]);
    check(&s, "⦃t^3-3t∣-2<t<2⦄", &[], &[(-2.0, 2.0)], &[]);
    check(&s, "⦃t^2∣t^2>1⦄", &[], &[(1.0, INF)], &[1.0]);
    check(&s, "⦃2t∣t∈ℝ,cos(t)=0,abs(t)<2⦄", &[-PI, PI], &[], &[]);
    check(&s, "⦃t^2∣-1<=t<=1,t≠0⦄", &[], &[(0.0, 1.0)], &[0.0]);
    // 除いた値が、ほかの t で取られる
    check(&s, "⦃t^2∣-1<=t<=1,t≠1⦄", &[], &[(0.0, 1.0)], &[]);
    // 遠くで導関数が丸めで 0 になる式（いつも一定とみなさない）
    check(&s, "⦃t^3/(1+t^2)^(3/2)∣t∈ℝ⦄", &[], &[(-1.0, 1.0)], &[-1.0, 1.0]);
    check(&s, "⦃t*e^(-t)∣t∈ℝ⦄", &[], &[(-INF, 1.0 / E)], &[]);
    check(&s, "⦃t*e^(-t)∣t>=0⦄", &[], &[(0.0, 1.0 / E)], &[]);
    check(&s, "⦃tanh(t)∣t∈ℝ⦄", &[], &[(-1.0, 1.0)], &[-1.0, 1.0]);
    check(&s, "⦃t/(e^t+1)∣t<=0⦄", &[], &[(-INF, 0.0)], &[]);
    // 標本では決まらない極限（桁落ち・あふれ）
    check(&s, "⦃sqrt(t+1)-sqrt(t)∣t>=0⦄", &[], &[(0.0, 1.0)], &[0.0]);
    check(&s, "⦃(1+1/t)^t∣t>0⦄", &[], &[(1.0, E)], &[1.0, E]);
    check(&s, "⦃ln(1+e^t)∣t∈ℝ⦄", &[], &[(0.0, INF)], &[0.0]);
    check(&s, "⦃e^(1/t)∣t≠0⦄", &[], &[(0.0, 1.0), (1.0, INF)], &[0.0, 1.0]);
    check(&s, "⦃cos(t)+cos(2t)∣t∈ℝ⦄", &[], &[(-1.125, 2.0)], &[]);
    // sin t / t は 0 で値が無い。上限 1 は取られない
    check(&s, "⦃sin(t)/t∣-1<=t<=1⦄", &[], &[(1f64.sin(), 1.0)], &[1.0]);
}

/// スライダーを含む条件は、スライダーの値で点の数が変わる
#[test]
fn sliders() {
    let with = |a: f64| Sets::new().slider("a", a);
    check(&with(4.0), "⦃x∣x^2=a⦄", &[-2.0, 2.0], &[], &[]);
    check(&with(0.0), "⦃x∣x^2=a⦄", &[0.0], &[], &[]);
    check(&with(-1.0), "⦃x∣x^2=a⦄", &[], &[], &[]);
    check(&with(1.0), "⦃x∣sin(x)>=a⦄", &[-3.0 * FRAC_PI_2, FRAC_PI_2], &[], &[]);
    check(&with(0.1), "⦃x∣x∈ℤ,x/10=a⦄", &[1.0], &[], &[]);
    check(&with(2.0), "⦃t^a∣-1<t<2⦄", &[], &[(0.0, 4.0)], &[4.0]);
}

/// 曲線（要素が 2 成分以上）も、同じ条件の答えから作る
#[test]
fn curves_from_the_same_answer() {
    let s = Sets::new();
    let g = s.shape("⦃(x,x^2)∣x∈ℤ,x^2<5⦄");
    let xy: Vec<(f64, f64)> = g.points.iter().map(|p| (p[0], p[1])).collect();
    assert_eq!(xy, [(-2.0, 4.0), (-1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (2.0, 4.0)]);
    assert_eq!(g.solid, 0.0);
    let g = s.shape("⦃(t,1)∣cos(t)=0,0<t<5⦄");
    assert!(g.points.len() == 2 && same(g.points[0][0], FRAC_PI_2) && same(g.points[1][0], 3.0 * FRAC_PI_2), "{g:?}");
    let g = s.shape("⦃(t,2t)∣t^2>=1,abs(t)<=2⦄");
    let ends: Vec<(f64, f64)> = g.ends.iter().map(|p| (p[0], p[1])).collect();
    assert_eq!(ends, [(-2.0, -4.0), (-1.0, -2.0), (1.0, 2.0), (2.0, 4.0)]);
    s.steady("⦃(t,1)∣cos(t)=0,0<t<5⦄");
}

/// 整数の座標と ≠（平面の条件。≠ で消えるはずの点が残っていた）
#[test]
fn excluded_integers_in_the_plane() {
    let g = Sets::new().shape("⦃(x,y)∣x∈ℤ,y=0,-2<=x<=2,x≠1⦄");
    assert_eq!(g.xs(), [-2.0, -1.0, 0.0, 2.0]);
}

/// d∣n は d ≥ 1 で割り切れること。0 はどの数でも割り切れる（D8）
#[test]
fn divides() {
    let s = Sets::new().half(8.0);
    check_in(&s, 8.0, "⦃n∣n∈ℤ,n∣6⦄", &[-6.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 6.0], &[], &[]);
    check_in(&s, 8.0, "⦃n∣n∈ℤ,¬(2∣n),0<n<8⦄", &[1.0, 3.0, 5.0, 7.0], &[], &[]);
    s.member("⦃n∣n∈ℤ,2∣n⦄", &[0.0, 4.0, -6.0], &[3.0, 0.5]);
    // 約数の側（負の約数も）: 0 の約数は整数の全部（0 = n·0。文書 26 の D8）
    for (a, want) in [(6.0, vec![-6.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 6.0]), (1.0, vec![-1.0, 1.0]), (0.0, (-8..=8).map(f64::from).collect())] {
        check_in(&Sets::new().half(8.0).slider("a", a), 8.0, "⦃n∣n∈ℤ,n∣a⦄", &want, &[], &[]);
    }
    // 約数の和は、n ≠ 0 なら今までどおり。n = 0 は約数に限りが無い（止まらない計算にしない）
    assert!(Sets::new().read("@sumset(d; d∣12) d=28").unwrap().contains("（真）"));
    assert!(Sets::new().slider("a", 0.0).error("@sumset(d; d∣a) d").contains("範囲"));
    // 平面の点でも、n = 0 の列に m の全部が入る（0 が割り切るのは 0 だけ）
    let g = Sets::new().shape("⦃(m,n)∣m∈⦃0,1,2,3⦄,n∈⦃0,1,2,3⦄,m∣n⦄");
    let xy: Vec<(f64, f64)> = g.points.iter().map(|p| (p[0], p[1])).collect();
    assert_eq!(xy, [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (1.0, 2.0), (1.0, 3.0), (2.0, 0.0), (2.0, 2.0), (3.0, 0.0), (3.0, 3.0)]);
    // 0 で割り切れる数は 0 だけ
    check_in(&s, 8.0, "⦃n∣n∈ℤ,0∣n⦄", &[0.0], &[], &[]);
}

/// 零点が限りなくある集合は、区切って、そう書く。見つけた点は正しい
#[test]
fn infinitely_many_zeros_are_announced() {
    let s = Sets::new().half(1.0);
    let row = "⦃x∣sin(1/x)=0⦄";
    let kind = s.mesh(row).kind();
    assert!(kind.contains("ほかにもあるかもしれません"), "{kind}");
    let xs = s.shape(row).xs();
    for k in 1..20 {
        let x = 1.0 / (k as f64 * PI);
        assert!(xs.iter().any(|p| same(*p, x)) && xs.iter().any(|p| same(*p, -x)), "1/{k}π が無い");
    }
    // 高い次数で接して、丸めで場所の決まらない零点（cosh x⁵ = 1 は x = 0 だけ）も、黙って空にしない
    assert!(Sets::new().mesh("⦃x∣cosh(x^5)<=1⦄").kind().contains("ほかにもあるかもしれません"));
    // 桁落ちで端が取られるかを決められない像も、黙って閉じた端にしない（正しくは ±1 は取られない）
    assert!(Sets::new().mesh("⦃(e^t-e^(-t))/(e^t+e^(-t))∣t∈ℝ⦄").kind().contains("ほかにもあるかもしれません"));
    // ふつうの集合には付けない
    for row in ["⦃x∣cos(x)=0⦄", "⦃t/sqrt(1+t^2)∣t∈ℝ⦄", "⦃sin(t)∣t∈ℝ⦄", "⦃x∣1/x>0⦄", "⦃floor(t)∣t∈ℝ⦄"] {
        assert!(!Sets::new().mesh(row).kind().contains("ほかにも"), "{row}");
    }
}

/// 書き間違い・使えない名前は、今までどおり誤りの文
#[test]
fn mistakes_are_errors() {
    let s = Sets::new();
    assert!(s.error("⦃x∣x=q⦄").contains('q'));
    assert!(!s.error("⦃x∣x^2=⦄").is_empty());
    // 有理数を動かす像は描ける（文書 27 の NQ5）。動かす文字が 2 つのものは、まだ誤り
    assert!(s.mesh("⦃n∣n∈ℚ⦄").kind().contains("有理数 ℚ の像"));
    assert!(s.error("⦃(m,n)∣m,n∈ℚ⦄").contains("1 つ"));
}

/// 点の列と集積点（文書 11 の PT3）はそのまま
#[test]
fn sequences_stay() {
    let s = Sets::new();
    assert!(s.mesh("⦃1/n∣n∈ℕ⦄").kind().contains("点の列"));
    assert!(s.mesh("⦃(1/n,0)∣n∈ℕ⦄").kind().contains("点の列"));
}
