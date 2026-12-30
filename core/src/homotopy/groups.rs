//! 基本群・ホモロジー群の計算: 有限生成アーベル群 [`Ab`] と、自由積・直積・曲面の群・表示 [`G`]。
//!
//! - 整数の行列は、行と列の基本変形で対角にする（[`diagonal`]）。因数分解はしない
//! - 同じ群かの答え [`same`] は 3 通り。真は標準の形が同じとき、偽はアーベル化・可換か・自由積の分け方（クロシュの定理）が違うときだけ。ほかは None

use dashu::base::{Abs, DivRem, Gcd};
use dashu::integer::IBig as Int;

pub(crate) type Mat = Vec<Vec<Int>>;

fn gcd(a: &Int, b: &Int) -> Int {
    if *a == Int::ZERO {
        return b.clone().abs();
    }
    if *b == Int::ZERO {
        return a.clone().abs();
    }
    Int::from(a.clone().abs().gcd(b.clone().abs()))
}

/// $\mathbb Z^r\oplus\mathbb Z/d_1\oplus\dots$（$1<d_1\mid d_2\mid\dots$。この形は群ごとに 1 通り）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Ab {
    pub free: usize,
    pub torsion: Vec<Int>,
}

impl Ab {
    pub fn free(n: usize) -> Ab {
        Ab { free: n, torsion: Vec::new() }
    }

    /// $\mathbb Z/n$（0 なら $\mathbb Z$）
    pub fn cyclic(n: Int) -> Ab {
        if n == Int::ZERO { Ab::free(1) } else { Ab::of(0, vec![n]) }
    }

    pub fn of(free: usize, orders: Vec<Int>) -> Ab {
        let mut t: Vec<Int> = orders.into_iter().map(|d| d.abs()).filter(|d| *d != Int::ONE).collect();
        let more = t.iter().filter(|d| **d == Int::ZERO).count();
        t.retain(|d| *d != Int::ZERO);
        for i in 0..t.len() {
            for j in i + 1..t.len() {
                let g = gcd(&t[i], &t[j]);
                t[j] = &t[i] * &t[j] / &g;
                t[i] = g;
            }
        }
        t.retain(|d| *d != Int::ONE);
        Ab { free: free + more, torsion: t }
    }

    pub fn zero(&self) -> bool {
        self.free == 0 && self.torsion.is_empty()
    }

    pub fn sum(&self, o: &Ab) -> Ab {
        Ab::of(self.free + o.free, self.torsion.iter().chain(&o.torsion).cloned().collect())
    }

    /// $A\otimes B$
    pub fn tensor(&self, o: &Ab) -> Ab {
        let mut t: Vec<Int> = Vec::new();
        for _ in 0..self.free {
            t.extend(o.torsion.iter().cloned());
        }
        for _ in 0..o.free {
            t.extend(self.torsion.iter().cloned());
        }
        t.extend(self.tor(o).torsion);
        Ab::of(self.free * o.free, t)
    }

    /// $\operatorname{Tor}(A,B)$（有限生成なら $\operatorname{Ext}(A,B)$ の、B が有限のときの値とも同じ形）
    pub fn tor(&self, o: &Ab) -> Ab {
        Ab::of(0, self.torsion.iter().flat_map(|a| o.torsion.iter().map(move |b| gcd(a, b))).collect())
    }

    /// $\operatorname{Hom}(A,B)$
    pub fn hom(&self, o: &Ab) -> Ab {
        let mut out = self.tor(o);
        for _ in 0..self.free {
            out = out.sum(o);
        }
        out
    }

    /// $\operatorname{Ext}(A,B)$
    pub fn ext(&self, o: &Ab) -> Ab {
        let mut out = self.tor(o);
        for _ in 0..o.free {
            out = out.sum(&Ab { free: 0, torsion: self.torsion.clone() });
        }
        out
    }
}

/// 整数の行列を対角にした、0 でない成分の並び（個数が階数）
pub(crate) fn diagonal(mut m: Mat) -> Vec<Int> {
    let mut out = Vec::new();
    loop {
        // 絶対値の一番小さい成分を軸に
        let best = m.iter().enumerate().flat_map(|(i, r)| r.iter().enumerate().map(move |(j, x)| (i, j, x))).filter(|x| *x.2 != Int::ZERO).min_by_key(|x| x.2.clone().abs());
        let Some((i, j, _)) = best else { return out };
        let p = m[i][j].clone();
        let mut clean = true;
        for r in 0..m.len() {
            if r != i && m[r][j] != Int::ZERO {
                let (q, rest) = m[r][j].clone().div_rem(p.clone());
                clean &= rest == Int::ZERO;
                for c in 0..m[r].len() {
                    let d = &q * &m[i][c];
                    m[r][c] -= d;
                }
            }
        }
        if !clean {
            continue;
        }
        for c in 0..m[i].len() {
            if c != j {
                let rest = &m[i][c] % &p;
                clean &= rest == Int::ZERO;
                // 軸の列は、軸の行のほかは 0 なので、列の変形は軸の行だけを変える
                m[i][c] = rest;
            }
        }
        if clean {
            out.push(p.abs());
            m.remove(i);
            m.iter_mut().for_each(|r| {
                r.remove(j);
            });
        }
    }
}

/// $\mathbb Z^n/\langle\text{行の全部}\rangle$
pub(crate) fn cokernel(n: usize, rows: Mat) -> Ab {
    let d = diagonal(rows);
    Ab::of(n - d.len(), d)
}

/// 生成元の番号と、+1・−1
pub(crate) type Word = Vec<(usize, i8)>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum G {
    Ab(Ab),
    /// 係数が体（ℚ・ℝ・ℂ）のベクトル空間
    Vect(char, usize),
    /// 種数 $g\ge2$ の向き付け可能な閉曲面・$k\ge2$ 個の射影平面の連結和の基本群
    Surface(bool, usize),
    /// 可換でない因子のある直積
    Prod(Vec<G>),
    /// 自由積（どれも自明でない 2 つ以上）
    Free(Vec<G>),
    /// 生成元と関係（ほかの形にできなかったもの）
    Pres(Vec<String>, Vec<Word>),
}

impl G {
    pub fn trivial() -> G {
        G::Ab(Ab::default())
    }

    pub fn is_trivial(&self) -> bool {
        matches!(self, G::Ab(a) if a.zero()) || matches!(self, G::Vect(_, 0))
    }

    pub fn free_group(n: usize) -> G {
        G::free_product(vec![G::Ab(Ab::free(1)); n])
    }

    pub fn free_product(list: Vec<G>) -> G {
        let mut out: Vec<G> = Vec::new();
        for g in list {
            match g {
                G::Free(v) => out.extend(v),
                g if g.is_trivial() => {}
                g => out.push(g),
            }
        }
        out.sort();
        match out.len() {
            0 => G::trivial(),
            1 => out.remove(0),
            _ => G::Free(out),
        }
    }

    pub fn product(list: Vec<G>) -> G {
        let (mut ab, mut out): (Ab, Vec<G>) = (Ab::default(), Vec::new());
        let mut stack = list;
        while let Some(g) = stack.pop() {
            match g {
                G::Prod(v) => stack.extend(v),
                G::Ab(a) => ab = ab.sum(&a),
                g => out.push(g),
            }
        }
        if !ab.zero() || out.is_empty() {
            out.push(G::Ab(ab));
        }
        out.sort();
        if out.len() == 1 { out.remove(0) } else { G::Prod(out) }
    }

    pub fn surface(orientable: bool, g: usize) -> G {
        match (orientable, g) {
            (_, 0) => G::trivial(),
            (true, 1) => G::Ab(Ab::free(2)),
            (false, 1) => G::Ab(Ab::cyclic(Int::from(2))),
            _ => G::Surface(orientable, g),
        }
    }

    /// 可換か（表示だけの群は分からない）
    pub fn abelian(&self) -> Option<bool> {
        match self {
            G::Ab(_) | G::Vect(..) => Some(true),
            G::Surface(..) | G::Free(_) => Some(false),
            G::Prod(v) if v.iter().any(|g| g.abelian() == Some(false)) => Some(false),
            G::Prod(v) => v.iter().all(|g| g.abelian() == Some(true)).then_some(true),
            G::Pres(..) => None,
        }
    }

    pub fn abelianized(&self) -> Option<Ab> {
        Some(match self {
            G::Ab(a) => a.clone(),
            G::Vect(..) => return None,
            G::Surface(true, g) => Ab::free(2 * g),
            G::Surface(false, k) => Ab::of(k - 1, vec![Int::from(2)]),
            G::Prod(v) | G::Free(v) => v.iter().try_fold(Ab::default(), |a, g| Some(a.sum(&g.abelianized()?)))?,
            G::Pres(gens, rels) => cokernel(gens.len(), rels.iter().map(|w| exponents(gens.len(), w)).collect()),
        })
    }

    /// 標準の形だけで、同じでないと言い切れる種類か（表示・可換でない因子の直積が入っていない）
    fn settled(&self) -> bool {
        match self {
            G::Ab(_) | G::Surface(..) => true,
            G::Free(v) => v.iter().all(|g| !matches!(g, G::Prod(_)) && g.settled()),
            _ => false,
        }
    }

    pub fn text(&self) -> String {
        match self {
            G::Ab(a) if a.zero() => "0".into(),
            G::Ab(a) => {
                let mut parts = Vec::new();
                if a.free > 0 {
                    parts.push(format!("ℤ{}", if a.free > 1 { raised(a.free) } else { String::new() }));
                }
                parts.extend(a.torsion.iter().map(|d| format!("ℤ/{d}ℤ")));
                parts.join(" ⊕ ")
            }
            G::Vect(_, 0) => "0".into(),
            G::Vect(f, n) => format!("{f}{}", if *n > 1 { raised(*n) } else { String::new() }),
            G::Surface(true, g) => format!("⟨a₁, b₁, …, a{0}, b{0} ∣ [a₁, b₁]⋯[a{0}, b{0}] = 1⟩", lowered(*g)),
            G::Surface(false, 2) => "⟨a, b ∣ a²b² = 1⟩".into(),
            G::Surface(false, k) => format!("⟨a₁, …, a{0} ∣ a₁²⋯a{0}² = 1⟩", lowered(*k)),
            G::Prod(v) => v.iter().map(|g| if matches!(g, G::Free(_)) || matches!(g, G::Ab(a) if a.free.min(1) + a.torsion.len() > 1) { format!("({})", g.text()) } else { g.text() }).collect::<Vec<_>>().join(" × "),
            G::Free(v) => {
                let n = v.len();
                let list = v.iter().map(|g| if matches!(g, G::Ab(a) if a.free.min(1) + a.torsion.len() > 1) || matches!(g, G::Prod(_)) { format!("({})", g.text()) } else { g.text() }).collect::<Vec<_>>();
                if v.iter().all(|g| *g == G::Ab(Ab::free(1))) {
                    let short = if n <= 4 { list.join(" * ") } else { "ℤ * ⋯ * ℤ".into() };
                    return format!("{short}（階数 {n} の自由群 F{}）", lowered(n));
                }
                list.join(" * ")
            }
            G::Pres(gens, rels) => format!("⟨{} ∣ {}⟩", gens.join(", "), rels.iter().map(|w| word_text(gens, w)).collect::<Vec<_>>().join(", ")),
        }
    }
}

pub(crate) fn raised(n: usize) -> String {
    n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap()).collect()
}

pub(crate) fn lowered(n: usize) -> String {
    n.to_string().chars().map(|c| char::from_u32('₀' as u32 + c as u32 - '0' as u32).unwrap()).collect()
}

fn word_text(gens: &[String], w: &Word) -> String {
    let mut out = String::new();
    let mut k = 0;
    while k < w.len() {
        let run = w[k..].iter().take_while(|x| **x == w[k]).count();
        out.push_str(&gens[w[k].0]);
        if w[k].1 < 0 {
            out.push('⁻');
        }
        if w[k].1 < 0 || run > 1 {
            out.push_str(&raised(run));
        }
        k += run;
    }
    if out.is_empty() { "1".into() } else { out }
}

fn exponents(n: usize, w: &Word) -> Vec<Int> {
    let mut row = vec![0i64; n];
    w.iter().for_each(|(g, s)| row[*g] += i64::from(*s));
    row.into_iter().map(Int::from).collect()
}

/// 初めと終わりもつないで約分した語
fn reduced(w: &Word) -> Word {
    let mut out: Word = Vec::new();
    for x in w {
        if out.last().is_some_and(|y| y.0 == x.0 && y.1 == -x.1) {
            out.pop();
        } else {
            out.push(*x);
        }
    }
    let (mut a, mut b) = (0, out.len());
    while b - a >= 2 && out[a].0 == out[b - 1].0 && out[a].1 == -out[b - 1].1 {
        (a, b) = (a + 1, b - 1);
    }
    out[a..b].to_vec()
}

/// 2 つの生成元の交換子か（向き・始まりは問わない）
fn commutes(w: &Word) -> Option<(usize, usize)> {
    let [a, b, c, d] = w.as_slice() else { return None };
    (a.0 == c.0 && b.0 == d.0 && a.0 != b.0 && a.1 == -c.1 && b.1 == -d.1).then(|| (a.0.min(b.0), a.0.max(b.0)))
}

/// 表示 $\langle\text{生成元}\mid\text{関係}\rangle$ の群を、分かる形に
pub(crate) fn presented(gens: Vec<String>, rels: Vec<Word>) -> G {
    let mut gens = gens;
    let mut rels: Vec<Word> = rels.iter().map(reduced).filter(|w| !w.is_empty()).collect();
    // 1 つの関係に 1 度だけ出る生成元は、その関係で消せる
    while let Some((r, x)) = rels.iter().enumerate().find_map(|(r, w)| w.iter().find(|x| w.iter().filter(|y| y.0 == x.0).count() == 1).map(|x| (r, *x))) {
        let w = rels.remove(r);
        let k = w.iter().position(|y| *y == x).unwrap();
        // u x v = 1 → x = (v u)⁻¹
        let rest: Word = w[k + 1..].iter().chain(&w[..k]).copied().collect();
        let back: Word = rest.iter().rev().map(|(g, s)| (*g, -s)).collect();
        let (plus, minus) = if x.1 > 0 { (back, rest) } else { (rest, back) };
        rels = rels.iter().map(|w| w.iter().flat_map(|y| if y.0 != x.0 { vec![*y] } else if y.1 > 0 { plus.clone() } else { minus.clone() }).collect::<Word>()).map(|w| reduced(&w)).filter(|w| !w.is_empty()).collect();
        rels.iter_mut().flatten().for_each(|y| if y.0 > x.0 { y.0 -= 1 });
        gens.remove(x.0);
    }
    // 関係でつながっていない生成元どうしは、自由積に分かれる
    let mut part: Vec<usize> = (0..gens.len()).collect();
    for w in &rels {
        let to = part[w[0].0];
        for x in w {
            let from = part[x.0];
            part.iter_mut().for_each(|p| if *p == from { *p = to });
        }
    }
    let mut roots = part.clone();
    roots.sort_unstable();
    roots.dedup();
    G::free_product(roots.iter().map(|r| {
        let own: Vec<usize> = (0..gens.len()).filter(|k| part[*k] == *r).collect();
        let at = |g: usize| own.iter().position(|k| *k == g).unwrap();
        let words: Vec<Word> = rels.iter().filter(|w| part[w[0].0] == *r).map(|w| w.iter().map(|(g, s)| (at(*g), *s)).collect()).collect();
        joined(own.iter().map(|k| gens[*k].clone()).collect(), words)
    }).collect())
}

/// 関係で全部がつながった表示
fn joined(gens: Vec<String>, rels: Vec<Word>) -> G {
    let n = gens.len();
    let pairs: Vec<(usize, usize)> = rels.iter().filter_map(commutes).collect();
    if (0..n).all(|i| (i + 1..n).all(|j| pairs.contains(&(i, j)))) {
        return G::Ab(cokernel(n, rels.iter().map(|w| exponents(n, w)).collect()));
    }
    // どの文字も 2 度ずつ出る関係 1 つは、多角形の辺の貼り合わせ
    if let [w] = rels.as_slice() {
        if (0..n).all(|g| w.iter().filter(|x| x.0 == g).count() == 2) {
            let (orientable, genus, corners) = polygon(w);
            let mut list = vec![G::surface(orientable, genus)];
            list.extend(vec![G::Ab(Ab::free(1)); corners - 1]);
            return G::free_product(list);
        }
    }
    G::Pres(gens, rels)
}

/// 多角形の辺を貼った閉曲面の、向き・種数（向き付けできないときは射影平面の個数）・頂点の数
pub(crate) fn polygon(w: &Word) -> (bool, usize, usize) {
    let n = w.len();
    let mut corner: Vec<usize> = (0..n).collect();
    let mut orientable = true;
    let ends = |i: usize| if w[i].1 > 0 { (i, (i + 1) % n) } else { ((i + 1) % n, i) };
    for i in 0..n {
        for j in i + 1..n {
            if w[i].0 == w[j].0 {
                orientable &= w[i].1 != w[j].1;
                let ((a, b), (c, d)) = (ends(i), ends(j));
                for (x, y) in [(a, c), (b, d)] {
                    let (from, to) = (corner[x], corner[y]);
                    corner.iter_mut().for_each(|p| if *p == from { *p = to });
                }
            }
        }
    }
    corner.sort_unstable();
    corner.dedup();
    let v = corner.len();
    // χ = V − n/2 + 1 = 2 − 2g・2 − k
    let twice = 1 + n / 2 - v;
    (orientable, if orientable { twice / 2 } else { twice }, v)
}

/// 同型か。None は、この計算では決まらない。理由つき
pub(crate) fn same(a: &G, b: &G) -> (Option<bool>, String) {
    if a == b {
        let why = if matches!(a, G::Pres(..)) { "生成元と関係の形が同じです" } else { "" };
        return (Some(true), if why.is_empty() { format!("どちらも {} です", a.text()) } else { why.into() });
    }
    if a.is_trivial() && b.is_trivial() {
        return (Some(true), "どちらも自明な群です".into());
    }
    match (a, b) {
        (G::Vect(f, _), G::Vect(g, _)) if f == g => return (Some(false), "次元が違います".into()),
        // ℚ・ℝ・ℂ の 0 でない空間は割り切れる（可除な）群なので、有限生成の群とは同型でない
        (G::Vect(..), G::Vect(..)) => return (None, "係数の体が違います".into()),
        (G::Vect(..), _) | (_, G::Vect(..)) => return (Some(false), "片方だけが有限生成です".into()),
        _ => {}
    }
    if let (G::Ab(_), G::Ab(_)) = (a, b) {
        return (Some(false), "有限生成アーベル群は、自由な部分の階数と有限の部分で 1 通りに決まります".into());
    }
    if let (Some(x), Some(y)) = (a.abelianized(), b.abelianized()) {
        if x != y {
            return (Some(false), format!("可換にした群（アーベル化）が {} と {} で違います", G::Ab(x).text(), G::Ab(y).text()));
        }
    }
    if let (Some(x), Some(y)) = (a.abelian(), b.abelian()) {
        if x != y {
            return (Some(false), "片方だけが可換です".into());
        }
    }
    let free = |g: &G| matches!(g, G::Free(_));
    let known = |g: &G| !matches!(g, G::Pres(..));
    if a.settled() && b.settled() || free(a) != free(b) && known(a) && known(b) {
        return (Some(false), "自由積への分け方は 1 通りで、因子が違います".into());
    }
    (None, "アーベル化は同じで、この計算では同型かどうかを決められません".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(rows: &[&[i64]]) -> Mat {
        rows.iter().map(|r| r.iter().map(|x| Int::from(*x)).collect()).collect()
    }

    fn word(t: &str) -> Word {
        t.chars().map(|c| ((c.to_ascii_lowercase() as u8 - b'a') as usize, if c.is_lowercase() { 1 } else { -1 })).collect()
    }

    fn pres(n: usize, rels: &[&str]) -> G {
        presented((0..n).map(|k| ((b'a' + k as u8) as char).to_string()).collect(), rels.iter().map(|r| word(r)).collect())
    }

    #[test]
    fn cokernels() {
        assert_eq!(G::Ab(cokernel(2, m(&[&[2, 4], &[6, 8]]))).text(), "ℤ/2ℤ ⊕ ℤ/4ℤ");
        assert_eq!(G::Ab(cokernel(3, m(&[&[2, 0, 0], &[0, 3, 0]]))).text(), "ℤ ⊕ ℤ/6ℤ");
        assert_eq!(G::Ab(cokernel(2, m(&[&[0, 0]]))).text(), "ℤ²");
        assert_eq!(Ab::of(0, vec![4.into(), 6.into()]).torsion, vec![Int::from(2), Int::from(12)]);
        let (a, b) = (Ab::of(1, vec![4.into()]), Ab::of(0, vec![6.into()]));
        assert_eq!(a.tensor(&b), Ab::of(0, vec![2.into(), 6.into()]));
        assert_eq!(a.hom(&b), Ab::of(0, vec![2.into(), 6.into()]));
        assert_eq!(b.hom(&a), Ab::of(0, vec![2.into()]));
        assert_eq!(a.ext(&Ab::free(1)), Ab::of(0, vec![4.into()]));
    }

    #[test]
    fn presentations() {
        assert_eq!(pres(2, &["abAB"]).text(), "ℤ²");
        assert_eq!(pres(3, &["abAB", "bcBC", "acAC"]).text(), "ℤ³");
        assert_eq!(pres(1, &["aaaa", "aaaaaa"]).text(), "ℤ/2ℤ");
        assert_eq!(pres(2, &["aB"]).text(), "ℤ");
        assert_eq!(pres(2, &["abaB"]), G::Surface(false, 2));
        assert_eq!(pres(2, &["aabb"]), G::Surface(false, 2));
        assert_eq!(pres(4, &["abABcdCD"]), G::Surface(true, 2));
        assert_eq!(pres(2, &["aa"]).text(), "ℤ/2ℤ * ℤ");
        // 頂点が 2 つに分かれる貼り合わせ
        assert_eq!(pres(3, &["abcACB"]), G::free_product(vec![G::Ab(Ab::free(2)), G::Ab(Ab::free(1))]));
        assert!(matches!(pres(2, &["aaa", "bb", "abab"]), G::Pres(..)));
        assert_eq!(pres(2, &["aaa", "bb", "abab"]).abelianized(), Some(Ab::cyclic(2.into())));
    }

    #[test]
    fn comparisons() {
        let z = |n| G::Ab(Ab::free(n));
        assert_eq!(same(&G::free_group(2), &z(2)).0, Some(false));
        assert_eq!(same(&G::free_group(4), &G::surface(true, 2)).0, Some(false));
        assert_eq!(same(&G::product(vec![G::free_group(2), z(1)]), &G::free_group(3)).0, Some(false));
        assert_eq!(same(&G::product(vec![z(1), z(1)]), &z(2)).0, Some(true));
        // S₃ と ℤ/2: アーベル化は同じで、決められない（偽と言わない）
        assert_eq!(same(&pres(2, &["aaa", "bb", "abab"]), &G::Ab(Ab::cyclic(2.into()))).0, None);
        let six = G::product(vec![G::Ab(Ab::cyclic(2.into())), G::Ab(Ab::cyclic(3.into()))]);
        assert_eq!(same(&six, &G::Ab(Ab::cyclic(6.into()))).0, Some(true));
    }
}
