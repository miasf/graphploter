use super::closed::{latex, read, Prod};
use super::det::{det, small, Answer, Rule};
use super::field::{Lin, Table};
use super::matrix::{inverse, product, rank, same, trace, Place, Rank, Same};
use super::*;

// 成分の式を短く書く
fn i() -> T {
    var(I)
}
fn j() -> T {
    var(J)
}
fn n() -> T {
    var(S)
}
fn add(l: &[T]) -> T {
    T::Add(l.to_vec())
}
fn mul(l: &[T]) -> T {
    T::Mul(l.to_vec())
}
fn sub(a: T, b: T) -> T {
    add(&[a, mul(&[num(-1), b])])
}
fn pow(a: T, b: T) -> T {
    T::Pow(Box::new(a), Box::new(b))
}
fn inv(a: T) -> T {
    pow(a, num(-1))
}
fn abs(a: T) -> T {
    T::Abs(Box::new(a))
}
fn eq(a: T, b: T) -> C {
    C::Cmp(Cmp::Eq, a, b)
}
fn le(a: T, b: T) -> C {
    C::Cmp(Cmp::Le, a, b)
}
fn lt(a: T, b: T) -> C {
    C::Cmp(Cmp::Lt, a, b)
}
fn cases(l: &[(C, T)], e: T) -> T {
    T::Cases(l.to_vec(), Some(Box::new(e)))
}
fn seq(name: &str, k: T) -> T {
    T::Seq(name.into(), vec![k])
}
fn two(f: fn(Box<T>, Box<T>) -> T, a: T, b: T) -> T {
    f(Box::new(a), Box::new(b))
}
/// 対角 a、隣 b（上）・c（下）
fn band(a: T, b: T, c: T) -> T {
    cases(&[(eq(i(), j()), a), (eq(j(), add(&[i(), num(1)])), b), (eq(i(), add(&[j(), num(1)])), c)], num(0))
}

fn table() -> Table {
    Table::new(&[I, J, S, K, P, "#t", "#g"])
}

fn name(v: &str) -> String {
    if v == S { "n".into() } else { v.into() }
}

/// 行列式の答え（LaTeX）と規則
#[track_caller]
fn found(t: &T) -> (String, Rule, i64) {
    let tab = table();
    let d = det(&tab, t).unwrap_or_else(|| panic!("答えが無い: {t:?}"));
    let text = match &d.answer {
        Answer::Closed(h) => h.latex(&tab, &name),
        Answer::Recurrence { a, b, first } => format!("D_n={}D_(n-1)-({})D_(n-2),{}", latex(&tab, a, &name), latex(&tab, b, &name), latex(&tab, first, &name)),
        Answer::Series { product, term } => format!("{}(1+Σ{})", product.latex(&tab, &name), latex(&tab, term, &name)),
        Answer::Roots(c) => format!("Roots {}", latex(&tab, c, &name)),
        Answer::Linear { c, first } => format!("{:?} から {:?}", c.iter().map(|f| latex(&tab, f, &name)).collect::<Vec<_>>(), first.iter().map(|f| latex(&tab, f, &name)).collect::<Vec<_>>()),
    };
    (text, d.rule, d.from)
}

/// 答えが、手で書いた式と同じ形になるか
#[track_caller]
fn is(t: &T, value: &T) {
    let tab = table();
    let d = det(&tab, t).unwrap_or_else(|| panic!("答えが無い: {t:?}"));
    let Answer::Closed(h) = &d.answer else { panic!("{d:?}") };
    let want = read(&tab, value).unwrap_or_else(|| panic!("読めない: {value:?}"));
    assert_eq!(h.latex(&tab, &name), want.latex(&tab, &name));
    assert_eq!(*h, want);
    assert!(d.rule.proved());
}

#[test]
fn sums_in_closed_form() {
    let tab = table();
    let (k, a) = (tab.letter(K).unwrap(), tab.letter("a").unwrap());
    let one = tab.int(1);
    let n = tab.letter(S).unwrap();
    let total = |f: &field::F| tab.total(f, K, &one, &n).unwrap();
    assert_eq!(latex(&tab, &total(&tab.mul(&k, &k).unwrap()), &name), r"\frac{n(2n+1)(n+1)}{6}");
    let x = tab.power(&a, &Lin::var(K)).unwrap();
    let s = total(&x);
    for m in 1..6 {
        let plain = (1..=m).fold(tab.int(0), |s, t| tab.add(&s, &tab.pow(&a, t).unwrap()).unwrap());
        assert_eq!(tab.at(&s, S, m).unwrap(), plain);
    }
    // 上の端が下の端より 1 小さければ 0
    assert!(tab.is_zero(&tab.at(&s, S, 0).unwrap()));
    // (−1)^k k・2^{-k}
    let alt = tab.mul(&tab.power(&tab.int(-1), &Lin::var(K)).unwrap(), &k).unwrap();
    assert_eq!(tab.at(&total(&alt), S, 5).unwrap(), tab.int(-3));
    let half = tab.power(&tab.ratio(1, 2).unwrap(), &Lin::var(K)).unwrap();
    assert_eq!(tab.at(&total(&half), S, 4).unwrap(), tab.ratio(15, 16).unwrap());
    // 6^k と 2^k 3^k は同じ形
    let p = |b: i128| tab.power(&tab.int(b), &Lin::var(K)).unwrap();
    assert_eq!(p(6), tab.mul(&p(2), &p(3)).unwrap());
    assert_ne!(p(6), tab.mul(&p(2), &p(2)).unwrap());
}

#[test]
fn staircases() {
    // max: (−1)^{n−1} n、min: 1
    is(&T::Max(vec![i(), j()]), &mul(&[pow(num(-1), add(&[n(), num(-1)])), n()]));
    is(&T::Min(vec![i(), j()]), &num(1));
    // 大きさ・ずらしを変えて: max(i,j)+c → (−1)^{n−1}(n+c)
    is(&add(&[T::Max(vec![i(), j()]), num(3)]), &mul(&[pow(num(-1), sub(n(), num(1))), add(&[n(), num(3)])]));
    is(&add(&[T::Max(vec![i(), j()]), var("c")]), &mul(&[pow(num(-1), sub(n(), num(1))), add(&[n(), var("c")])]));
    // a^{|i−j|}: (1−a²)^{n−1}
    is(&pow(var("a"), abs(sub(i(), j()))), &pow(sub(num(1), pow(var("a"), num(2))), sub(n(), num(1))));
    // min(i,j)²: Π(2k−1)
    let (t, _, _) = found(&pow(T::Min(vec![i(), j()]), num(2)));
    assert!(t.contains(r"\prod_{k=2}^{n}\left(2k-1\right)") || t.contains(r"\prod_{k=1}^{n}\left(2k-1\right)"), "{t}");
    // 数列の番号が min: a_1Π(a_k−a_{k−1})
    let (t, r, _) = found(&seq("a", T::Min(vec![i(), j()])));
    assert_eq!((t.as_str(), r), (r"a_{1}\prod_{k=2}^{n}\left(a_{k}-a_{k-1}\right)", Rule::Step));
}

#[test]
fn differences_of_the_indices() {
    // |i−j|: (−1)^{n−1}(n−1)2^{n−2}
    is(&abs(sub(i(), j())), &mul(&[pow(num(-1), sub(n(), num(1))), sub(n(), num(1)), pow(num(2), sub(n(), num(2)))]));
    // (i−j)²: 階数 3
    let (t, r, from) = found(&pow(sub(i(), j()), num(2)));
    assert_eq!((t.as_str(), r, from), ("0", Rule::Separable(3), 4));
    let tab = table();
    assert_eq!(small(&tab, &pow(sub(i(), j()), num(2)), 3).unwrap(), tab.int(8));
    assert_eq!(small(&tab, &pow(sub(i(), j()), num(2)), 2).unwrap(), tab.int(-1));
}

#[test]
fn constant_plus_diagonal() {
    // 対角 a、ほかは b: (a−b)^{n−1}(a+(n−1)b)
    let t = cases(&[(eq(i(), j()), var("a"))], var("b"));
    is(&t, &mul(&[pow(sub(var("a"), var("b")), sub(n(), num(1))), add(&[var("a"), mul(&[sub(n(), num(1)), var("b")])])]));
    // 1+δ: n+1
    is(&cases(&[(eq(i(), j()), num(2))], num(1)), &add(&[n(), num(1)]));
    // 対角 a_i ＋ 1: Πa_k (1+Σ1/a_k)
    let (t, r, _) = found(&cases(&[(eq(i(), j()), add(&[num(1), seq("a", i())]))], num(1)));
    assert_eq!((t.as_str(), r), (r"\prod_{k=1}^{n}a_{k}(1+Σ\frac{1}{a_{k}})", Rule::Lemma(1)));
    // 対角が 0 になる b = 1 でも、多項式として正しい（δ_{ij}k + ij）
    let (_, r, _) = found(&cases(&[(eq(i(), j()), add(&[var("c"), mul(&[i(), j()])]))], mul(&[i(), j()])));
    assert_eq!(r, Rule::Lemma(1));
}

#[test]
fn triangles_and_zeros() {
    // 上三角 i≤j: i·j
    is(&cases(&[(le(i(), j()), mul(&[i(), j()]))], num(0)), &pow(T::Fact(Box::new(n())), num(2)));
    is(&cases(&[(lt(i(), j()), num(0))], add(&[i(), num(1)])), &T::Fact(Box::new(add(&[n(), num(1)]))));
    // 対角も 0
    assert_eq!(found(&cases(&[(lt(i(), j()), num(1))], num(0))).0, "0");
    // j∣i は下三角
    is(&T::Cases(vec![(C::Divides(j(), i()), i())], Some(Box::new(num(0)))), &T::Fact(Box::new(n())));
    // i+j: n≥3 で 0、ij: n≥2 で 0
    assert_eq!(found(&add(&[i(), j()])), ("0".into(), Rule::Separable(2), 3));
    assert_eq!(found(&mul(&[i(), j()])), ("0".into(), Rule::Separable(1), 2));
    // (i−1)n+j（番号を順に並べた行列）は階数 2
    assert_eq!(found(&add(&[mul(&[sub(i(), num(1)), n()]), j()])), ("0".into(), Rule::Separable(2), 3));
    // 対角の成分が途中で 0: (i−3)
    let (t, _, from) = found(&cases(&[(eq(i(), j()), sub(i(), num(3))), (lt(i(), j()), num(1))], num(0)));
    assert_eq!((t.as_str(), from), ("0", 3));
    // 逆の順の三角
    is(&cases(&[(eq(add(&[i(), j()]), add(&[n(), num(1)])), num(1))], num(0)), &pow(num(-1), mul(&[n(), sub(n(), num(1)), inv(num(2))])));
}

#[test]
fn three_diagonals() {
    is(&band(num(2), num(-1), num(-1)), &add(&[n(), num(1)]));
    is(&band(num(3), num(2), num(1)), &sub(pow(num(2), add(&[n(), num(1)])), num(1)));
    is(&band(num(5), num(2), num(3)), &sub(pow(num(3), add(&[n(), num(1)])), pow(num(2), add(&[n(), num(1)]))));
    // a+b, ab, 1: (a^{n+1}−b^{n+1})/(a−b)
    let t = band(add(&[var("a"), var("b")]), mul(&[var("a"), var("b")]), num(1));
    let power = |v: &str| pow(var(v), add(&[n(), num(1)]));
    is(&t, &mul(&[sub(power("a"), power("b")), inv(sub(var("a"), var("b")))]));
    // 重なった根: 2a, a², 1 → (n+1)a^n
    is(&band(mul(&[num(2), var("a")]), pow(var("a"), num(2)), num(1)), &mul(&[add(&[n(), num(1)]), pow(var("a"), n())]));
    // 根が式で書けない: 漸化式のまま
    let (t, r, _) = found(&band(num(1), num(1), num(-1)));
    assert_eq!((t.as_str(), r), ("D_n=1D_(n-1)-(-1)D_(n-2),1", Rule::Tridiagonal));
    // 係数が番号で変わる: 対角 i+1、隣 (i, 1) → 途中の比が分数式
    let (t, _, _) = found(&band(add(&[mul(&[num(2), i()]), num(1)]), add(&[i(), num(1)]), add(&[j(), num(1)])));
    assert!(t.contains("n"), "{t}");
}

#[test]
fn named_forms() {
    // 節点 i、x_i、2^i のヴァンデルモンド
    let v = |x: T| pow(x, sub(j(), num(1)));
    assert_eq!(found(&v(i())).0, r"\prod_{k=1}^{n-1}k!");
    assert_eq!(found(&v(seq("x", i()))).0, r"\prod_{1\le i<j\le n}\left(x_{j}-x_{i}\right)");
    assert_eq!(found(&pow(seq("x", i()), j())).0, r"\prod_{1\le i<j\le n}\left(x_{j}-x_{i}\right)\prod_{k=1}^{n}x_{k}");
    // 行と列を入れ替えても
    assert_eq!(found(&pow(seq("x", j()), sub(i(), num(1)))).0, r"\prod_{1\le i<j\le n}\left(x_{j}-x_{i}\right)");
    let (t, r, _) = found(&pow(num(2), mul(&[i(), j()])));
    assert_eq!(r, Rule::Vandermonde, "{t}");
    // パスカルの行列は 1
    is(&two(T::Binom, add(&[i(), j(), num(-2)]), sub(i(), num(1))), &num(1));
    let (t, r, _) = found(&two(T::Binom, add(&[mul(&[num(2), i()]), j()]), sub(j(), num(1))));
    assert_eq!((t.as_str(), r), (r"2^{\frac{n(n-1)}{2}}", Rule::Polynomial));
    // コーシー・ヒルベルト
    let (t, r, _) = found(&inv(add(&[seq("x", i()), seq("y", j())])));
    assert_eq!(r, Rule::Cauchy);
    assert!(t.contains("x_{j}-x_{i}") && t.contains("y_{j}-y_{i}"), "{t}");
    let (t, r, _) = found(&inv(add(&[i(), j(), num(-1)])));
    assert_eq!((t.as_str(), r), (r"\left(\prod_{k=1}^{n-1}k!\right)^{2}\prod_{i,j=1}^{n}\frac{1}{i+j-1}", Rule::Cauchy));
    // gcd・lcm
    let g = two(T::Gcd, i(), j());
    assert_eq!(found(&g).0, r"\prod_{k=1}^{n}\varphi(k)");
    assert_eq!(found(&pow(g.clone(), num(2))).1, Rule::Smith);
    assert_eq!(found(&two(T::Lcm, i(), j())).1, Rule::Smith);
    assert_eq!(found(&mul(&[i(), g])).0, r"n!\prod_{k=1}^{n}\varphi(k)");
}

#[test]
fn round_the_corner() {
    // c_{(j−i) mod n}
    let c = seq("c", two(T::Mod, sub(j(), i()), n()));
    assert_eq!(found(&c), ("Roots c_{k}".into(), Rule::Circulant, 1));
    // (j−i) mod n + 1: 数なので閉じた形（1,2,3 の巡回は 18）
    let t = add(&[two(T::Mod, sub(j(), i()), n()), num(1)]);
    let tab = table();
    assert_eq!(small(&tab, &t, 3).unwrap(), tab.int(18));
    let (text, r, _) = found(&t);
    assert_eq!(r, Rule::Induction, "{text}");
}

#[test]
fn guesses_say_so() {
    // 1 行目と 1 列目が 1 の三重対角（縁の付いた三重対角は、規則に無い）
    let t = cases(&[(eq(i(), num(1)), num(1)), (eq(j(), num(1)), num(1))], band(num(2), num(-1), num(-1)));
    let tab = table();
    if let Some(d) = det(&tab, &t) {
        assert!(!d.rule.proved(), "{d:?}");
    }
    // 素数の並びのような規則の無いものは、当てない
    let odd = cases(&[(eq(i(), j()), T::Fact(Box::new(i())))], two(T::Gcd, add(&[i(), num(1)]), j()));
    assert!(det(&tab, &odd).is_none());
}

#[test]
fn products_inverses_and_ranks() {
    let tab = table();
    let ones = num(1);
    // 1 の行列の 2 乗は n 倍
    let sq = product(&tab, &ones, &ones).unwrap();
    assert_eq!(sq.latex(&tab, &name), "n");
    // 上三角の 1 の 2 乗: j−i+1
    let u = cases(&[(le(i(), j()), num(1))], num(0));
    let sq = product(&tab, &u, &u).unwrap();
    assert_eq!(same(&tab, &sq.entry(&tab), &cases(&[(le(i(), j()), add(&[j(), mul(&[num(-1), i()]), num(1)]))], num(0)), 1), Same::Yes);
    assert_eq!(same(&tab, &sq.entry(&tab), &cases(&[(le(i(), j()), add(&[j(), mul(&[num(-1), i()]), num(2)]))], num(0)), 1), Same::No { n: 1, i: 1, j: 1 });
    // min(i,j) = LLᵀ
    let l = cases(&[(le(j(), i()), num(1))], num(0));
    assert_eq!(same(&tab, &product(&tab, &l, &u).unwrap().entry(&tab), &T::Min(vec![i(), j()]), 1), Same::Yes);
    // 帯行列を右・左から掛けても（はみ出す項が 0 になるとき）
    let v = inverse(&tab, &l).unwrap().entry(&tab);
    let unit = cases(&[(eq(i(), j()), num(1))], num(0));
    assert_eq!(same(&tab, &product(&tab, &l, &v).unwrap().entry(&tab), &unit, 1), Same::Yes);
    assert_eq!(same(&tab, &product(&tab, &v, &l).unwrap().entry(&tab), &unit, 1), Same::Yes);
    assert!(product(&tab, &T::Max(vec![i(), j()]), &v).is_none());
    // 三重対角の 2 乗は、端だけ違う
    let t = band(num(2), num(-1), num(-1));
    let sq = product(&tab, &t, &t).unwrap();
    assert_eq!(sq.fix, vec![(Place::First(1), 0, tab.int(5)), (Place::Last(0), 0, tab.int(5))]);
    assert_eq!(sq.pieces.band(0), Some(&tab.int(6)));
    // 逆: 上三角の 1 → 1 と −1、min(i,j) → 2, −1（終わりだけ 1）、三重対角 → min(i,j)(n+1−max(i,j))/(n+1)
    let v = inverse(&tab, &u).unwrap();
    assert_eq!((v.pieces.band(0).cloned(), v.pieces.band(1).cloned(), v.pieces.band(-1).cloned()), (Some(tab.int(1)), Some(tab.int(-1)), Some(tab.int(0))));
    let v = inverse(&tab, &T::Min(vec![i(), j()])).unwrap();
    assert_eq!(v.fix, vec![(Place::Last(0), 0, tab.int(1))]);
    assert_eq!(v.pieces.band(0), Some(&tab.int(2)));
    let v = inverse(&tab, &t).unwrap();
    let want = mul(&[T::Min(vec![i(), j()]), add(&[n(), num(1), mul(&[num(-1), T::Max(vec![i(), j()])])]), inv(add(&[n(), num(1)]))]);
    assert_eq!(same(&tab, &v.entry(&tab), &want, 1), Same::Yes);
    // I+J: I − J/(n+1)
    let v = inverse(&tab, &cases(&[(eq(i(), j()), num(2))], num(1))).unwrap();
    assert_eq!(v.latex(&tab, &name), r"\begin{cases}\frac{n}{n+1} & i=j\\-\frac{1}{n+1} & i\ne j\end{cases}");
    // min(i,j)⁻¹ のトレースは 2n−1（終わりの対角だけ 1）
    let v = inverse(&tab, &T::Min(vec![i(), j()])).unwrap();
    assert_eq!(latex(&tab, &v.trace(&tab).unwrap(), &name), "2n-1");
    // 階数・トレース
    let of = |t: &T| rank(&tab, t, det(&tab, t).as_ref());
    assert_eq!(of(&add(&[i(), j()])), Some(Rank::Min(2)));
    assert_eq!(of(&T::Max(vec![i(), j()])), Some(Rank::Full));
    assert_eq!(of(&cases(&[(eq(i(), j()), var("a"))], num(1))), Some(Rank::Unless));
    assert_eq!(latex(&tab, &trace(&tab, &mul(&[i(), j()])).unwrap(), &name), r"\frac{n(2n+1)(n+1)}{6}");
}

/// 規則の答えを、決めた乱数で作った行列の値と比べる（合わない答えが 1 つでも出れば落ちる）
#[test]
fn random_families_agree_with_their_values() {
    let mut seed = 7u64;
    let mut next = |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % m
    };
    let mut answered = 0;
    for _ in 0..120 {
        let mut part = |v: T| match next(5) {
            0 => num(next(5) as i128 - 2),
            1 => v,
            2 => add(&[v, num(next(3) as i128)]),
            3 => pow(num(2), v),
            _ => var("a"),
        };
        let (p, q, r, s, d) = (part(i()), part(j()), part(i()), part(j()), part(i()));
        let t = cases(&[(lt(i(), j()), mul(&[r, s])), (lt(j(), i()), mul(&[p, q]))], d);
        let tab = table();
        let Some(d) = det(&tab, &t) else { continue };
        answered += 1;
        // 照らし合わせより大きい n でも合う
        for size in d.from..=13 {
            let at = Env { seed: 5, ..Env::new(&[(S, size)]) };
            let m = entries_mod(&t, size, size, &at).unwrap();
            assert_eq!(d.residue(&tab, &at), Some(det_mod(m, at.modulus)), "n={size} {t:?} {d:?}");
        }
        if let Answer::Closed(h) = &d.answer {
            assert!(!h.prods.iter().any(|p| matches!(p, Prod::Pairs(_) | Prod::Grid(_))));
        }
    }
    assert!(answered > 60, "{answered}");
}

/// 大きさが数: 余りから組み立てた値が、分数の掃き出しと同じ
#[test]
fn large_determinants() {
    for size in [1usize, 2, 5, 9] {
        let a: Vec<i128> = (0..size * size).map(|k| (k * k % 17) as i128 - 8).collect();
        let rows = a.chunks(size).map(|r| r.iter().map(|v| Rat::int(*v)).collect()).collect();
        let want = det::rational(rows).unwrap();
        let mut w = big::Work::new(a, size);
        while !w.done() {
            w.step(None);
        }
        for (m, r) in &w.parts {
            assert_eq!(int_mod(want.n, *m), *r);
        }
    }
    // 200 次の max(i,j) は −200
    let size = 200;
    let a: Vec<i128> = (0..size * size).map(|k| (k / size).max(k % size) as i128 + 1).collect();
    let mut w = big::Work::new(a, size);
    let clock = std::time::Instant::now();
    while !w.done() {
        w.step(None);
    }
    assert!(w.parts.iter().all(|(m, r)| *r == m - 200));
    eprintln!("200 次: {:?}（素数 {} 個）", clock.elapsed(), w.parts.len());
    assert!(big::is_prime((1 << 61) - 1) && !big::is_prime(((1 << 61) - 1) / 3 * 3));
}

/// 幅 2 の帯行列: 係数の一定な漸化式と、その閉じた式
#[test]
fn wide_bands_follow_a_recurrence() {
    let wide = |a: [i128; 5]| {
        let at = |c: i128| eq(j(), add(&[i(), num(c)]));
        cases(&[(at(-2), num(a[0])), (at(-1), num(a[1])), (at(0), num(a[2])), (at(1), num(a[3])), (at(2), num(a[4]))], num(0))
    };
    // 2 階差分の 2 乗 (1,−4,6,−4,1): (n+1)(n+2)²(n+3)/12
    let (text, rule, _) = found(&wide([1, -4, 6, -4, 1]));
    assert!(matches!(rule, Rule::Band(6)) && text == r"\frac{(n+3)(n+2)^{2}(n+1)}{12}", "{text} {rule:?}");
    // 1 つおきの三重対角（3、±2 の所が 1）: 偶数番と奇数番の 2 つに分かれる。閉じた式には直らないので、漸化式
    let (text, rule, _) = found(&wide([1, 0, 3, 0, 1]));
    assert!(matches!(rule, Rule::Band(6)) && text.contains("から"), "{text}");
    // 全部 1 の帯。値は 1, 0, 0, 1, 1, 0, …（手で計算した初めの値で）
    let tab = table();
    let d = det(&tab, &wide([1, 1, 1, 1, 1])).unwrap();
    let of = |n: i64| d.residue(&tab, &Env::new(&[(S, n)])).unwrap();
    assert_eq!([of(1), of(2), of(3), of(4), of(5)], [1, 0, 0, 0, 1]);
    // 照らし合わせより大きい大きさでも、掃き出した値と同じ
    for a in [[1, -4, 6, -4, 1], [2, 1, 3, -1, 1], [0, 5, 1, 2, 3], [1, 1, 1, 1, 1]] {
        let t = wide(a);
        let d = det(&tab, &t).unwrap_or_else(|| panic!("{a:?}"));
        for n in [11, 17] {
            let at = Env::new(&[(S, n)]);
            assert_eq!(d.residue(&tab, &at), Some(det_mod(entries_mod(&t, n, n, &at).unwrap(), at.modulus)), "{a:?} n={n}");
        }
    }
}

/// 端の行・列・角だけ違う行列
#[test]
fn edges_that_differ() {
    let step = band(num(2), num(-1), num(-1));
    let both = |k: T| C::And(vec![eq(i(), j()), eq(j(), k)]);
    let first = cases(&[(both(num(1)), num(1))], step.clone());
    let last = cases(&[(both(n()), num(1))], step.clone());
    for t in [&first, &last] {
        let (text, rule, _) = found(t);
        assert_eq!((text.as_str(), rule), ("1", Rule::Corner));
    }
    // (1,1) の成分が a: an − (n−1)
    let (text, ..) = found(&cases(&[(both(num(1)), var("a"))], step));
    assert_eq!(text, "an-n+1");
    // 縁が 1、対角が 3: 3^{n−2}(4−n)
    let bordered = cases(&[(eq(i(), num(1)), num(1)), (eq(j(), num(1)), num(1)), (eq(i(), j()), num(3))], num(0));
    let (text, rule, _) = found(&bordered);
    assert_eq!((text.as_str(), rule), ("-3^{n-2}(n-4)", Rule::Arrow));
    let end = cases(&[(eq(i(), n()), num(1)), (eq(j(), n()), num(1)), (eq(i(), j()), num(3))], num(0));
    assert_eq!(found(&end).0, text);
    // 1 行目だけ i+j、ほかは ij: 階数は 2 以下
    let row = cases(&[(eq(i(), num(1)), add(&[i(), j()]))], mul(&[num(2), i(), j()]));
    let (text, rule, from) = found(&row);
    assert_eq!((text.as_str(), rule, from), ("0", Rule::Edges(1, 1), 3));
}

// ---- パフィアンと、小行列式の和（wedge.rs） ----

use super::wedge::{binomial_mod, general, joined, pfaffian, sum, Lost, Rule as Way, B, W};

fn wide() -> Table {
    Table::new(&[I, J, S, K, P, "#t", "#g", W])
}

/// 上が f、下がその符号違い
fn skew(f: T, turned: T) -> T {
    cases(&[(lt(i(), j()), f), (eq(i(), j()), num(0))], mul(&[num(-1), turned]))
}

#[track_caller]
fn pf_is(t: &T, value: &T, from: i64, rule: Way) {
    let tab = wide();
    let d = pfaffian(&tab, t).unwrap_or_else(|e| panic!("{e:?}: {t:?}"));
    assert_eq!(d.answer, read(&tab, value).unwrap());
    assert_eq!((d.from, d.rule), (from, rule));
}

#[test]
fn pfaffians_of_any_size() {
    // 符号だけ: 1。q^{j−i}: 1 段ごとに q
    pf_is(&skew(num(1), num(1)), &num(1), 1, Way::Product);
    pf_is(&skew(pow(var("q"), sub(j(), i())), pow(var("q"), sub(i(), j()))), &pow(var("q"), n()), 1, Way::Product);
    // i−j は階数 2: n = 1 で −1、n ≥ 2 で 0。x_i−x_j も
    pf_is(&sub(i(), j()), &num(0), 2, Way::Rank(2));
    pf_is(&sub(seq("x", i()), seq("x", j())), &num(0), 2, Way::Rank(2));
    // 三重対角の上が c: c^n
    pf_is(&band(num(0), var("c"), mul(&[num(-1), var("c")])), &pow(var("c"), n()), 1, Way::Tridiagonal);
    // 上が i·j: Π(2k−1)(2k) = (2n)!。n = 3 で 720
    let tab = wide();
    let d = pfaffian(&tab, &skew(mul(&[i(), j()]), mul(&[i(), j()]))).unwrap();
    assert_eq!(d.answer.residue(&tab, &Env::new(&[(S, 3)])), Some(720));
    // 成分に大きさ N があるもの: 上が N なら (2n)^n
    pf_is(&skew(n(), n()), &pow(mul(&[num(2), n()]), n()), 1, Way::Product);
    // シューア
    let x = |k: T| seq("x", k);
    let d = pfaffian(&tab, &mul(&[sub(x(i()), x(j())), inv(add(&[x(i()), x(j())]))])).unwrap();
    assert_eq!(d.answer.latex(&tab, &name), r"\prod_{1\le i<j\le 2n}\frac{x_{i}-x_{j}}{x_{i}+x_{j}}");
    assert_eq!(d.rule, Way::Schur);
    // 交代でない・規則が無い
    assert_eq!(pfaffian(&tab, &T::Min(vec![i(), j()])), Err(Lost::Shape));
    assert_eq!(pfaffian(&tab, &cases(&[(eq(i(), j()), num(1))], sub(i(), j()))), Err(Lost::Shape));
    assert_eq!(pfaffian(&tab, &skew(add(&[i(), j()]), add(&[i(), j()]))), Err(Lost::Rule));
}

#[test]
fn sums_of_principal_minors() {
    let tab = wide();
    let is = |t: &T, k: usize, value: &T| {
        let s = sum(&tab, t, k).unwrap_or_else(|| panic!("{t:?}"));
        assert_eq!(latex(&tab, &s.f, &name), read(&tab, value).unwrap().latex(&tab, &name), "k = {k}");
        s.rule
    };
    let down = |c: i128| add(&[n(), num(c)]);
    // min(i,j): C(n+k, 2k)
    is(&T::Min(vec![i(), j()]), 1, &mul(&[n(), down(1), T::Num(1, 2)]));
    is(&T::Min(vec![i(), j()]), 2, &mul(&[down(2), down(1), n(), down(-1), T::Num(1, 24)]));
    assert_eq!(is(&T::Min(vec![i(), j()]), 3, &mul(&[down(3), down(2), down(1), n(), down(-1), down(-2), T::Num(1, 720)])), Way::Newton);
    // i−j: Σ(i−j)² = n²(n²−1)/12、3 次からは 0
    is(&sub(i(), j()), 2, &mul(&[n(), n(), down(1), down(-1), T::Num(1, 12)]));
    assert_eq!(is(&sub(i(), j()), 3, &num(0)), Way::Lemma(2));
    // I + J: (k+1)C(n, k)
    let one = cases(&[(eq(i(), j()), num(2))], num(1));
    is(&one, 2, &mul(&[num(3), n(), down(-1), T::Num(1, 2)]));
}

#[test]
fn sums_of_any_degree() {
    let tab = wide();
    let whole = |t: &T| {
        let g = general(&tab, t).unwrap();
        let f = joined(&tab, &g, 0).unwrap();
        // 小さい n, k の値と照らし合わせる
        for n in 2..=7 {
            for k in 0..=n {
                let env = Env::new(&[(S, n), (W, k)]);
                let own = super::wedge::direct_mod(t, &env).unwrap()[k as usize];
                let f = tab.put(&f, B, &tab.int(1)).unwrap();
                assert_eq!(mul_mod(closed::residue(&tab, &f, &env).unwrap(), binomial_mod(n, k, env.modulus), env.modulus), own, "n = {n}, k = {k}");
            }
        }
        f
    };
    let (b, k) = (tab.letter(B).unwrap(), tab.letter(W).unwrap());
    // I + J: (k+1)C(n, k)。tI + J も
    assert_eq!(whole(&cases(&[(eq(i(), j()), num(2))], num(1))), tab.mul(&b, &tab.add(&k, &tab.int(1)).unwrap()).unwrap());
    whole(&cases(&[(eq(i(), j()), add(&[var("t"), num(1)]))], num(1)));
    // 三角で対角が 3: 3^k C(n, k)
    assert_eq!(whole(&cases(&[(eq(i(), j()), num(3)), (lt(i(), j()), mul(&[i(), j()]))], num(0))), tab.mul(&b, &tab.power(&tab.int(3), &Lin::var(W)).unwrap()).unwrap());
    // 2I + (i−j): 階数 2
    whole(&cases(&[(eq(i(), j()), num(2))], sub(i(), j())));
    // 階数だけのもの: 次数ごとに
    let g = general(&tab, &sub(i(), j())).unwrap();
    assert!(tab.is_zero(&g.c) && g.e.len() == 3 && tab.is_zero(&g.e[1]));
    assert!(joined(&tab, &g, 0).is_none());
    // 対角が一定でない・規則の無いもの
    assert!(general(&tab, &T::Min(vec![i(), j()])).is_none());
}
