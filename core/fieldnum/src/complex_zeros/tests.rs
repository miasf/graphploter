//! 手計算の答えと比べる

use super::above::{finer, found, starts, table, Rule};
use super::far::{ends, homogeneous, seen, window};
use super::poly::{roots, Poly};
use super::shapes::{contour, fill, surface, Grid};
use super::sheets::{flats, lines, sheets};
use super::tangent::{tangents, turned};
use super::*;

fn poly(terms: &[(&[u32], f64)]) -> Poly {
    Poly::new(terms[0].0.len(), terms.iter().map(|(e, c)| (e.to_vec(), z(*c, 0.0))))
}

fn circle(c: f64) -> Poly {
    poly(&[(&[2, 0], 1.0), (&[0, 2], 1.0), (&[0, 0], -c)])
}

fn len(q: &[f64]) -> f64 {
    dot(q, q).sqrt()
}

/// 値がいつも実数の $z\bar z+w\bar w-1$ と、$w-\bar z$
struct Ball;
impl Field for Ball {
    fn n(&self) -> usize {
        2
    }
    fn value(&self, at: &[Z]) -> Z {
        z(at[0].norm2() + at[1].norm2() - 1.0, 0.0)
    }
    fn real(&self) -> bool {
        true
    }
    fn holomorphic(&self) -> bool {
        false
    }
}
struct Mirror;
impl Field for Mirror {
    fn n(&self) -> usize {
        2
    }
    fn value(&self, at: &[Z]) -> Z {
        at[1] - at[0].conj()
    }
    fn holomorphic(&self) -> bool {
        false
    }
}

#[test]
fn roots_are_found_with_their_multiplicity() {
    for c in [vec![-6.0, 11.0, -6.0, 1.0], vec![1.0, 0.0, 0.0, 0.0, 1.0], vec![0.0, 0.0, 2.0, 1.0], vec![5.0], vec![1.0, 1e-9, 1.0]] {
        let c: Vec<Z> = c.iter().map(|x| z(*x, 0.0)).collect();
        let r = roots(&c);
        assert_eq!(r.len(), c.len() - 1);
        for x in &r {
            let v = c.iter().rev().fold(Z::ZERO, |v, a| v * *x + *a);
            assert!(v.abs() < 1e-10, "{x:?}: {v:?}");
        }
    }
}

/// $z^2+w^2=1$ は $\sqrt{r^2-1}$（$r\ge1$）、$=-1$ は $\sqrt{r^2+1}$
#[test]
fn circle_above_the_real_plane() {
    let (one, minus) = (Rule::of(&circle(1.0)).unwrap(), Rule::of(&circle(-1.0)).unwrap());
    for p in [[2.0, 0.0], [0.6, 0.8], [1.0, 1.0], [-3.0, 0.5], [0.3, 0.2], [0.0, 0.0], [0.0, -1.5]] {
        let r2: f64 = dot(&p, &p);
        match one.least(&p) {
            Some(q) => {
                assert!(r2 > 1.0 - 1e-12, "{p:?}");
                assert!((len(&q) - (r2 - 1.0).max(0.0).sqrt()).abs() < 1e-12);
                assert!(circle(1.0).value(&[z(p[0], q[0]), z(p[1], q[1])]).abs() < 1e-12);
            }
            None => assert!(r2 < 1.0, "{p:?}"),
        }
        let q = minus.least(&p).unwrap();
        assert!((len(&q) - (r2 + 1.0).sqrt()).abs() < 1e-12);
    }
}

/// ほかの 2 次式・1 次式: $zw=1$ は $\sqrt{(1-xy)(x^2+y^2)/(xy)}$（$0<xy\le1$）と原点の $\sqrt2$、$w=z^2$ は $\sqrt{(x^2-y)(1+4x^2)}$
#[test]
fn other_rules() {
    let hyper = Rule::of(&poly(&[(&[1, 1], 1.0), (&[0, 0], -1.0)])).unwrap();
    assert!((len(&hyper.least(&[0.5, 1.0]).unwrap()) - (0.5f64 * 1.25 / 0.5).sqrt()).abs() < 1e-12);
    assert!(hyper.least(&[2.0, 1.0]).is_none() && hyper.least(&[-1.0, 1.0]).is_none() && hyper.least(&[1.0, 0.0]).is_none());
    assert!((len(&hyper.least(&[0.0, 0.0]).unwrap()) - 2f64.sqrt()).abs() < 1e-12);
    let bowl = Rule::of(&poly(&[(&[2, 0], 1.0), (&[0, 1], -1.0)])).unwrap();
    assert!((len(&bowl.least(&[1.0, -2.0]).unwrap()) - 15f64.sqrt()).abs() < 1e-12);
    assert!(bowl.least(&[1.0, 2.0]).is_none());
    // iz² + iw² = i は z² + w² = 1 と同じ
    let turned = Poly::new(2, circle(1.0).terms.into_iter().map(|(e, c)| (e, c * Z::I)));
    assert!((len(&Rule::of(&turned).unwrap().least(&[2.0, 0.0]).unwrap()) - 3f64.sqrt()).abs() < 1e-12);
    // w = iz: 実部 (x, y) の上は 1 点だけ（u = y, v = −x… から |q| = r）
    let line = Rule::of(&Poly::new(2, [(vec![0, 1], Z::ONE), (vec![1, 0], -Z::I)])).unwrap();
    assert!((len(&line.least(&[3.0, 4.0]).unwrap()) - 5.0).abs() < 1e-12);
    // z + w = 1 は、直線 x + y = 1 の上だけで 0
    let real = Rule::of(&poly(&[(&[1, 0], 1.0), (&[0, 1], 1.0), (&[0, 0], -1.0)])).unwrap();
    assert!(len(&real.least(&[0.25, 0.75]).unwrap()) < 1e-12 && real.least(&[0.25, 0.7]).is_none());
    // 3 つの文字の球 √(r² − 1)、z₁² + z₂² − z₃² = 1
    let ball = Rule::of(&poly(&[(&[2, 0, 0], 1.0), (&[0, 2, 0], 1.0), (&[0, 0, 2], 1.0), (&[0, 0, 0], -1.0)])).unwrap();
    assert!((len(&ball.least(&[1.0, 2.0, 2.0]).unwrap()) - 8f64.sqrt()).abs() < 1e-12 && ball.least(&[0.1, 0.2, 0.3]).is_none());
    assert!(Rule::of(&poly(&[(&[3, 0], 1.0), (&[0, 1], 1.0)])).is_none());
    // 係数が実数にそろわない 2 次式は、式では解かない
    assert!(Rule::of(&Poly::new(2, [(vec![2, 0], Z::ONE), (vec![0, 2], Z::I), (vec![0, 0], Z::ONE)])).is_none());
}

/// 標本から探した値が、式の値と合う（2 文字・3 文字・実部と虚部の入れ替え）
#[test]
fn samples_agree_with_rules() {
    let cases = [circle(1.0), circle(-1.0), poly(&[(&[1, 1], 1.0), (&[0, 0], -1.0)]), poly(&[(&[2, 0], 1.0), (&[0, 1], -1.0)]), poly(&[(&[2, 0], 1.0), (&[0, 2], -1.0), (&[0, 0], -1.0)])];
    let from = starts(2, 5.0, 4);
    for f in &cases {
        let rule = Rule::of(f).unwrap();
        for p in [[2.0, 0.3], [0.4, 0.5], [-1.2, 1.7], [0.2, -0.9], [1.5, 1.5], [-0.7, -0.4]] {
            let want = rule.least(&p).map(|q| len(&q)).filter(|l| *l < 5.0);
            let got = found(f, &p, &from, 5.0).map(|q| len(&q));
            match (want, got) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-7, "{:?} {p:?}: {a} {b}", f.terms),
                (None, None) => {}
                other => panic!("{:?} {p:?}: {other:?}", f.terms),
            }
        }
    }
    let ball = poly(&[(&[2, 0, 0], 1.0), (&[0, 2, 0], 1.0), (&[0, 0, 2], 1.0), (&[0, 0, 0], -1.0)]);
    let q = found(&ball, &[1.0, 2.0, 2.0], &starts(3, 5.0, 2), 5.0).unwrap();
    assert!((len(&q) - 8f64.sqrt()).abs() < 1e-5, "{}", len(&q));
    // |z|² + |w|² = 1 は √(1 − r²)
    let q = found(&Ball, &[0.3, 0.4], &starts(2, 5.0, 3), 5.0).unwrap();
    assert!((len(&q) - 0.75f64.sqrt()).abs() < 1e-6);
    assert!(found(&Ball, &[0.9, 0.9], &starts(2, 5.0, 3), 5.0).is_none());
    // 虚部の射影: x² + y² の上に無い所は無い（z² + w² = 1 なら、どの q にも p がある: |p|² = |q|² + 1）
    let p = found(&Turned(&cases[0]), &[0.6, 0.8], &from, 5.0).unwrap();
    assert!((len(&p) - 2f64.sqrt()).abs() < 1e-7);
}

/// 格子の表と塗り: 円の外側の面積
#[test]
fn a_table_and_its_fill() {
    let f = poly(&[(&[4, 0], 1.0), (&[0, 4], 1.0), (&[0, 0], -1.0)]);
    let g = Grid { from: [-2.0, -2.0], to: [2.0, 2.0], across: 25, up: 25 };
    let coarse = Grid { across: 13, up: 13, ..g };
    let t = finer(&f, &|i, j| g.at(i, j).to_vec(), &table(&f, &|i, j| coarse.at(i, j).to_vec(), 13, 13, 3.0, 4), 3.0);
    let whole = table(&f, &|i, j| g.at(i, j).to_vec(), 25, 25, 3.0, 5);
    // 粗い表から細かくしても、全部を調べた表と同じ
    for (a, b) in t.best.iter().zip(&whole.best) {
        let (a, b) = (a.as_ref().map_or(9.0, |q| len(q)), b.as_ref().map_or(9.0, |q| len(q)));
        assert!((a - b).abs() < 1e-2, "{a} {b}");
    }
    // x⁴ + y⁴ = 1 の上と、x = 0 の軸の上（(iv)⁴…: (0 + y e^{…}) から）は手で確かめた: (0, 1) は 0
    let k = 18 * 25 + 12;
    assert_eq!(g.at(12, 18), [0.0, 1.0]);
    assert!(len(t.best[k].as_ref().unwrap()) < 1e-3);
    let rule = Rule::of(&circle(1.0)).unwrap();
    let g = Grid { from: [-2.0, -2.0], to: [2.0, 2.0], across: 65, up: 65 };
    let one = |p: P2| rule.least(&p).map(|q| len(&q));
    let v: Vec<Option<f64>> = (0..65 * 65).map(|k| one(g.at(k % 65, k / 65))).collect();
    let made = fill(&g, &v, &mut |p, _| one(p));
    let area: f64 = made.corners.chunks_exact(3).map(|t| 0.5 * ((t[1].0[0] - t[0].0[0]) * (t[2].0[1] - t[0].0[1]) - (t[1].0[1] - t[0].0[1]) * (t[2].0[0] - t[0].0[0])).abs()).sum();
    assert!((area - (16.0 - std::f64::consts::PI)).abs() < 5e-3, "{area}");
    assert!(made.rim.iter().flatten().all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-4));
}

use super::shapes::P2;

#[test]
fn contours_and_surfaces() {
    let g = Grid { from: [-2.0, -2.0], to: [2.0, 2.0], across: 80, up: 80 };
    let l: f64 = contour(&g, &|p| p[0] * p[0] + p[1] * p[1] - 1.0).iter().map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1])).sum();
    assert!((l - std::f64::consts::TAU).abs() < 5e-3, "{l}");
    let s = surface([-1.5; 3], [1.5; 3], 24, &|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] - 1.0);
    let area: f64 = s.iter().map(|[a, b, c]| {
        let (u, v): (Vec<f64>, Vec<f64>) = ((0..3).map(|k| b[k] - a[k]).collect(), (0..3).map(|k| c[k] - a[k]).collect());
        0.5 * (dot(&u, &u) * dot(&v, &v) - dot(&u, &v).powi(2)).max(0.0).sqrt()
    }).sum();
    assert!((area - 2.0 * std::f64::consts::TAU).abs() < 0.05, "{area}");
}

/// 正則なら $t$ も $it$ も接する。球面は 3 つの向きのうち 1 つだけだめ、$w=\bar z$ は全部だめ
#[test]
fn tangent_directions() {
    let f = circle(1.0);
    let at = settled(&f, &[z(1.2, 0.4), z(0.5, -0.8)]).unwrap();
    assert!(f.value(&at).abs() < 1e-12);
    let t = tangents(&f, &at).unwrap();
    assert_eq!((t.ways.len(), t.closed(), t.regular), (2, 2, true));
    let s = f.slopes(&at);
    for a in [0.0, 0.7, 2.0] {
        let v = t.way(a).unwrap();
        for v in [v.clone(), turned(&v)] {
            assert!((len(&v) - 1.0).abs() < 1e-12 && rows(&f, &s).iter().all(|r| dot(r, &v).abs() < 1e-10));
        }
    }
    let at = settled(&Ball, &[z(0.5, 0.5), z(0.5, 0.1)]).unwrap();
    let t = tangents(&Ball, &at).unwrap();
    assert_eq!((t.ways.len(), t.closed(), t.regular), (3, 2, true));
    // 接しない向きは iN（N は外向きの法線 = 点そのもの）。i を掛けると −N
    let bad = t.way(std::f64::consts::FRAC_PI_2).unwrap();
    assert!((dot(&turned(&bad), &flat(&at)).abs() - 1.0).abs() < 1e-6);
    let t = tangents(&Mirror, &[z(0.3, 0.2), z(0.3, -0.2)]).unwrap();
    assert_eq!((t.ways.len(), t.closed(), t.regular), (2, 0, true));
    assert!(t.ways.iter().all(|w| w.1 < 1e-6));
    // z² = w² の交わる点では決めない。すぐ横では決まる
    let cross = poly(&[(&[2, 0], 1.0), (&[0, 2], -1.0)]);
    assert!(tangents(&cross, &[Z::ZERO, Z::ZERO]).is_none());
    assert!(tangents(&cross, &settled(&cross, &[z(1e-3, 0.0), Z::ZERO]).unwrap()).is_none());
    assert!(tangents(&cross, &[z(0.1, 0.0), z(0.1, 0.0)]).is_some());
}

/// 両方の網で張った面は、全部の頂点が曲線の上にあり、継ぎ目に穴が無い（$w=z^2$ の面積を、手の積分と比べる）
#[test]
fn both_nets_cover_the_curve() {
    let f = poly(&[(&[0, 1], 1.0), (&[2, 0], -1.0)]);
    let s = sheets(&f, 2.0, 60, &mut || false).unwrap();
    assert!(s.parts.iter().flatten().flatten().all(|p| f.value(p).abs() < 1e-2));
    // 傾きの境は |2z| = 1
    assert!(!s.seam.is_empty() && s.seam.iter().flatten().all(|p| (p[0].abs() - 0.5).abs() < 0.01));
    let area = |t: &[Point; 3]| {
        let (u, v): (Vec<f64>, Vec<f64>) = (flat(&[t[1][0] - t[0][0], t[1][1] - t[0][1]]), flat(&[t[2][0] - t[0][0], t[2][1] - t[0][1]]));
        0.5 * (dot(&u, &u) * dot(&v, &v) - dot(&u, &v).powi(2)).max(0.0).sqrt()
    };
    // |z| ≤ 1/2 の所の面積 ∫(1 + 4|z|²) = π/4 + π/8
    let small: f64 = s.parts[0].iter().map(area).sum();
    assert!((small - 3.0 * std::f64::consts::PI / 8.0).abs() < 0.01, "{small}");
    // 全体: |Re z²|, |Im z²| ≤ 2 の所で ∫(1 + 4|z|²)。格子の点で足す
    let m = 1200;
    let all: f64 = (0..m * m).map(|k| [k % m, k / m].map(|i| -2.0 + 4.0 * (i as f64 + 0.5) / m as f64)).filter(|[x, y]| (x * x - y * y).abs() <= 2.0 && (2.0 * x * y).abs() <= 2.0).map(|[x, y]| (1.0 + 4.0 * (x * x + y * y)) * 16.0 / (m * m) as f64).sum();
    let made: f64 = s.parts.iter().flatten().map(area).sum();
    assert!((made - all).abs() < 0.02 * all, "{made} {all}");
    // 円の枝の点 w = 0, z = ±1 と、z = 0, w = ±1
    let c = circle(1.0);
    let s = sheets(&c, 2.0, 40, &mut || false).unwrap();
    let faces: Vec<[Point; 3]> = s.parts.concat();
    let w = flats(&c, &faces, 1, 2.0);
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w.iter().all(|p| (p[0].re.abs() - 1.0).abs() < 1e-8 && p[1].abs() < 1e-4));
    assert_eq!(flats(&c, &faces, 0, 2.0).len(), 2);
    let l = lines(&faces, &|p| p[0].re, 0.5);
    assert!(!l.is_empty() && l.iter().flatten().all(|p| ((p[0].re / 0.5) - (p[0].re / 0.5).round()).abs() < 1e-9));
}

use super::sheets::Point;

/// $zw=1$ は [1:0:0]・[0:1:0]、$z^2-w^2=1$ は [1:±1:0]、$w=z^2$ は [0:1:0] で無限遠の直線に接する
#[test]
fn points_at_infinity() {
    let names = |f: &Poly| {
        let mut v: Vec<(String, usize, bool)> = ends(f).iter().map(|e| (e.ratio.iter().map(|c| format!("{:.3}{:+.3}i", c.re + 0.0, c.im + 0.0)).collect::<Vec<_>>().join(":"), e.times, e.smooth)).collect();
        v.sort();
        v
    };
    let own = |v: &[(&str, usize, bool)]| v.iter().map(|(a, b, c)| (a.to_string(), *b, *c)).collect::<Vec<_>>();
    assert_eq!(names(&poly(&[(&[1, 1], 1.0), (&[0, 0], -1.0)])), own(&[("0.000+0.000i:1.000+0.000i:0.000+0.000i", 1, true), ("1.000+0.000i:0.000+0.000i:0.000+0.000i", 1, true)]));
    assert_eq!(names(&poly(&[(&[2, 0], 1.0), (&[0, 2], -1.0), (&[0, 0], -1.0)])), own(&[("1.000+0.000i:-1.000+0.000i:0.000+0.000i", 1, true), ("1.000+0.000i:1.000+0.000i:0.000+0.000i", 1, true)]));
    assert_eq!(names(&poly(&[(&[0, 1], 1.0), (&[2, 0], -1.0)])), own(&[("0.000+0.000i:1.000+0.000i:0.000+0.000i", 2, true)]));
    assert_eq!(names(&circle(1.0)), own(&[("1.000+0.000i:0.000+1.000i:0.000+0.000i", 1, true), ("1.000+0.000i:0.000-1.000i:0.000+0.000i", 1, true)]));
    // w = z³ は [0:1:0] で特異
    assert_eq!(names(&poly(&[(&[0, 1], 1.0), (&[3, 0], -1.0)])), own(&[("0.000+0.000i:1.000+0.000i:0.000+0.000i", 3, false)]));
}

/// 窓の式は、手で割り算した式と同じ点で 0。0 で割る所には値を出さない
#[test]
fn windows() {
    let f = poly(&[(&[1, 1], 1.0), (&[0, 0], -1.0)]);
    let h = homogeneous(&f);
    // Z = 1: a = w/z, b = 1/z で a = b²
    assert_eq!(window(&h, 0).terms, poly(&[(&[1, 0], 1.0), (&[0, 2], -1.0)]).terms);
    assert_eq!(window(&h, 2), f);
    let p = [z(2.0, 0.0), z(0.5, 0.0), Z::ONE];
    assert_eq!(seen(&p, 0).unwrap(), [z(0.25, 0.0), z(0.5, 0.0)]);
    assert!(window(&h, 0).value(&seen(&p, 0).unwrap()).abs() < 1e-15);
    let end = [Z::ONE, Z::ZERO, Z::ZERO];
    assert!(seen(&end, 1).is_none() && seen(&end, 2).is_none());
    assert_eq!(seen(&end, 0).unwrap(), [Z::ZERO, Z::ZERO]);
}
