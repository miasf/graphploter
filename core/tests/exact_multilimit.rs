//! 多変数の極限の厳密な判定（計画 `docs/plan-exact-areas.md` の LM3 の完了の条件）。
//! いちばん大事なのは、存在しない極限に「存在する」を出さないこと（値を出すのは、有理関数かテイラー展開の証明があるときだけ）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

fn run(src: &str) -> Outcome {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    evaluate(src, &params).outcome
}

fn found(src: &str) -> String {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

fn reason(src: &str) -> String {
    match run(src) {
        Outcome::NotExist(r) => r,
        other => panic!("{src}: 存在しないと言わない（{other:?}）"),
    }
}

/// 完了の条件の 3 つ
#[test]
fn completion() {
    let r = reason("@mlim((x,y),(0,0)) x y/(x^2+y^2)");
    assert!(r.contains(r"$y=mx$ に沿うと $\frac{m}{m^{2}+1}$ で、$m$ によって変わります"), "{r}");
    let r = reason("@mlim((x,y),(0,0)) x^2 y/(x^4+y^2)");
    assert!(r.contains("$y=mx$ に沿うと $0$"), "{r}");
    assert!(r.contains(r"$y=x^{2}$ に沿うと $\frac{1}{2}$"), "{r}");
    assert_eq!(found("@mlim((x,y),(0,0)) x^2 y/(x^2+y^2)"), "0");
}

#[test]
fn exists_for_rational_functions() {
    // 分母のいちばん低い次数の部分が正定値で、分子の次数のほうが大きい
    assert_eq!(found("@mlim((x,y),(0,0)) x^2 y^2/(x^2+y^2)"), "0");
    assert_eq!(found("@mlim((x,y),(0,0)) (x^3+y^3)/(x^2+y^2)"), "0");
    assert_eq!(found("@mlim((x,y),(0,0)) (x^4-y^4)/(x^2+y^2)"), "0");
    assert_eq!(found("@mlim((x,y,z),(0,0,0)) x y z/(x^2+y^2+z^2)"), "0");
    // 同じ次数で、分子の低い部分が分母の定数倍
    assert_eq!(found("@mlim((x,y),(0,0)) (x^2+y^2+x^3)/(x^2+y^2)"), "1");
    assert_eq!(found("@mlim((x,y,z),(0,0,0)) (x^2+y^2+z^2+x^3)/(x^2+y^2+z^2)"), "1");
    // 分母が点で 0 でない（連続）
    assert_eq!(found("@mlim((x,y),(1,2)) (x+y)/(x^2+1)"), r"\frac{3}{2}");
    assert_eq!(found("@mlim((x,y),(2,1)) (x^2+y)"), "5");
    // 点が原点でない（分母は (x−1)² + (y−2)⁴ ではなく、低い部分が定値の 2 次式）
    assert_eq!(found("@mlim((x,y),(1,2)) (x-1)^2 (y-2)/((x-1)^2+(y-2)^2)"), "0");
    // 4 次の正定値の分母（2 変数は実根の無いことで、3 変数は偶数乗の項で判定）
    assert_eq!(found("@mlim((x,y),(0,0)) x^3 y^2/(x^4+x^2 y^2+y^4)"), "0");
    assert_eq!(found("@mlim((x,y,z),(0,0,0)) x^2 y z^2/(x^4+y^4+z^4)"), "0");
}

#[test]
fn not_exist_with_paths() {
    // 点を移した形
    let r = reason("@mlim((x,y),(1,2)) (x-1)(y-2)/((x-1)^2+(y-2)^2)");
    assert!(r.contains(r"$y-2=m\left(x-1\right)$ に沿うと $\frac{m}{m^{2}+1}$"), "{r}");
    // 直線ではすべて 0 で、べきで違う（細い山）
    for (src, curve, value) in [
        ("@mlim((x,y),(0,0)) x^3 y/(x^6+y^2)", "y=x^{3}", r"\frac{1}{2}"),
        ("@mlim((x,y),(0,0)) x^5 y/(x^10+y^2)", "y=x^{5}", r"\frac{1}{2}"),
        ("@mlim((x,y),(0,0)) x y^2/(x^2+y^4)", "x=y^{2}", r"\frac{1}{2}"),
        ("@mlim((x,y),(0,0)) x^4 y^4/(x^2+y^4)^3", "x=y^{2}", r"\frac{1}{8}"),
    ] {
        let r = reason(src);
        assert!(r.contains("$y=mx$ に沿うと $0$"), "{src}: {r}");
        assert!(r.contains(&format!("${curve}$ に沿うと ${value}$")), "{src}: {r}");
    }
    // 分母の低い部分が 0 になる向きに接する曲線（y = x + x² に沿うと −1）
    let r = reason("@mlim((x,y),(0,0)) x^2/(x-y)");
    assert!(r.contains("y=x^{2}+x"), "{r}");
    // 3 変数（軸で 0、ほかの直線で違う値）
    let r = reason("@mlim((x,y,z),(0,0,0)) (x y+y z+z x)/(x^2+y^2+z^2)");
    assert!(r.contains(r"$y=0,\ z=0$ に沿うと $0$"), "{r}");
    // 片側で ±∞
    let r = reason("@mlim((x,y),(0,0)) x/(x^2+y^2)");
    assert!(r.contains(r"$+\infty$ に発散") && r.contains(r"$-\infty$ に発散"), "{r}");
    // 定値の分母と、0 でない分子: 発散（1 変数と同じ言葉）
    assert!(reason("@mlim((x,y),(0,0)) 1/(x^2+y^2)").contains("+∞ に発散します"));
    assert!(reason("@mlim((x,y),(0,0)) -1/(x^4+y^2)").contains("−∞ に発散します"));
}

#[test]
fn not_exist_for_other_functions() {
    // 有理関数でない式は、経路ごとの 1 変数の極限（LM1）
    let r = reason("@mlim((x,y),(0,0)) sin(x y)/(x^2+y^2)");
    assert!(r.contains(r"\frac{1}{2}"), "{r}");
    assert!(reason("@mlim((x,y),(0,0)) abs(x) y/(x^2+y^2)").contains("に沿うと"));
    assert!(reason("@mlim((x,y),(0,0)) sin(1/(x^2+y^2))").contains("振動"));
    // 定義されない向き（√x の x < 0）は数えず、片側の経路を書く
    let r = reason("@mlim((x,y),(0,0)) sqrt(x) y/(x+y^2)");
    assert!(r.contains(r"\left(x>0\right)"), "{r}");
    // 点に π
    assert!(reason("@mlim((x,y),(π,0)) sin(x) y/((x-π)^2+y^2)").contains(r"\frac{1}{2}"));
}

/// 有理関数でない式は、テイラー展開の次数くらべで「存在する」を示す
#[test]
fn exists_by_taylor_expansion() {
    for (src, value) in [
        ("@mlim((x,y),(0,0)) sin(x^2+y^2)/(x^2+y^2)", "1"),
        ("@mlim((x,y),(0,0)) (x^2+y^2)/sin(x^2+y^2)", "1"),
        ("@mlim((x,y),(0,0)) x y/sqrt(x^2+y^2)", "0"),
        ("@mlim((x,y),(0,0)) e^(x y)", "1"),
        ("@mlim((x,y),(0,0)) sin(x^3)/(x^2+y^2)", "0"),
        ("@mlim((x,y),(0,0)) (tan(x)-x)/(x^2+y^2)", "0"),
    ] {
        assert_eq!(found(src), value, "{src}");
    }
    // よく似た形で、存在しないもの（次数が足りない・平方根の中が同じ次数・分母が定値でない）
    for src in [
        "@mlim((x,y),(0,0)) sin(x^2-y^2)/(x^2+y^2)",
        "@mlim((x,y),(0,0)) sin(x^2 y)/(x^4+y^2)",
        "@mlim((x,y),(0,0)) (e^(x^2 y)-1)/(x^4+y^2)",
        "@mlim((x,y),(0,0)) (e^(x y)-1)/(x^2+y^2)",
        "@mlim((x,y),(0,0)) (1-cos(x))/(x^2+y^2)",
        "@mlim((x,y),(0,0)) (sqrt(1+x y)-1)/(x^2+y^2)",
        "@mlim((x,y),(0,0)) sin(x+y)/sqrt(x^2+y^2)",
        "@mlim((x,y),(0,0)) x y/sqrt(x^4+y^4)",
        "@mlim((x,y),(0,0)) x^2 y/sqrt(x^8+y^4)",
        "@mlim((x,y),(0,0)) x y/sqrt(x^2 y^2)",
        "@mlim((x,y),(0,0)) sqrt(x^2 y^2)/(x^2+y^2)",
    ] {
        assert!(!reason(src).is_empty(), "{src}");
    }
}

#[test]
fn says_nothing_when_unproved() {
    // 極限は存在するが、次数くらべでは「存在する」を示せない（数値の言葉のまま）。「存在しない」とも言わない
    for src in [
        // 分母が原点の近くのほかの点でも 0 になる
        "@mlim((x,y),(0,0)) sin(x y)/x",
        // 原点でテイラー展開できない
        "@mlim((x,y),(0,0)) e^(-1/(x^2+y^2))/(x^2+y^2)",
        "@mlim((x,y),(0,0)) sin(1/x) y",
        // 有理関数で極限は 0（x + y）だが、分母の低い部分が定値でなく、割る式も (x − y)^k でないので示せない
        "@mlim((x,y),(0,0)) (x^2-4y^2)/(x-2y)",
    ] {
        assert!(matches!(run(src), Outcome::NotFound(_)), "{src}: {:?}", run(src));
    }
    // 座標を使う中身（点ごとの極限）は厳密には判定しない
    assert!(matches!(run("@mlim((h,k),(0,0)) x h k/(h^2+k^2)"), Outcome::NotFound(_)));
}

/// 割る式が $(x-y)^k$ の定数倍で、分子が $x=y$ の上で 0 なら、テイラーの定理で示せる（`derivatives/strict.rs`）
#[test]
fn quotients_across_the_diagonal() {
    assert!(matches!(run("@mlim((x,y),(0,0)) (x^2-y^2)/(x-y)"), Outcome::Found(t) if t.is_zero()));
    // 分子が x = y の上で 0 でないもの・|x| のように折れるものは、示さない
    assert!(!matches!(run("@mlim((x,y),(0,0)) (x^2+y^2)/(x-y)"), Outcome::Found(_)));
    assert!(!matches!(run("@mlim((x,y),(0,0)) (abs(x)-abs(y))/(x-y)"), Outcome::Found(_)));
}

/// 小さな乱数（線形合同法）
struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// 多項式（2 変数。(係数, x の指数, y の指数)）
type P = Vec<(i64, u32, u32)>;

fn text(p: &P) -> String {
    p.iter().map(|(c, a, b)| format!("({c})*x^{a}*y^{b}")).collect::<Vec<_>>().join("+")
}

fn value(p: &P, x: f64, y: f64) -> f64 {
    p.iter().map(|(c, a, b)| *c as f64 * x.powi(*a as i32) * y.powi(*b as i32)).sum()
}

/// 乱数の有理関数: 「存在する」と答えたら、円の上の差の最大が縮むこと（値が正しいこと）を数値で確かめる。
/// 「存在しない」と答えた式は、根拠の経路を中で高い精度の値でも確かめているので、ここでは数えるだけ
#[test]
fn random_rational_functions_never_claim_a_wrong_limit() {
    let mut rng = Rng(12345);
    let dens: [P; 6] = [
        vec![(1, 2, 0), (1, 0, 2)],
        vec![(1, 4, 0), (1, 0, 2)],
        vec![(1, 2, 0), (1, 0, 4)],
        vec![(2, 2, 0), (1, 1, 1), (1, 0, 2)],
        vec![(1, 4, 0), (1, 2, 2), (3, 0, 4)],
        vec![(1, 6, 0), (1, 0, 2)],
    ];
    let (mut exists, mut not_exist) = (0, 0);
    for _ in 0..60 {
        let d = &dens[rng.next(dens.len() as u64) as usize];
        let terms = 1 + rng.next(3);
        let n: P = (0..terms).map(|_| (rng.next(5) as i64 - 2, rng.next(5) as u32, rng.next(5) as u32)).filter(|t| t.0 != 0).collect();
        if n.is_empty() {
            continue;
        }
        let src = format!("@mlim((x,y),(0,0)) ({})/({})", text(&n), text(d));
        match run(&src) {
            Outcome::Found(t) => {
                exists += 1;
                let l = graph_core::exact::ball::value(&t, 64).unwrap().to_f64().0;
                let sup = |r: f64| (0..720).map(|k| f64::from(k) * std::f64::consts::PI / 360.0).map(|th| (value(&n, r * th.cos(), r * th.sin()) / value(d, r * th.cos(), r * th.sin()) - l).abs()).fold(0.0, f64::max);
                let (a, b) = (sup(1e-2), sup(1e-4));
                assert!(b <= 1e-2 && b <= a + 1e-12, "{src}: 存在する（{l}）と言ったが、円の上の差の最大が縮まない（{a} → {b}）");
            }
            Outcome::NotExist(_) => not_exist += 1,
            _ => {}
        }
    }
    assert!(exists >= 5 && not_exist >= 5, "存在する {exists}・存在しない {not_exist}");
}

/// 極限が 0 に決まっている有理関数でない式（sin(分子) / 定値の分母。分子の次数が大きい）で、「存在しない」と言わない
#[test]
fn never_says_not_exist_for_existing_limits() {
    let mut rng = Rng(777);
    for _ in 0..12 {
        let terms = 1 + rng.next(2);
        let n: P = (0..terms).map(|_| (rng.next(5) as i64 - 2, 2 + rng.next(2) as u32, 1 + rng.next(2) as u32)).filter(|t| t.0 != 0).collect();
        if n.is_empty() {
            continue;
        }
        let src = format!("@mlim((x,y),(0,0)) sin({})/(x^2+y^2)", text(&n));
        let out = run(&src);
        assert!(!matches!(out, Outcome::NotExist(_)), "{src}: {out:?}");
        if let Outcome::Found(t) = out {
            assert!(t.is_zero(), "{src}: {t:?}");
        }
    }
}
