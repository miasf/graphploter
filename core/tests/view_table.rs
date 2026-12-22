//! 升目に並べた数と、整数の点の等式（文書 25 の FV5）のテスト。中身は `core/src/views/table.rs`。
//! 正解は、手計算か、式を使わない別の計算（総当たり・ビットの計算・足し算だけのパスカルの三角形）で出す。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_table)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use std::collections::BTreeSet;

use graph_core::equation::Plot;
use graph_core::raster::RasterKind;
use graph_core::scene::{Cells, Part, Scene, Target};
use graph_core::timing;
use graph_core::views::table::{board, reveal, spiral, steps, Color, Paint, Place};
use view::{points, Sheet};

type Pairs = BTreeSet<(i64, i64)>;

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn prime(n: i64) -> bool {
    n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

/// 絵の点の集合（重なりが無いことも見る）
fn drawn(s: &Scene) -> Pairs {
    let all = points(&s.points[0]);
    let out: Pairs = all.iter().map(|p| (p[0] as i64, p[1] as i64)).collect();
    assert_eq!(out.len(), all.len());
    assert!(all.iter().all(|p| p.iter().all(|v| v.fract() == 0.0)));
    out
}

/// [-10, 10]² の総当たり
fn brute(f: impl Fn(i64, i64) -> bool) -> Pairs {
    (-10..=10).flat_map(|x| (-10..=10).map(move |y| (x, y))).filter(|&(x, y)| f(x, y)).collect()
}

fn lattice(cond: &str) -> Scene {
    Sheet::new(&[&format!("⦃(x,y)∣((x,y)∈ℤ×ℤ)∧({cond})⦄")]).param("k", 13.0).scene(0)
}

/// 表の i 行 j 列（上の行・左の列から 0 で数える）の塗りの数
fn at(c: &Cells, i: usize, j: usize) -> f32 {
    c.raster.data[(c.raster.h - 1 - i) * c.raster.w + j]
}

/// 升の値: 値ごとの色なら説明の字を数に戻す
fn value(c: &Cells, i: usize, j: usize) -> f64 {
    let v = at(c, i, j);
    if c.raster.kind == RasterKind::Class { c.raster.labels[v as usize].replace('−', "-").parse().unwrap() } else { f64::from(v) }
}

const A21: &str = "A=⦃-10,-9,-8,-7,-6,-5,-4,-3,-2,-1,0,1,2,3,4,5,6,7,8,9,10⦄";

/// 今の有限集合の道の点と、その種類の文
fn finite(cond: &str) -> (Pairs, String) {
    let l = Sheet::new(&[&format!("⦃(x,y)∣((x,y)∈A×A)∧({cond})⦄"), A21]).read(0).unwrap();
    let Plot::Points { points, .. } = l.plot else { panic!("有限集合の道でない: {}", l.kind) };
    (points.iter().map(|p| (p[0] as i64, p[1] as i64)).collect(), l.kind)
}

// ---- 整数の点 ----

#[test]
fn equations_on_integer_points() {
    // x² + y² = 50: (±1, ±7), (±7, ±1), (±5, ±5)
    let s = lattice("x^(2)+y^(2)=50");
    let mut want = Pairs::new();
    for (a, b) in [(1, 7), (7, 1), (5, 5)] {
        want.extend([(a, b), (-a, b), (a, -b), (-a, -b)]);
    }
    assert_eq!(want.len(), 12);
    assert_eq!(drawn(&s), want);
    assert_eq!(s.kind, "整数の点 12 個。表示範囲の格子の点 441 個を調べた");

    // gcd(x, y) = 1 は 256 点で、有限集合の道とも総当たりとも同じ
    let s = lattice("gcd (x,y)=1");
    assert_eq!(drawn(&s).len(), 256);
    assert_eq!(drawn(&s), brute(|x, y| gcd(x, y) == 1));
    assert_eq!(drawn(&s), finite("gcd(x,y)=1").0);
}

#[test]
fn many_kinds_of_conditions() {
    let cases: Vec<(&str, Box<dyn Fn(i64, i64) -> bool>)> = vec![
        ("mod((x)-(y),3)=0", Box::new(|x, y| (x - y).rem_euclid(3) == 0)),
        ("x^(2)+y^(2)<=25, gcd (x,y)=1", Box::new(|x, y| x * x + y * y <= 25 && gcd(x, y) == 1)),
        ("isprime(x^2+y^2)=1", Box::new(|x, y| prime(x * x + y * y))),
        // スライダー k = 13・べきの大きい式・分数・根号・整数になる条件
        ("x^2+y^2=k", Box::new(|x, y| x * x + y * y == 13)),
        ("x^4+y^4=97", Box::new(|x, y| x.pow(4) + y.pow(4) == 97)),
        ("x^2/4+y^2/9=2", Box::new(|x, y| 9 * x * x + 4 * y * y == 72)),
        ("1/x+1/y=1/2", Box::new(|x, y| x != 0 && y != 0 && 2 * (x + y) == x * y)),
        ("sqrt(x^2+y^2)=5", Box::new(|x, y| x * x + y * y == 25)),
        ("(x+2y)/5∈ℤ", Box::new(|x, y| (x + 2 * y).rem_euclid(5) == 0)),
        ("floor(sqrt(x^2+y^2))=4", Box::new(|x, y| (16..25).contains(&(x * x + y * y)))),
        ("x=2∨y=x+1", Box::new(|x, y| x == 2 || y == x + 1)),
        // 分数のまま比べる（f64 では 0.1 + 0.2 ≠ 0.3）
        ("0.1x+0.2y=0.3", Box::new(|x, y| x + 2 * y == 3)),
    ];
    for (cond, f) in cases {
        assert_eq!(drawn(&lattice(cond)), brute(f), "{cond}");
    }
    // x² = y² + 1000 は範囲の中に無い。無いと書く
    let s = lattice("x^2=y^2+1000");
    assert!(s.points[0].is_empty() && s.notes[0].contains("条件に合う整数の点がありません"));
    // 小数の計算で等しいとしたときは、そう書く。正確に決まる式では書かない
    assert!(lattice("cos(pi x)=1").notes.iter().any(|n| n.contains("小数の計算")));
    assert_eq!(drawn(&lattice("cos(pi x)=1")), brute(|x, _| x % 2 == 0));
    assert!(lattice("(x+2y)/5∈ℤ").notes.is_empty());
}

#[test]
fn other_letters_dimensions_and_names() {
    // 自然数は 1 から
    let s = Sheet::new(&["⦃(m,n)∣((m,n)∈ℕ×ℕ)∧(m n=12)⦄"]).scene(0);
    assert_eq!(drawn(&s), Pairs::from([(2, 6), (3, 4), (4, 3), (6, 2)]));
    // 数直線の上（横の軸に置く）
    let s = Sheet::new(&["⦃n∣(n∈ℤ)∧(isprime (n)=1)⦄"]).scene(0);
    assert_eq!(drawn(&s), Pairs::from([(2, 0), (3, 0), (5, 0), (7, 0)]));
    let s = Sheet::new(&["⦃n∣(n∈ℤ)∧(n>7)⦄"]).scene(0);
    assert_eq!(drawn(&s), Pairs::from([(8, 0), (9, 0), (10, 0)]));
    // 空間: 三平方の数。3D では表示範囲の全部、2D では z = 0 だけ
    let cone = Sheet::new(&["⦃(x,y,z)∣((x,y,z)∈ℤ×ℤ×ℤ)∧(x^(2)+y^(2)=z^(2))⦄"]);
    let n = (-10i64..=10).flat_map(|x| (-10i64..=10).flat_map(move |y| (-10i64..=10).map(move |z| (x, y, z)))).filter(|(x, y, z)| x * x + y * y == z * z).count();
    assert_eq!(cone.clone().solid().scene(0).points[0].len(), n);
    let flat = cone.scene(0);
    assert_eq!(drawn(&flat), Pairs::from([(0, 0)]));
    assert!(flat.notes[0].contains("z = 0"));
    // 名前の定義の行と、その名前だけの行。ほかの機能は図形として使える
    let sheet = Sheet::new(&["S= ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(gcd (x,y)=1)⦄", "S", "@viewprobe((0,0),1,S)"]);
    let l = sheet.read(0).unwrap();
    assert_eq!((l.def.as_deref(), l.kind.starts_with("S の定義（整数の点 256 個")), (Some("S"), true), "{}", l.kind);
    let l = sheet.read(1).unwrap();
    assert_eq!((l.used, l.def), (vec!["S".to_string()], None));
    assert_eq!(drawn(&sheet.scene(1)).len(), 256);
    assert_eq!(sheet.scene(2).points[4].len(), 256);
    // 使ったスライダーを数える
    assert_eq!(Sheet::new(&["⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x+y=a)⦄"]).param("a", 1.0).read(0).unwrap().used_params, ["a"]);
}

#[test]
fn the_usual_ways_are_kept() {
    // 不等式だけ・範囲を全部書いた集合・ℤ × ℝ・像集合は、今までの道
    for r in [
        "⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^(2)+y^(2)<=25)⦄", "⦃(x,y)∣x,y∈ℤ,x^(2)<=y^(2)⦄", "⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x≠y)⦄", "⦃(x,y)∣x∈ℤ,y=x^2⦄",
        "⦃(x,y)∣x∈ℤ,y∈ℤ,-5<=x<=5,-5<=y<=5,x^2+y^2=25⦄", "⦃(p/q,1/q)∣p∈ℤ,q∈ℤ,1<=q<=5,0<=p<=q,gcd(p,q)=1⦄", "⦃(x,y)∣((x,y)∈ℤ×ℝ)∧(y=2x)⦄", "⦃x∣(x∈ℤ)∧(x>3)⦄",
    ] {
        let l = Sheet::new(&[r]).read(0).unwrap();
        assert!(!matches!(l.plot, Plot::Scene(_)) && l.kind.starts_with("像集合"), "{r}: {}", l.kind);
    }
    // 数の組の列 [0, 1/n]・(1/n, n) の定義は今までどおり
    for r in ["C_(n)=[0,((1)/(n))]", "C_(n)=(1/n,n)", "C=⦃x∣mod(x,3)<1/2⦄"] {
        assert_eq!(Sheet::new(&[r]).kind(0), "C の定義", "{r}");
    }
    // 素数の条件で、素数でない点は「境目で決められない点」でなく、ただの入らない点
    let (found, kind) = finite("isprime(x^2+y^2)=1");
    assert_eq!(found, brute(|x, y| prime(x * x + y * y)));
    assert!(!kind.contains("境目"), "{kind}");
}

#[test]
fn a_wide_view_is_cut_by_time_and_continued() {
    timing::forget_all();
    timing::set_work_slice(5.0);
    let mut sheet = Sheet::new(&["⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(gcd (x,y)=1)⦄"]);
    sheet.view = [-3000.0, 3000.0, -3000.0, 3000.0, -10.0, 10.0];
    let mut counts = Vec::new();
    for _ in 0..3 {
        let _slice = timing::begin_slice();
        let s = sheet.scene(0);
        counts.push(s.points[0].len());
        assert!(timing::take_unfinished().contains("マスまで") && s.kind.contains("所まで"), "{}", s.kind);
    }
    assert!(counts[0] > 1000 && counts[0] < counts[1] && counts[1] < counts[2], "{counts:?}");
    // 小さい範囲なら、続けて頼むと最後まで進み、区切らないときと同じ絵
    sheet.view = [-150.0, 150.0, -150.0, 150.0, -10.0, 10.0];
    timing::set_work_slice(0.5);
    let mut last = None;
    for _ in 0..2000 {
        let _slice = timing::begin_slice();
        let s = sheet.scene(0);
        if timing::take_unfinished().is_empty() {
            last = Some(s);
            break;
        }
    }
    timing::set_work_slice(0.0);
    timing::forget_all();
    let n = (-150..=150).flat_map(|x| (-150..=150).map(move |y| gcd(x, y))).filter(|g| *g == 1).count();
    assert_eq!(last.expect("終わらない").points[0].len(), n);
    assert_eq!(sheet.scene(0).points[0].len(), n);
}

// ---- 表 ----

#[test]
fn a_table_of_remainders() {
    for rows in [&["{table} (c,12,12)", "c(i,j)=mod(ij,7)"][..], &["{table} (mod (ij,7),12,12)"][..]] {
        let s = Sheet::new(rows).scene(0);
        let c = s.cells.as_ref().unwrap();
        assert_eq!((s.kind.as_str(), c.raster.w, c.raster.h, c.raster.kind), ("12 × 12 の表", 12, 12, RasterKind::Class));
        assert_eq!(c.raster.labels, ["0", "1", "2", "3", "4", "5", "6"]);
        // 番号がそのまま値なので、字を別に渡さない
        assert!(c.numbers && c.texts.is_empty());
        for i in 1..=12usize {
            for j in 1..=12 {
                assert_eq!(at(c, i - 1, j - 1) as usize, i * j % 7, "{i},{j}");
            }
        }
        // 升の中心は (j, −i)。カーソルの番号も (i, j)
        assert_eq!(c.raster.rect, [0.5, 12.5, -12.5, -0.5]);
        let x = c.index.as_ref().unwrap();
        assert_eq!((x.first, x.right, x.up), ([12, 1], [0, 1], [-1, 0]));
        assert_eq!(s.labels.len(), 24);
    }
    // 向きが分かる式: c(i, j) = 10 i + j、2 行 3 列
    let sheet = Sheet::new(&["{table}(10i+j,2,3)"]);
    let c = sheet.scene(0).cells.unwrap();
    assert_eq!(c.texts, ["21", "22", "23", "11", "12", "13"]);
    // 始まりを 0 に・行を下から上へ
    let s = sheet.clone().set("zero", true).scene(0);
    assert_eq!(value(s.cells.as_ref().unwrap(), 0, 0), 0.0);
    let s = sheet.set("up", true).scene(0);
    let c = s.cells.unwrap();
    assert_eq!((c.texts[0].as_str(), c.raster.rect), ("11", [0.5, 3.5, 0.5, 2.5]));
    assert_eq!(c.index.unwrap().up, [1, 0]);
}

#[test]
fn binomial_parity_is_exact() {
    // 64 段の奇数は 3⁶ = 729 個。C(i, j) が奇数 ⇔ j の 2 進の 1 が全部 i にもある
    let odd = |c: &Cells, n: usize| {
        let mut count = 0;
        for i in 0..n {
            for j in 0..n {
                let want = j <= i && j & !i == 0;
                assert_eq!(at(c, i, j) == 1.0, want, "{i},{j}");
                count += usize::from(want);
            }
        }
        count
    };
    let s = Sheet::new(&["{table}(c,64,64)", "c(i,j)=mod(nCr(i,j),2)"]).set("zero", true).scene(0);
    assert_eq!(odd(s.cells.as_ref().unwrap(), 64), 729);
    let s = Sheet::new(&["{table}(c,64,64)", "c(i,j)=mod(nCr(i-1,j-1),2)"]).scene(0);
    assert_eq!(odd(s.cells.as_ref().unwrap(), 64), 729);
    let s = Sheet::new(&["{table}(mod(nCr(i,j),2),256,256)"]).set("zero", true).scene(0);
    assert_eq!(odd(s.cells.as_ref().unwrap(), 256), 6561);
    // 法 3・法 6（素数でない）は、足し算だけのパスカルの三角形と比べる
    for m in [3u64, 6] {
        let c = Sheet::new(&[&format!("{{table}}(mod(nCr(i,j),{m}),90,90)")]).set("zero", true).scene(0).cells.unwrap();
        let mut row = vec![0u64; 90];
        row[0] = 1;
        for i in 0..90 {
            for (j, want) in row.iter().enumerate() {
                assert_eq!(value(&c, i, j), *want as f64, "mod {m}: {i},{j}");
            }
            for j in (1..90).rev() {
                row[j] = (row[j] + row[j - 1]) % m;
            }
        }
    }
}

#[test]
fn big_whole_numbers_are_written_exactly() {
    let s = Sheet::new(&["{table}(nCr(i,j),63,63)"]).scene(0);
    let c = s.cells.unwrap();
    // C(63, 31) を足し算だけで
    let mut row = vec![0u128; 65];
    row[0] = 1;
    for _ in 0..63 {
        for j in (1..65).rev() {
            row[j] += row[j - 1];
        }
    }
    assert_eq!(c.texts[30], row[31].to_string());
    assert!(s.notes.iter().any(|n| n.contains("対数")));
    // 2 のべきの余り（値は 300 桁を超える）: 2 の位数は法 7 で 3
    let c = Sheet::new(&["{table}(mod(2^(ij),7),40,40)"]).scene(0).cells.unwrap();
    for i in 1..=40usize {
        for j in 1..=40 {
            assert_eq!(value(&c, i - 1, j - 1), [1.0, 2.0, 4.0][i * j % 3]);
        }
    }
    // とても大きい値は、桁数の形の字
    let c = Sheet::new(&["{table}(2^(100n),3)"]).set("write", "value").scene(0).cells.unwrap();
    assert_eq!(&c.texts[..3], ["1.26×10³⁰", "1.60×10⁶⁰", "2.03×10⁹⁰"]);
    // f64 に入らない 2⁴⁰⁰⁰ も、色と字が出る
    let c = Sheet::new(&["{table}(2^(4000n),1)"]).set("write", "value").scene(0).cells.unwrap();
    assert_eq!((c.texts[0].as_str(), c.raster.data[0].is_finite()), ("1.31×10¹²⁰⁴", true));
}

#[test]
fn functions_of_two_numbers() {
    let table = |rows: &[&str]| Sheet::new(rows).scene(0).cells.unwrap();
    let check = |rows: &[&str], f: &dyn Fn(i64, i64) -> f64| {
        let c = table(rows);
        for i in 1..=6 {
            for j in 1..=6 {
                assert!((value(&c, i as usize - 1, j as usize - 1) - f(i, j)).abs() < 1e-6, "{rows:?}: {i},{j}");
            }
        }
    };
    check(&["{table}( gcd ,6,6)"], &|i, j| gcd(i, j) as f64);
    check(&["{table}(c,6,6)", "c(i,j)=@cases(1,i=j;0)"], &|i, j| f64::from(i == j));
    check(&["{table}(c,6,6)", "c(i,j)= @indicator( @cases(1, i<j; 0) )"], &|i, j| f64::from(i < j));
    check(&["{table}(c,6,6)", "c(i,j)=(-1)^(i+j)"], &|i, j| if (i + j) % 2 == 0 { 1.0 } else { -1.0 });
    check(&["{table}(c,6,6)", "c(i,j)=@sum(k,1,i) k j"], &|i, j| (i * (i + 1) / 2 * j) as f64);
    check(&["{table}(c,6,6)", "c(i,j)=mod(i^2+j^2,5)"], &|i, j| ((i * i + j * j) % 5) as f64);
    check(&["{table}(c,6,6)", "c(n,k)=n/k"], &|i, j| i as f64 / j as f64);
    check(&["{table}(c,6,6)", "c(i,j)=mod(i-2j,3)"], &|i, j| (i - 2 * j).rem_euclid(3) as f64);
    check(&["{table}(c,6,6)", "c(x,y)=min(x,y)"], &|i, j| i.min(j) as f64);
    // 負の値の番号は、値の字を渡す
    let c = table(&["{table}(c,2,2)", "c(i,j)=(-1)^(i+j)"]);
    assert_eq!((c.raster.labels, c.texts), (vec!["−1".to_string(), "1".into()], vec!["−1".to_string(), "1".into(), "1".into(), "−1".into()]));
    // 値の無い升は空白で、数を知らせる
    let s = Sheet::new(&["{table}(sqrt(i-j),3,3)"]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("マス 3 個は空白")), "{:?}", s.notes);
    assert!(at(s.cells.as_ref().unwrap(), 0, 2).is_nan());
    let c = table(&["{table}(1/(i-j),3,3)"]);
    assert!(at(&c, 1, 1).is_nan() && at(&c, 1, 0) == 1.0 && at(&c, 0, 2) == -0.5);
}

#[test]
fn a_changed_definition_makes_a_new_table() {
    // 行の文が同じでも、使う定義が変われば計算し直す（覚えた前の表を出さない）
    for m in [2, 3, 5] {
        let c = Sheet::new(&["{table}(c,4,4)", &format!("c(i,j)=mod(i+j,{m})")]).scene(0).cells.unwrap();
        assert_eq!(value(&c, 3, 3), f64::from(8 % m));
        let s = Sheet::new(&["S", "S=⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^2+y^2=r(1))⦄", &format!("r(x)=x+{}", m * m - 1)]).scene(0);
        assert_eq!(drawn(&s), brute(|x, y| x * x + y * y == i64::from(m * m)));
        let s = Sheet::new(&["{table}(C,2)", "C_(n)=⦃x∣0<x<r(n)⦄", &format!("r(x)=x+{m}")]).scene(0);
        assert_eq!(bands(&s, 2)[1], [[0.0, f64::from(m + 2)]]);
    }
}

#[test]
fn matrices_and_relations() {
    let s = Sheet::new(&["{table}(A)", "A=⟦1,2,a;3,-4.5,6⟧"]).param("a", 9.0).scene(0);
    let c = s.cells.unwrap();
    assert_eq!((c.raster.w, c.raster.h, c.raster.kind, s.kind.as_str()), (3, 2, RasterKind::Value, "2 行 3 列の行列の表"));
    assert_eq!(c.raster.data, [3.0, -4.5, 6.0, 1.0, 2.0, 9.0]);
    assert_eq!(c.texts, ["3", "−4.5", "6", "1", "2", "9"]);
    // 約数の関係: 台の要素を見出しに
    let elements = [1, 2, 3, 4, 6, 12];
    let s = Sheet::new(&["{table}(R)", "R=⦃(x,y)∣((x,y)∈A×A)∧(x∣y)⦄", "A=⦃1,2,3,4,6,12⦄"]).scene(0);
    let c = s.cells.as_ref().unwrap();
    for (i, a) in elements.iter().enumerate() {
        for (j, b) in elements.iter().enumerate() {
            assert_eq!(at(c, i, j) == 1.0, b % a == 0, "{a} ∣ {b}");
        }
    }
    assert_eq!(c.raster.labels, ["入らない", "入る"]);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["1", "2", "3", "4", "6", "12", "1", "2", "3", "4", "6", "12"]);
    // 組を並べた関係
    let c = Sheet::new(&["{table}(R)", "R=⦃(1,2),(2,3),(3,1)⦄"]).scene(0).cells.unwrap();
    assert_eq!(c.raster.data, [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0]);
    // 平面の集合に番号の点が入るか: x² + y² ≤ 9
    let c = Sheet::new(&["{table}(S,4,4)", "S=⦃(x,y)∣x^2+y^2<=9⦄"]).scene(0).cells.unwrap();
    for i in 1..=4usize {
        for j in 1..=4 {
            assert_eq!(at(&c, i - 1, j - 1) == 1.0, i * i + j * j <= 9);
        }
    }
}

// ---- 1 から N まで ----

#[test]
fn numbers_in_a_row_of_width_w() {
    let sheet = Sheet::new(&["{table} ( isprime ,2000,w)"]).param("w", 30.0);
    let l = sheet.read(0).unwrap();
    assert_eq!((l.used_params, l.kind.as_str()), (vec!["w".to_string()], "1〜2000 を幅 30 で並べた表（マスの数は番号、色が値）".replace("（マスの数は番号、色が値）", "").as_str()));
    let c = sheet.scene(0).cells.unwrap();
    assert_eq!((c.raster.w, c.raster.h), (30, 67));
    for n in 1..=2000usize {
        let (i, j) = ((n - 1) / 30, (n - 1) % 30);
        assert_eq!(at(&c, i, j) == 1.0, prime(n as i64), "{n}");
        assert_eq!(c.texts[(66 - i) * 30 + j], n.to_string());
    }
    // 2000 までの素数は 303 個。余った升は空白
    assert_eq!(c.raster.data.iter().filter(|v| **v == 1.0).count(), 303);
    assert_eq!(c.raster.data.iter().filter(|v| v.is_nan()).count(), 10);
    // ⚙ の幅（スライダーの名前でもよい）・端数は丸めて知らせる
    let s = Sheet::new(&["{table}(n^2,20)"]).param("w", 6.7).set("width", "w").scene(0);
    assert_eq!(s.cells.unwrap().raster.w, 7);
    assert!(s.notes[0].contains("6.7 を 7 に丸めました"));
}

#[test]
fn the_square_spiral() {
    // 1 が真ん中、2 は右、3 は上、… となり合う升を通り、どの升も 1 回
    let head: Vec<[i64; 2]> = (0..10).map(spiral).collect();
    assert_eq!(head, [[0, 0], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1], [2, -1]]);
    let all: Vec<[i64; 2]> = (0..2500).map(spiral).collect();
    assert!(all.windows(2).all(|w| (w[0][0] - w[1][0]).abs() + (w[0][1] - w[1][1]).abs() == 1));
    assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), 2500);
    let s = Sheet::new(&["{table}( isprime ,2000)"]).set("layout", "spiral").scene(0);
    let c = s.cells.unwrap();
    assert_eq!(c.raster.data.iter().filter(|v| **v == 1.0).count(), 303);
    // 升の真ん中が (0, 0) の升に 1
    let [x0, _, y0, _] = c.raster.rect;
    let cell = |x: i64, y: i64| ((y as f64 - y0) as usize) * c.raster.w + (x as f64 - x0) as usize;
    for n in 1..=2000usize {
        let [x, y] = spiral(n - 1);
        assert_eq!((c.texts[cell(x, y)].as_str(), c.raster.data[cell(x, y)] == 1.0), (n.to_string().as_str(), prime(n as i64)));
    }
}

#[test]
fn points_on_a_whirl_a_circle_and_a_triangle() {
    let sheet = Sheet::new(&["{table}(mod(n,3),30,w)"]).param("w", 6.0);
    // 円周 6 等分: 値ごとに層が分かれ、余りの同じ番号は同じ向き
    let s = sheet.clone().set("layout", "circle").scene(0);
    assert_eq!(s.points.iter().map(|l| (l.name.as_str(), l.len())).collect::<Vec<_>>(), [("0", 10), ("1", 10), ("2", 10)]);
    for (r, l) in s.points.iter().enumerate() {
        for (k, p) in points(l).iter().enumerate() {
            let n = if r == 0 { 3 * k + 3 } else { 3 * k + r } as f64;
            let (radius, angle) = (1.0 + n / 6.0, std::f64::consts::TAU * n / 6.0);
            assert!((p[0] - radius * angle.cos()).abs() < 1e-9 && (p[1] - radius * angle.sin()).abs() < 1e-9);
        }
    }
    assert_eq!(s.points[1].tags[1], "n = 4: 1");
    // 黄金角の渦: 点は重ならない（となりとの間が 0.8 より広い）
    let s = Sheet::new(&["{table}(n/7,300)"]).set("layout", "golden").scene(0);
    let p = points(&s.points[0]);
    assert_eq!((p.len(), s.points[0].values.len()), (300, 300));
    let near = p.iter().enumerate().flat_map(|(i, a)| p[..i].iter().map(move |b| (a[0] - b[0]).hypot(a[1] - b[1]))).fold(f64::MAX, f64::min);
    assert!(near > 0.8, "{near}");
    // 三角: r 段目に r 個（4 は 3 段目の左）
    let s = Sheet::new(&["{table}(n/7,10)"]).set("layout", "triangle").scene(0);
    assert_eq!(s.fills[0].len(), 60);
    let middle = |k: usize| {
        let t = &points(&s.fills[0])[6 * k..6 * k + 6];
        [(t[0][0] + t[2][0]) / 2.0, (t[0][1] + t[2][1]) / 2.0]
    };
    for (k, want) in [(0, [0.0, 0.0]), (1, [-0.5, -1.0]), (2, [0.5, -1.0]), (3, [-1.0, -2.0]), (9, [1.5, -3.0])] {
        let m = middle(k);
        assert!((m[0] - want[0]).abs() < 1e-9 && (m[1] - want[1]).abs() < 1e-9, "{k}: {m:?}");
    }
}

#[test]
fn sequences_are_lined_up() {
    // 漸化式の数列（番号を入れてから展開する）: フィボナッチ数を 3 で割った余りは周期 8
    let sheet = Sheet::new(&["{table}(F,24)", "F_(n+2)=F_(n+1)+F_(n)", "{table}(mod (F_(n),3),24)"]).param("F1", 1.0).param("F2", 1.0);
    let c = sheet.clone().set("write", "value").scene(0).cells.unwrap();
    let (mut a, mut b) = (1u64, 1u64);
    let mut fib = Vec::new();
    for _ in 0..24 {
        fib.push(a);
        (a, b) = (b, a + b);
    }
    // 幅 10 の 1 段目は、下から 3 段目
    assert_eq!(c.texts[20..30], fib[..10].iter().map(u64::to_string).collect::<Vec<_>>());
    let c = sheet.scene(2).cells.unwrap();
    for (k, f) in fib.iter().enumerate() {
        assert_eq!(value(&c, k / 10, k % 10), (f % 3) as f64, "{k}");
    }
    // 式の数列
    let c = Sheet::new(&["{table}(a,12)", "a_(n)=n^2"]).set("write", "value").scene(0).cells.unwrap();
    assert_eq!(&c.texts[10..13], ["1", "4", "9"]);
    // 初項の無い漸化式は、足りないものを言う
    assert!(Sheet::new(&["{table}(F,24)", "F_(n+2)=F_(n+1)+F_(n)"]).error(0).contains("初項 F_1"));
}

// ---- 番号つきの集合 ----

/// 段ごとの帯の [左, 右]（段 1 から）
fn bands(s: &Scene, n: usize) -> Vec<Vec<[f64; 2]>> {
    let mut out = vec![Vec::new(); n];
    for q in points(&s.fills[0]).chunks(6) {
        out[(-(q[0][1] + q[2][1]) / 2.0).round() as usize - 1].push([q[0][0], q[1][0]]);
    }
    out
}

#[test]
fn numbered_sets_are_stacked() {
    let sheet = Sheet::new(&["C_(n)= ⦃x∣mod (x,n)<((1)/(2))⦄", "{table} (C,5)"]);
    let l = sheet.read(0).unwrap();
    assert_eq!((l.def.as_deref(), l.kind.as_str()), (Some("C"), "C の定義（番号つきの集合）"));
    // 段ごとの手計算: [-10, 10] の中で、帯は n の倍数 a から a + ½ まで。a = 10 は端の 1 点だけなので帯にならない
    // n = 1: −10..9 の 20 本、2: −10, −8, …, 8 の 10 本、3: −9, …, 9 の 7 本、4: −8, …, 8 の 5 本、5: −10, −5, 0, 5 の 4 本
    let b = bands(&sheet.scene(1), 5);
    assert_eq!(b.iter().map(Vec::len).collect::<Vec<_>>(), [20, 10, 7, 5, 4]);
    for (k, row) in b.iter().enumerate() {
        let n = k as i64 + 1;
        let want: Vec<[f64; 2]> = (-10..10).filter(|a| a % n == 0).map(|a| [a as f64, a as f64 + 0.5]).collect();
        for (got, want) in row.iter().zip(&want) {
            assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9, "{n}: {got:?} {want:?}");
        }
    }
    assert_eq!(sheet.read(1).unwrap().used, ["C"]);
    // 番号を 0 から: 0 で割った余りは値が無いので、0 段目は空
    assert!(sheet.clone().set("zero", true).kind(1).contains("（帯 42 本）"));
}

#[test]
fn numbered_sets_of_many_shapes() {
    let stack = |line: &str, n: usize| Sheet::new(&[line, &format!("{{table}}(C,{n})")]).param("a", 2.0).scene(1);
    // 区間の列 [0, 1/n] と、和集合
    for (k, b) in bands(&stack("C_(n)=[0,((1)/(n))]", 4), 4).iter().enumerate() {
        assert!(b.len() == 1 && b[0][0] == 0.0 && (b[0][1] - 1.0 / (k as f64 + 1.0)).abs() < 1e-14, "{b:?}");
    }
    let b = bands(&stack("C_(n)=(-n,-1/n)∪(1/n,n)", 3), 3);
    assert!(b[0].is_empty() && b[1].len() == 2 && (b[2][1][0] - 1.0 / 3.0).abs() < 1e-9 && (b[2][1][1] - 3.0).abs() < 1e-9, "{b:?}");
    // 段階的に削る: 1 桁目から n 桁目までのどこかの 3 進の数字が 1 の所を抜くと、n 段目は 2ⁿ 本・長さの和は (2/3)ⁿ
    let s = stack("C_(n)= ⦃x∣0<=x<=1, @sum(k,1,n) @indicator(@cases(1,mod(floor(3^(k)x),3)=1;0))=0⦄", 5);
    for (k, row) in bands(&s, 5).iter().enumerate() {
        assert_eq!(row.len(), 1 << (k + 1), "{} 段目", k + 1);
        let total: f64 = row.iter().map(|b| b[1] - b[0]).sum();
        assert!((total - (2.0f64 / 3.0).powi(k as i32 + 1)).abs() < 1e-9);
    }
    // 離れた点: 有限集合・倍数（跳びの所でだけ 0 になる）・接するだけの等式
    let count = |s: &Scene, n: usize| (1..=n).map(|k| points(&s.points[0]).iter().filter(|p| p[1] == -(k as f64)).count()).collect::<Vec<_>>();
    assert_eq!(count(&stack("C_(n)=⦃1,1/n⦄", 4), 4), [1, 2, 2, 2]);
    // [-10, 10] の中の n の倍数: 2⌊10/n⌋ + 1 個
    for line in ["C_(n)= ⦃x∣(x∈ℤ)∧(mod (x,n)=0)⦄", "C_(n)= ⦃x∣mod (x,n)=0⦄"] {
        assert_eq!(count(&stack(line, 7), 7), [21, 11, 7, 5, 5, 3, 3], "{line}");
    }
    assert_eq!(count(&stack("C_(n)= ⦃x∣(x-n)^2=0⦄", 3), 3), [1, 1, 1]);
    // ほかの文字の点・スライダー
    let s = stack("C_(n)=⦃t∣abs(t)<a/n⦄", 2);
    assert_eq!(bands(&s, 2), [vec![[-2.0, 2.0]], vec![[-1.0, 1.0]]]);
}

// ---- ▶・色・升の絵の部品 ----

#[test]
fn rows_and_columns_appear_in_order() {
    let sheet = Sheet::new(&["{table}(10i+j,3,4)"]);
    assert!(sheet.scene(0).frames.is_none());
    for (key, name, count) in [("rows", "i", 3), ("cols", "j", 4)] {
        let s = sheet.clone().set("play", key).scene(0);
        let f = s.frames.as_ref().unwrap();
        assert_eq!((f.name.as_str(), f.times.len(), f.at), (name, count, count - 1));
        let data = &f.tracks[0].data;
        for k in 0..count {
            for i in 0..3 {
                for j in 0..4 {
                    let shown = !data[k * 12 + (2 - i) * 4 + j].is_nan();
                    assert_eq!(shown, if key == "rows" { i <= k } else { j <= k });
                }
            }
        }
        // 最後のコマは、升に入れた絵と同じ
        let last: Vec<f32> = data[(count - 1) * 12..].iter().map(|v| *v as f32).collect();
        assert_eq!(last, s.cells.unwrap().raster.data);
    }
    // 1 から N までは番号の順
    let s = Sheet::new(&["{table}(n,9)"]).set("play", "rows").set("layout", "spiral").scene(0);
    assert_eq!(s.frames.unwrap().tracks[0].data.iter().filter(|v| !v.is_nan()).count(), 45);
    let s = Sheet::new(&["{table}(mod(n,2),9)"]).set("play", "rows").set("layout", "golden").scene(0);
    let f = s.frames.unwrap();
    assert_eq!((f.tracks[0].target, f.tracks[0].part), (Target::Points(0), Part::Shown));
    assert_eq!(f.tracks[1].data.iter().skip(1).step_by(2).copied().collect::<Vec<_>>(), [1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 5.0]);
}

#[test]
fn colours() {
    let kind = |color: &str| Sheet::new(&["{table}(i j,5,5)"]).set("color", color).scene(0).cells.unwrap().raster;
    // 積の値は 14 種類なので、自動では大きさの色
    assert_eq!(kind("auto").kind, RasterKind::Value);
    assert_eq!(kind("class").labels.len(), 14);
    let log = kind("log");
    assert_eq!((log.kind, (log.data[4] - 26f32.log10()).abs() < 1e-6), (RasterKind::Value, true));
    let c = Sheet::new(&["{table}(mod(i,3),5,5)"]).set("color", "value").scene(0).cells.unwrap();
    assert_eq!((c.raster.kind, c.raster.labels.len()), (RasterKind::Value, 0));
    let c = Sheet::new(&["{table}(i j,5,5)"]).set("numbers", false).scene(0).cells.unwrap();
    assert!(!c.numbers && c.texts.is_empty());
}

#[test]
fn the_board_parts_work_without_a_formula() {
    // 格子の漸化式（FV22）の使い方: 1 点から始めて、両どなりの和の偶奇を 4 段（輪につなぐ 8 升）
    let mut state = vec![0.0; 8];
    state[4] = 1.0;
    let mut all = state.clone();
    for _ in 0..3 {
        state = (0..8).map(|i| (state[(i + 7) % 8] + state[(i + 1) % 8]) % 2.0).collect();
        all.extend(&state);
    }
    let paint = Paint::new(all.iter().copied(), Color::Auto);
    let place = Place::plane([-4, 0], 8, 1);
    let mut s = Scene::new("段");
    s.cells = Some(board(&all[..8], &place, &paint, Vec::new(), true));
    s.frames = Some(steps("n", vec![0.0, 1.0, 2.0, 3.0], 0, &all, &paint, Vec::new()));
    s.check().unwrap();
    assert_eq!(s.cells.as_ref().unwrap().raster.rect, [-4.5, 3.5, -0.5, 0.5]);
    assert_eq!(s.frames.as_ref().unwrap().tracks[0].data[24..], [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    // 段を縦に積んだ 1 枚（横 i・縦 n）と、下から順に見せる ▶
    let cells = board(&all, &Place::plane([-4, 0], 8, 4), &paint, Vec::new(), false);
    let order: Vec<usize> = (0..32).map(|k| k / 8).collect();
    s.frames = Some(reveal(&cells, &order, 4, 0, "n"));
    s.cells = Some(cells);
    s.check().unwrap();
    assert_eq!(s.frames.unwrap().texts[2], "n = 2 まで");
}

// ---- 誤りの文 ----

#[test]
fn mistakes_say_how_to_fix_them() {
    let c = "c(i,j)=ij";
    for (rows, want) in [
        (vec!["{table}()"], "table(c, m, n)"),
        (vec!["{table}(c,3)", c], "行の数と列の数を書いてください"),
        (vec!["{table}(c)", c], "形で書いてください"),
        (vec!["{table}(c,0,3)", c], "1 以上の整数"),
        (vec!["{table}(c,3,k)", c], "数とスライダーだけ"),
        (vec!["{table}(q,3,3)"], "q という番号の関数がありません"),
        (vec!["{table}(q)"], "q という行列・関係がありません"),
        (vec!["{table}(phi,30)"], "totient"),
        (vec!["{table}(c,3,3)", "c(i,j)=(i,j)"], "数 1 つに"),
        (vec!["{table}(c,3,3)", "c(x,y,z)=x"], "引数が 3 個"),
        (vec!["{table}(c,3,3)", "c(i,j)=sqrt(-i-j)"], "どのマスにも実数の値がありません"),
        (vec!["{table}(c,3,3)", "c(i,j)=i j+b"], "'b'"),
        (vec!["{table}(i j=3,3,3)"], "番号の式にしてください"),
        (vec!["{table}(5,30)"], "番号の文字がありません"),
        (vec!["{table}(n+m,30)"], "番号の文字は 1 つ"),
        (vec!["{table}(A,3,3)", "A=⟦1,2;3,4⟧"], "2 行 2 列なので、table(A)"),
        (vec!["{table}(S)", "S=⦃(x,y)∣x^2+y^2<=9⦄"], "table(S, m, n)"),
        (vec!["{table}(C)", "C_(n)=⦃x∣x>n⦄"], "table(C, 段の数)"),
        (vec!["{table}(C,3)", "C_(n)=⦃(x,y)∣x>n⦄"], "数の集合"),
        (vec!["C_(n)=⦃(x,y)∣x>n⦄"], "数の集合"),
        (vec!["C_(n)=⦃x∣x^2+⦄"], "右辺が読めません"),
        (vec!["C_(n)=⦃x∣x<m⦄"], "'m'"),
        (vec!["⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^2+y^2=m)⦄"], "'m'"),
        (vec!["y=C_(3)", "C_(n)=⦃1,n⦄"], "番号つきの集合"),
    ] {
        let e = Sheet::new(&rows).error(0);
        assert!(e.contains(want), "{rows:?}: {e}");
    }
    // 利用者の table が勝つ・絵の要らない頼みは種類の文だけ
    assert_eq!(Sheet::new(&["y={table}(x)", "{table}(x)=x^2"]).graph(0, &[3.0]), [9.0]);
}

/// 1 万個で 0.3 秒以内（文書 25 の FV5）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn ten_thousand_cells_are_fast() {
    for (row, limit) in [
        ("{table}( isprime ,10000)", 300.0),
        ("{table}(mod(i j,7),100,100)", 300.0),
        ("{table}(mod(nCr(i,j),2),100,100)", 300.0),
        ("{table}(nCr(i,j),100,100)", 300.0),
        ("{table}(mod(i^2+j^2,5),1000,1000)", 3000.0),
        ("⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(gcd (x,y)=1)⦄", 300.0),
    ] {
        timing::forget_all();
        let mut sheet = Sheet::new(&[row]);
        sheet.view = [-50.0, 50.0, -50.0, 50.0, -10.0, 10.0];
        let t = std::time::Instant::now();
        sheet.scene(0);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("{row}: {ms:.1} ms");
        assert!(ms < limit, "{row}: {ms} ms");
    }
}
