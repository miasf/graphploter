//! 図形の不変量: ホモロジー群・基本群・高次のホモトピー群・オイラー標数と、同相・ホモトピー同値かの答え。
//!
//! どれも作り方の木から、決まった公式（キュネット・約ホモロジーの和・懸垂の同型・ファン・カンペン・被覆）だけで計算する。
//! 真は同じ形に書き直せたとき、偽は不変量が違うときだけ。どちらでもなければ None で、分かったことを理由に書く

use super::groups::{cokernel, diagonal, presented, same, Ab, Word, G};
use super::space::Space::{self, *};
use dashu::integer::IBig as Int;

fn z(n: usize) -> Ab {
    Ab::free(n)
}

fn at(h: &[Ab], k: usize) -> Ab {
    h.get(k).cloned().unwrap_or_default()
}

/// 0 次を 1 つ減らした、約ホモロジー
fn reduce(mut h: Vec<Ab>) -> Vec<Ab> {
    h[0].free -= 1;
    h
}

/// 約ホモロジーから
fn restore(mut h: Vec<Ab>) -> Vec<Ab> {
    if h.is_empty() {
        h.push(Ab::default());
    }
    h[0].free += 1;
    h
}

fn trimmed(mut h: Vec<Ab>) -> Vec<Ab> {
    while h.len() > 1 && h.last().is_some_and(Ab::zero) {
        h.pop();
    }
    h
}

fn single(n: usize, a: Ab) -> Vec<Ab> {
    let mut h = vec![Ab::default(); n + 1];
    h[0] = z(1);
    h[n] = h[n].sum(&a);
    h
}

fn relations(w: &Word, n: usize) -> Vec<Int> {
    let mut r = vec![0i64; n];
    w.iter().for_each(|(g, s)| r[*g] += i64::from(*s));
    r.into_iter().map(Int::from).collect()
}

/// 整数係数のホモロジー群 $H_0,H_1,\dots$
pub(crate) fn homology(s: &Space) -> Option<Vec<Ab>> {
    let two = || Ab::cyclic(Int::from(2));
    Some(trimmed(match s {
        Points(k) => vec![z(*k)],
        Ball(_) | Open(_) | Half => vec![z(1)],
        Sphere(n) => single(*n, z(1)),
        Proj(n) => (0..=*n).map(|k| if k == 0 || k == *n && n % 2 == 1 { z(1) } else if k % 2 == 1 { two() } else { Ab::default() }).collect(),
        CProj(n) => (0..=2 * n).map(|k| z(1 - k % 2)).collect(),
        Lens(p, _) => vec![z(1), Ab::cyclic(Int::from(*p)), Ab::default(), z(1)],
        Surface(true, g, 0) => vec![z(1), z(2 * g), z(1)],
        Surface(false, k, 0) => vec![z(1), z(k - 1).sum(&two())],
        Surface(o, g, b) => vec![z(1), z(if *o { 2 * g } else { *g } + b - 1)],
        Minus(x, k) => {
            let n = x.traits().closed_manifold()?;
            let mut h = homology(x)?;
            if n == 2 {
                // 1 点を除くと、2 次の胞体が無くなる
                let chi = euler(x)?;
                return Some(vec![z(1), z(usize::try_from(1 - chi + *k as i64).ok()?)]);
            }
            // 向き付けできる n 次元の閉じた多様体（n ≥ 3）: H_n が消え、H_{n−1} に ℤ^{k−1} が足される
            if n < 3 || at(&h, n) != z(1) {
                return None;
            }
            h[n] = Ab::default();
            h[n - 1] = h[n - 1].sum(&z(k - 1));
            h
        }
        Product(v) => {
            let mut h = vec![z(1)];
            for s in v {
                let o = homology(s)?;
                let mut next = vec![Ab::default(); h.len() + o.len() + 1];
                for (i, a) in h.iter().enumerate() {
                    for (j, b) in o.iter().enumerate() {
                        next[i + j] = next[i + j].sum(&a.tensor(b));
                        next[i + j + 1] = next[i + j + 1].sum(&a.tor(b));
                    }
                }
                h = trimmed(next);
            }
            h
        }
        Wedge(v) => {
            let mut h: Vec<Ab> = Vec::new();
            for s in v {
                let o = reduce(homology(s)?);
                h.resize(h.len().max(o.len()), Ab::default());
                o.iter().enumerate().for_each(|(k, a)| h[k] = h[k].sum(a));
            }
            restore(h)
        }
        Disjoint(v) => {
            let mut h: Vec<Ab> = Vec::new();
            for s in v {
                let o = homology(s)?;
                h.resize(h.len().max(o.len()), Ab::default());
                o.iter().enumerate().for_each(|(k, a)| h[k] = h[k].sum(a));
            }
            h
        }
        Joined(v) => {
            let n = v[0].traits().closed_manifold()?;
            let mut h = vec![Ab::default(); n + 1];
            for s in v {
                let o = homology(s)?;
                if at(&o, n) != z(1) {
                    return None;
                }
                (1..n).for_each(|k| h[k] = h[k].sum(&at(&o, k)));
            }
            h[0] = z(1);
            h[n] = z(1);
            h
        }
        Suspension(x) => {
            let mut h = vec![Ab::default()];
            h.extend(reduce(homology(x)?));
            restore(h)
        }
        Cone(_) => vec![z(1)],
        Discs(k, words) => {
            let rows: Vec<Vec<Int>> = words.iter().map(|w| relations(w, *k)).collect();
            let rank = diagonal(rows.clone()).len();
            vec![z(1), cokernel(*k, rows), z(words.len() - rank)]
        }
        Like(_, x) => return homology(x),
    }))
}

pub(crate) fn euler(s: &Space) -> Option<i64> {
    match s {
        // H から求めると閉曲面の 1 点抜きと堂々巡りになるので、積と合わせて直に
        Product(v) => v.iter().try_fold(1, |a, s| Some(a * euler(s)?)),
        s => Some(homology(s)?.iter().enumerate().map(|(k, a)| if k % 2 == 0 { a.free as i64 } else { -(a.free as i64) }).sum()),
    }
}

/// 連結（弧状連結）な部分の個数
pub(crate) fn pieces(s: &Space) -> usize {
    match s {
        Points(k) => *k,
        Disjoint(v) => v.iter().map(pieces).sum(),
        Product(v) => v.iter().map(pieces).product(),
        Wedge(v) => v.iter().map(pieces).sum::<usize>() + 1 - v.len(),
        Like(_, x) => pieces(x),
        _ => 1,
    }
}

/// 基本群と、その理由。連結でなければ、基点の部分で変わるので答えない
pub(crate) fn fundamental(s: &Space) -> Result<G, String> {
    if pieces(s) != 1 {
        return Err(format!("{} は連結でないので、基本群は基点のある連結成分で変わります", s.text()));
    }
    let cyclic = |n: i64| G::Ab(Ab::cyclic(Int::from(n)));
    Ok(match s {
        Points(_) | Ball(_) | Open(_) | Half | CProj(_) | Cone(_) => G::trivial(),
        Sphere(1) => cyclic(0),
        Sphere(_) => G::trivial(),
        Proj(_) => cyclic(2),
        Lens(p, _) => cyclic(*p),
        Surface(o, g, 0) => G::surface(*o, *g),
        Surface(o, g, b) => G::free_group(if *o { 2 * g } else { *g } + b - 1),
        Minus(x, _) => match x.traits().closed_manifold() {
            Some(2) => G::free_group(at(&homology(s).ok_or("基本群を計算できません")?, 1).free),
            Some(n) if n >= 3 => fundamental(x)?,
            _ => return Err(format!("{} の基本群は、まだ計算できません", s.text())),
        },
        Product(v) => G::product(v.iter().map(fundamental).collect::<Result<_, _>>()?),
        Wedge(v) if v.iter().all(|s| pieces(s) == 1) => G::free_product(v.iter().map(fundamental).collect::<Result<_, _>>()?),
        Joined(v) => G::free_product(v.iter().map(fundamental).collect::<Result<_, _>>()?),
        Suspension(x) => G::free_group(pieces(x) - 1),
        Discs(k, words) => presented((0..*k).map(|k| char::from(b'a' + (k % 26) as u8).to_string()).collect(), words.clone()),
        Like(_, x) => fundamental(x)?,
        Wedge(_) | Disjoint(_) => return Err(format!("{} の基本群は、まだ計算できません", s.text())),
    })
}

/// $\pi_k(X)$（k ≥ 2）
pub(crate) fn higher(s: &Space, k: usize) -> Result<G, String> {
    let no = || format!("π_{k}({}) は、まだ計算できません", s.text());
    let cyclic = |n: i64| G::Ab(Ab::cyclic(Int::from(n)));
    match s {
        Points(_) | Ball(_) | Open(_) | Half | Cone(_) => return Ok(G::trivial()),
        Sphere(1) => return Ok(G::trivial()),
        Sphere(n) if k < *n => return Ok(G::trivial()),
        Sphere(n) if k == *n => return Ok(cyclic(0)),
        // ホップの写像と、その懸垂
        Sphere(2) if k == 3 => return Ok(cyclic(0)),
        Sphere(n) if k == n + 1 || k == n + 2 => return Ok(cyclic(2)),
        Sphere(_) => return Err(no()),
        // 2 重の被覆 Sⁿ → ℝPⁿ、S³ → L(p,q)、束 S¹ → S^{2n+1} → ℂPⁿ
        Proj(n) => return higher(&Sphere(*n), k),
        Lens(..) => return higher(&Sphere(3), k),
        CProj(_) if k == 2 => return Ok(cyclic(0)),
        CProj(n) => return higher(&Sphere(2 * n + 1), k),
        // 普遍被覆が平面か、グラフになるもの
        Surface(o, g, 0) if *g > 1 || *o && *g > 0 => return Ok(G::trivial()),
        Surface(_, _, b) if *b > 0 => return Ok(G::trivial()),
        Minus(x, _) if x.traits().closed_manifold() == Some(2) => return Ok(G::trivial()),
        Product(v) => return Ok(G::product(v.iter().map(|s| higher(s, k)).collect::<Result<_, _>>()?)),
        Wedge(v) if v.iter().all(|s| *s == Sphere(1)) => return Ok(G::trivial()),
        Like(_, x) => return higher(x, k),
        _ => {}
    }
    // フレヴィッチの定理: 単連結なら、0 でない一番低い次数で H と同じ
    if fundamental(s)?.is_trivial() {
        if let Some(h) = homology(s) {
            match (1..h.len()).find(|j| !h[*j].zero()) {
                None => return Ok(G::trivial()),
                Some(m) if k < m => return Ok(G::trivial()),
                Some(m) if k == m => return Ok(G::Ab(h[m].clone())),
                _ => {}
            }
        }
    }
    Err(no())
}

/// 係数
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Coef {
    Field(char),
    /// $\mathbb Z/n$（0 なら $\mathbb Z$）
    Mod(Int),
}

/// 係数を変えたホモロジー $H_k(X;R)$（`up` ならコホモロジー $H^k(X;R)$）。普遍係数定理
pub(crate) fn with(h: &[Ab], k: usize, coef: &Coef, up: bool) -> G {
    let below = if k == 0 { Ab::default() } else { at(h, k - 1) };
    match coef {
        Coef::Field(f) => G::Vect(*f, at(h, k).free),
        Coef::Mod(n) => {
            let r = Ab::cyclic(n.clone());
            G::Ab(if up { at(h, k).hom(&r).sum(&below.ext(&r)) } else { at(h, k).tensor(&r).sum(&below.tor(&r)) })
        }
    }
}

/// ホモトピー同値な形のうち、決めた 1 つ（1 点に縮む部分を落とし、できるものは球面の 1 点の和に）
pub(crate) fn shape(s: &Space) -> Space {
    let circles = |n: usize| Wedge(vec![Sphere(1); n]).settled();
    match s {
        Ball(_) | Open(_) | Half | Cone(_) => Points(1),
        Surface(o, g, b) if *b > 0 => circles(if *o { 2 * g } else { *g } + b - 1),
        Minus(x, k) => match (x.as_ref(), x.traits().closed_manifold()) {
            (Sphere(n), _) => Wedge(vec![Sphere(n - 1); k - 1]).settled(),
            (_, Some(2)) => homology(s).map_or_else(|| s.clone(), |h| circles(at(&h, 1).free)),
            _ => s.clone(),
        },
        Product(v) => Product(v.iter().map(shape).collect()).settled(),
        Wedge(v) => Wedge(v.iter().map(shape).collect()).settled(),
        Disjoint(v) => Disjoint(v.iter().map(shape).collect()).settled(),
        Suspension(x) => match shape(x) {
            Points(k) => circles(k - 1),
            // Σ(X ∨ Y) ≃ ΣX ∨ ΣY
            Wedge(v) => shape(&Wedge(v.into_iter().map(|s| Suspension(Box::new(s))).collect())),
            // Σ(Sᵐ × Sⁿ) ≃ S^{m+1} ∨ S^{n+1} ∨ S^{m+n+1}
            Product(v) if v.iter().all(|s| matches!(s, Sphere(_))) => {
                let mut dims = vec![0usize];
                for s in &v {
                    let Sphere(n) = s else { unreachable!() };
                    dims = dims.iter().flat_map(|d| [*d, d + n]).collect();
                }
                Wedge(dims.into_iter().filter(|d| *d > 0).map(|d| Sphere(d + 1)).collect()).settled()
            }
            x => Suspension(Box::new(x)).settled(),
        },
        Like(_, x) => shape(x),
        s => s.clone(),
    }
}

/// ホモロジーと基本群の違い
fn differ(a: &Space, b: &Space) -> Option<String> {
    if let (Some(x), Some(y)) = (homology(a), homology(b)) {
        if let Some(k) = (0..x.len().max(y.len())).find(|k| at(&x, *k) != at(&y, *k)) {
            if k == 0 {
                return Some(format!("連結成分の個数が {} と {} で違います", pieces(a), pieces(b)));
            }
            return Some(format!("H{} が {} と {} で違います", super::groups::lowered(k), G::Ab(at(&x, k)).text(), G::Ab(at(&y, k)).text()));
        }
    }
    if let (Ok(x), Ok(y)) = (fundamental(a), fundamental(b)) {
        if same(&x, &y).0 == Some(false) {
            return Some(format!("基本群が {} と {} で違います", x.text(), y.text()));
        }
    }
    None
}

/// 同相か
pub(crate) fn homeomorphic(a: &Space, b: &Space) -> (Option<bool>, String) {
    let (a, b) = (a.clone().settled(), b.clone().settled());
    if a == b && !a.loose() {
        return (Some(true), format!("どちらも {} と同相です", a.text()));
    }
    let (x, y) = (a.traits(), b.traits());
    if let (Some(p), Some(q)) = (x.compact, y.compact) {
        if p != q {
            return (Some(false), "片方だけがコンパクトです".into());
        }
    }
    if let (Some(p), Some(q)) = (x.manifold, y.manifold) {
        match (p, q) {
            (Some(m), Some(n)) if m != n => return (Some(false), format!("次元が {m} と {n} で違います（次元の不変性）")),
            (None, Some(_)) | (Some(_), None) => return (Some(false), "片方だけが多様体です（1 点でつないだ所のまわりは、ユークリッド空間と同じ形でない）".into()),
            _ => {}
        }
        if let (Some(_), Some(_), Some(p), Some(q)) = (p, q, x.edge, y.edge) {
            if p != q {
                return (Some(false), "片方だけに境界（端・縁）があります".into());
            }
        }
    }
    if let Some(why) = differ(&a, &b) {
        return (Some(false), why);
    }
    // 閉曲面・縁のあるコンパクトな曲面は、分類定理で決まる
    let surface = |s: &Space| matches!(s, Surface(..) | Sphere(2) | Proj(2) | Ball(2)) || matches!(s, Product(v) if matches!(v.as_slice(), [Sphere(1), Sphere(1)] | [Ball(1), Sphere(1)]));
    if surface(&a) && surface(&b) {
        return (Some(false), "コンパクトな曲面の分類（向き・種数・縁の本数）で、違う形です".into());
    }
    if let (Lens(..), Lens(..)) = (&a, &b) {
        return (Some(false), "L(p, q) と L(p, q′) が同相なのは、q′ ≡ ±q^{±1} (mod p) のときだけです".into());
    }
    (None, "コンパクト性・次元・ホモロジー・基本群では区別できず、同じ形に書き直すこともできません".into())
}

/// ホモトピー同値か
pub(crate) fn equivalent(a: &Space, b: &Space) -> (Option<bool>, String) {
    let (x, y) = (shape(a), shape(b));
    if x == y {
        return (Some(true), format!("どちらも {} とホモトピー同値です", x.text()));
    }
    if let Some(why) = differ(&x, &y) {
        return (Some(false), why);
    }
    if let (Lens(p, q), Lens(_, r)) = (&x, &y) {
        // q r ≡ ±n² (mod p)
        let square = (1..*p).any(|n| [(n * n) % p, (p - (n * n) % p) % p].contains(&((q * r) % p)));
        return (Some(square), format!("L(p, q) と L(p, q′) がホモトピー同値なのは、qq′ ≡ ±n² (mod p) となる n があるときだけです（p = {p}）"));
    }
    (None, "ホモロジーと基本群では区別できず、同じ形に縮めることもできません".into())
}

/// ホモロジー群の並びの説明
pub(crate) fn listed(h: &[Ab]) -> String {
    let list: Vec<String> = h.iter().enumerate().map(|(k, a)| format!("H{} ≅ {}", super::groups::lowered(k), G::Ab(a.clone()).text())).collect();
    format!("{}（ほかの次数は 0）", list.join("、"))
}
