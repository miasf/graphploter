use super::*;
use crate::multilinear::Rat;

/// 番号の字の並び `ij,jk,kl` と、外に出る番号 `il` から
fn net(text: &str, open: &str, sizes: &[(char, u128)]) -> Net<u128> {
    let id = |c: char| sizes.iter().position(|s| s.0 == c).unwrap();
    Net { axes: text.split(',').map(|t| t.chars().map(id).collect()).collect(), sizes: sizes.iter().map(|s| s.1).collect(), open: open.chars().map(id).collect() }
}

fn chain(dims: &[u128]) -> Net<u128> {
    let n = dims.len() - 1;
    Net { axes: (0..n).map(|k| vec![k, k + 1]).collect(), sizes: dims.to_vec(), open: vec![0, n] }
}

fn left() -> Tree {
    Tree::from_left(3).unwrap()
}

fn right() -> Tree {
    Tree::join(Tree::Leaf(0), Tree::join(Tree::Leaf(1), Tree::Leaf(2)))
}

/// 決まった並びの、小さい整数
fn numbers(seed: &mut u64, n: usize) -> Vec<Rat> {
    (0..n)
        .map(|_| {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            Rat::int((*seed >> 33) as i128 % 7 - 3)
        })
        .collect()
}

fn ring() -> Ring<'static, Rat> {
    Ring { zero: Rat::ZERO, add: &|a, b| a.add(*b).unwrap(), mul: &|a, b| a.mul(*b).unwrap() }
}

#[test]
fn a_chain_of_three_by_hand() {
    // A は 50×3、B は 3×80、C は 80×2
    let n = chain(&[50, 3, 80, 2]);
    let l = n.plan(&left());
    assert_eq!(l.products, 50 * 3 * 80 + 50 * 80 * 2);
    assert_eq!(l.products, 20000);
    assert_eq!(l.largest, Some(4000));
    // A 150 + B 240 + C 160 を持ったまま AB 4000 を作る → 4550。次は AB 4000 + C 160 + 答え 100
    assert_eq!(l.held, 4550);
    assert_eq!(l.steps.iter().map(|s| s.held).collect::<Vec<_>>(), [4550, 4260]);
    let r = n.plan(&right());
    assert_eq!(r.products, 3 * 80 * 2 + 50 * 3 * 2);
    assert_eq!(r.products, 780);
    assert_eq!(r.largest, Some(6));
    assert_eq!(r.held, 150 + 240 + 160 + 6);
    assert_eq!(n.best(None), Some(right()));
    assert_eq!(n.best_brackets(), Some(right()));
}

#[test]
fn fewest_products_and_smallest_middle_can_differ() {
    // (AB)C は 30 + 30 = 60 回で途中 10 個、A(BC) は 90 + 9 = 99 回で途中 9 個
    let n = chain(&[1, 3, 10, 3]);
    assert_eq!(n.plan(&left()).products, 60);
    assert_eq!(n.plan(&right()).products, 99);
    assert_eq!(n.best(None), Some(left()));
    assert_eq!(n.narrowest(), Some(9));
    assert_eq!(n.best(Some(&9)), Some(right()));
    assert_eq!(n.best(Some(&8)), None);
}

#[test]
fn the_ring_ends_with_a_trace() {
    // tr(ABC): i 2、j 3、k 5
    let n = net("ij,jk,ki", "", &[('i', 2), ('j', 3), ('k', 5)]);
    let p = n.plan(&left());
    assert_eq!(p.steps[0].result, [0, 2]);
    assert_eq!(p.steps[1].closed, [0, 2]);
    assert!(p.steps[1].result.is_empty());
    assert_eq!((p.products, p.steps[1].size), (30 + 10, 1));
}

#[test]
fn a_letter_shared_by_three_is_summed_last() {
    // Σ_j A_ij B_jk C_jl: 1 手目では j を足せない
    let n = net("ij,jk,jl", "ikl", &[('i', 2), ('j', 3), ('k', 5), ('l', 7)]);
    let p = n.plan(&left());
    assert!(p.steps[0].closed.is_empty());
    assert_eq!(p.steps[0].size, 2 * 3 * 5);
    assert_eq!(p.steps[1].closed, [1]);
    assert_eq!(p.products, 30 + 2 * 3 * 5 * 7);
}

#[test]
fn letters_of_one_tensor_cost_no_products() {
    // Σ_{i,j,k} A_ij B_k: 2 つの数を 1 回掛ける
    let n = net("ij,k", "", &[('i', 4), ('j', 6), ('k', 9)]);
    assert_eq!(n.plan(&Tree::from_left(2).unwrap()).products, 1);
    // Σ_i A_ii B_ij: 対角を取ってから
    let n = net("ii,ij", "j", &[('i', 4), ('j', 6)]);
    assert_eq!(n.plan(&Tree::from_left(2).unwrap()).products, 24);
}

/// 全部の順を並べた最小と、動的計画法の最小が同じ
#[test]
fn the_exact_search_agrees_with_every_order() {
    let nets = [
        chain(&[7, 2, 9, 3, 5, 4]),
        chain(&[1, 30, 2, 40, 3, 1]),
        net("ab,bc,cd,de,ea", "", &[('a', 2), ('b', 7), ('c', 3), ('d', 5), ('e', 4)]),
        net("ap,abq,bcr,cds,dt", "pqrst", &[('a', 3), ('b', 4), ('c', 2), ('d', 6), ('p', 2), ('q', 2), ('r', 2), ('s', 2), ('t', 2)]),
        net("ab,ac,bde,cdf,eg,fg", "", &[('a', 3), ('b', 2), ('c', 4), ('d', 5), ('e', 2), ('f', 3), ('g', 6)]),
        // 3 つ以上が共有する番号・外に出る共有の番号・つながっていない組
        net("ij,jk,jl,jm", "ik", &[('i', 2), ('j', 9), ('k', 3), ('l', 4), ('m', 5)]),
        net("ij,ij,i,kl,l", "ik", &[('i', 5), ('j', 3), ('k', 2), ('l', 8)]),
        // 外積を先にするほうが少ない
        net("a,b,abc", "c", &[('a', 2), ('b', 2), ('c', 100)]),
    ];
    for n in &nets {
        let count = n.axes.len();
        let plans: Vec<Plan<u128>> = trees(count, false).iter().map(|t| n.plan(t)).collect();
        assert_eq!(plans.len() as u128, count_trees(count, false).unwrap());
        let least = plans.iter().map(|p| (p.products, p.largest)).min().unwrap();
        let found = n.plan(&n.best(None).unwrap());
        assert_eq!((found.products, found.largest), least, "{n:?}");
        let narrow = plans.iter().map(|p| p.largest).min().unwrap();
        assert_eq!(n.narrowest(), narrow);
        let within = plans.iter().filter(|p| p.largest <= narrow).map(|p| p.products).min().unwrap();
        assert_eq!(n.plan(&n.best(narrow.as_ref()).unwrap()).products, within);
        let brackets = trees(count, true);
        assert_eq!(brackets.len() as u128, count_trees(count, true).unwrap());
        assert_eq!(n.plan(&n.best_brackets().unwrap()).products, brackets.iter().map(|t| n.plan(t).products).min().unwrap());
        // 枝の順だけを変えても、掛け算は同じで、持つ数は増えない
        for t in trees(count, false) {
            let (a, b) = (n.plan(&t), n.plan(&n.eased(&t)));
            assert_eq!((a.products, a.largest), (b.products, b.largest));
            assert!(b.held <= a.held);
        }
        assert!(n.plan(&n.greedy().unwrap()).products >= least.0);
    }
}

#[test]
fn the_outer_product_first_can_win() {
    // u_a v_b T_abc: uv を先に 4 回 + 400 回。u と T が先なら 400 + 200 回
    let n = net("a,b,abc", "c", &[('a', 2), ('b', 2), ('c', 100)]);
    assert_eq!(n.best(None), Some(left()));
    assert_eq!(n.plan(&left()).products, 404);
}

#[test]
fn fourteen_tensors_are_searched_exactly() {
    // 14 個の行列の積: 括弧の付け方だけの最小と同じ（外積は、大きさが 2 以上なら得をしない）
    let n = chain(&[9, 4, 17, 6, 22, 3, 8, 13, 5, 30, 7, 2, 19, 11, 10]);
    let whole = n.plan(&n.best(None).unwrap()).products;
    assert_eq!(whole, n.plan(&n.best_brackets().unwrap()).products);
    let long = chain(&[2; 40]);
    assert!(long.best(None).is_none() && long.greedy().is_some());
    assert_eq!(long.plan(&long.best_brackets().unwrap()).products, 38 * 8);
}

#[test]
fn every_order_gives_the_same_value() {
    let mut seed = 5;
    for n in [
        chain(&[2, 3, 2, 4, 2]),
        net("ij,jk,ki", "", &[('i', 2), ('j', 3), ('k', 4)]),
        net("ij,jk,jl", "lik", &[('i', 2), ('j', 3), ('k', 2), ('l', 2)]),
        net("ap,abq,bcr,cs", "pqrs", &[('a', 2), ('b', 3), ('c', 2), ('p', 2), ('q', 2), ('r', 2), ('s', 2)]),
        net("ii,ij,jm,k", "ki", &[('i', 3), ('j', 2), ('m', 2), ('k', 2)]),
        // 2×2 の格子の環
        net("ab,bc,cd,da", "", &[('a', 2), ('b', 3), ('c', 2), ('d', 3)]),
    ] {
        let data: Vec<Vec<Rat>> = n.axes.iter().map(|a| numbers(&mut seed, a.iter().map(|i| n.sizes[*i] as usize).product())).collect();
        let want = n.direct(&data, &ring()).unwrap();
        for t in trees(n.axes.len(), false) {
            assert_eq!(n.value(&t, &data, &ring()).unwrap(), want);
        }
    }
}

#[test]
fn a_matrix_and_its_inverse_between_neighbours_change_nothing() {
    // 3 つの鎖（左の番号・出る番号・右の番号）。真ん中の結びに R = (2 1; 1 1) と逆行列
    let n = net("pa,aqb,br", "pqr", &[('p', 2), ('a', 2), ('q', 3), ('b', 2), ('r', 2)]);
    let mut seed = 11;
    let data = [numbers(&mut seed, 4), numbers(&mut seed, 12), numbers(&mut seed, 4)];
    let int = |v: &[i128]| v.iter().map(|x| Rat::int(*x)).collect::<Vec<_>>();
    let (r, turned_inverse) = (int(&[2, 1, 1, 1]), int(&[1, -1, -1, 2]));
    let want = n.direct(&data, &ring()).unwrap();
    let left = along(&[2, 2], &data[0], 1, &r, 2, &ring()).unwrap();
    let middle = along(&[2, 3, 2], &data[1], 0, &turned_inverse, 2, &ring()).unwrap();
    let changed = [left.clone(), middle, data[2].clone()];
    assert_ne!(changed[0], data[0]);
    assert_eq!(n.direct(&changed, &ring()).unwrap(), want);
    // 片方だけなら変わる
    assert_ne!(n.direct(&[left, data[1].clone(), data[2].clone()], &ring()).unwrap(), want);
}

#[test]
fn big_sizes_are_noticed() {
    assert!(fits(&[50, 3, 80, 2], &[vec![0, 1], vec![1, 2], vec![2, 3]]));
    assert!(!fits(&[1 << 60, 1 << 60, 1 << 60], &[vec![0, 1], vec![1, 2]]));
    assert!(!fits(&[1 << 45], &[vec![0, 0, 0]]));
}

#[test]
fn spots_keep_the_shape() {
    let far = |p: &[[f64; 2]], a: usize, b: usize| (p[a][0] - p[b][0]).hypot(p[a][1] - p[b][1]);
    // 道は横にまっすぐ
    assert_eq!(spots(3, &[(0, 1), (1, 2)]), [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    // 環は、辺の長さがそろう
    let p = spots(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
    let first = far(&p, 0, 1);
    assert!((0..6).all(|k| (far(&p, k, (k + 1) % 6) - first).abs() < 1e-3));
    // 3×3 の格子: 辺は横か縦で、つながった点がいちばん近い
    let mut edges = Vec::new();
    for r in 0..3 {
        for c in 0..3 {
            if c < 2 {
                edges.push((3 * r + c, 3 * r + c + 1));
            }
            if r < 2 {
                edges.push((3 * r + c, 3 * r + c + 3));
            }
        }
    }
    let p = spots(9, &edges);
    for (a, b) in &edges {
        let (dx, dy) = ((p[*a][0] - p[*b][0]).abs(), (p[*a][1] - p[*b][1]).abs());
        assert!(dx.min(dy) < 0.25 * dx.max(dy), "{a} {b} {dx} {dy}");
    }
    // どの 2 点も重ならない（つながっていない組も）
    for (n, edges) in [(5, vec![(0, 1), (0, 2), (0, 3), (0, 4)]), (4, vec![(0, 1), (2, 3)]), (3, vec![]), (7, vec![(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)])] {
        let p = spots(n, &edges);
        assert!((0..n).all(|a| (0..a).all(|b| far(&p, a, b) > 0.5)), "{p:?}");
    }
}
