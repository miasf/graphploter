//! 位数の小さい群の名前（文書 43 の OP5）: $\mathbb Z/6\mathbb Z$・$S_3$・$\mathbb Z/2\mathbb Z\times\mathbb Z/2\mathbb Z$ などと同じ形かを、対応を 1 つ作って言う。
//!
//! 位数の並びは候補を絞るのに使うだけ。名前を言うのは、生成元の行き先から全部の元の対応を作り、全部の組で
//! $\varphi(ab)=\varphi(a)\varphi(b)$ を確かめたときだけ。位数 15 までの群は、下の一覧で全部

use super::laws;
use super::short::order;
use crate::algebra::eval::Opened;

/// 名前の付いた群 1 つ
struct Known {
    name: String,
    elems: Vec<String>,
    table: Vec<u32>,
    /// 生成元
    gens: Vec<u32>,
}

/// 調べる位数の上限（表を全部見るので）
const MOST: usize = 60;

fn build(name: String, elems: Vec<String>, gens: Vec<u32>, times: &dyn Fn(usize, usize) -> usize) -> Known {
    let n = elems.len();
    Known { name, table: (0..n * n).map(|k| times(k / n, k % n) as u32).collect(), elems, gens }
}

/// $\mathbb Z/d_1\mathbb Z\times\dots$
fn cyclic(dims: &[usize]) -> Known {
    let n: usize = dims.iter().product();
    let parts = |mut k: usize| -> Vec<usize> {
        let mut v: Vec<usize> = dims.iter().rev().map(|d| { let r = k % d; k /= d; r }).collect();
        v.reverse();
        v
    };
    let index = |v: &[usize]| v.iter().zip(dims).fold(0, |k, (x, d)| k * d + x);
    let text = |k: usize| {
        let v: Vec<String> = parts(k).iter().map(|x| x.to_string()).collect();
        if v.len() == 1 { v.concat() } else { format!("({})", v.join(", ")) }
    };
    let gens = (0..dims.len()).filter(|j| dims[*j] > 1).map(|j| index(&(0..dims.len()).map(|i| usize::from(i == j)).collect::<Vec<_>>()) as u32).collect();
    let name = if n == 1 { "元 1 個だけの群 {e}".into() } else { dims.iter().map(|d| format!("ℤ/{d}ℤ")).collect::<Vec<_>>().join(" × ") };
    build(name, (0..n).map(text).collect(), gens, &|a, b| index(&parts(a).iter().zip(parts(b)).zip(dims).map(|((x, y), d)| (x + y) % d).collect::<Vec<_>>()))
}

fn raised(base: &str, k: usize) -> String {
    match k {
        0 => String::new(),
        1 => base.into(),
        _ => format!("{base}{}", k.to_string().chars().map(|c| char::from_u32(c as u32 - '0' as u32 + if matches!(c, '1' | '2' | '3') { 0 } else { 0x2070 }).map_or(c, |d| match c { '1' => '¹', '2' => '²', '3' => '³', _ => d })).collect::<String>()),
    }
}

fn word(parts: [String; 2]) -> String {
    let t = parts.concat();
    if t.is_empty() { "e".into() } else { t }
}

fn low(n: usize) -> String {
    n.to_string().chars().filter_map(|c| char::from_u32(0x2080 + c as u32 - '0' as u32)).collect()
}

/// 正 m 角形の動き: $r^is^j$、$sr=r^{-1}s$。m = 3 は、3 つの物の並べ替え $S_3$
fn dihedral(m: usize) -> Known {
    let times = move |a: usize, b: usize| {
        let ((i, x), (j, y)) = ((a % m, a / m), (b % m, b / m));
        (if x == 0 { i + j } else { i + m - j }) % m + m * ((x + y) % 2)
    };
    if m == 3 {
        // r = (1 2 3)、s = (2 3)。r^i s を 1, 2, 3 に当てた並べ替え
        return build("S₃（3 つの物の並べ替え）".into(), ["e", "(1 2 3)", "(1 3 2)", "(2 3)", "(1 2)", "(1 3)"].map(String::from).to_vec(), vec![1, 3], &times);
    }
    let elems = (0..2 * m).map(|a| word([raised("r", a % m), raised("s", a / m)])).collect();
    build(format!("D{}（正 {m} 角形を、回す r・裏返す s）", low(m)), elems, vec![1, m as u32], &times)
}

/// $a^{2m}=e$・$b^2=a^m$・$ba=a^{-1}b$ の群。m = 2 は四元数群
fn dicyclic(m: usize) -> Known {
    let n = 2 * m;
    let times = move |a: usize, b: usize| {
        let ((i, x), (j, y)) = ((a % n, a / n), (b % n, b / n));
        let i = if x == 0 { i + j } else { i + n - j };
        (i + if x + y == 2 { m } else { 0 }) % n + n * ((x + y) % 2)
    };
    if m == 2 {
        return build("Q₈（四元数群 ±1, ±i, ±j, ±k）".into(), ["1", "i", "−1", "−i", "j", "k", "−j", "−k"].map(String::from).to_vec(), vec![1, 4], &times);
    }
    let elems = (0..2 * n).map(|a| word([raised("a", a % n), raised("b", a / n)])).collect();
    build(format!("Dic{}（a^{n} = e、b² = a^{m}、ba = a⁻¹b）", low(m)), elems, vec![1, n as u32], &times)
}

/// 4 つの物の偶置換
fn alternating() -> Known {
    let mut all: Vec<[usize; 4]> = Vec::new();
    for k in 0..256usize {
        let p = [k / 64, k / 16 % 4, k / 4 % 4, k % 4];
        let distinct = (0..4).all(|i| (0..i).all(|j| p[i] != p[j]));
        let swaps = (0..4).flat_map(|i| (0..i).map(move |j| (j, i))).filter(|(j, i)| p[*j] > p[*i]).count();
        if distinct && swaps % 2 == 0 {
            all.push(p);
        }
    }
    let cycles = |p: &[usize; 4]| -> String {
        let mut seen = [false; 4];
        let mut out = String::new();
        for from in 0..4 {
            let mut c = Vec::new();
            let mut x = from;
            while !seen[x] {
                seen[x] = true;
                c.push((x + 1).to_string());
                x = p[x];
            }
            if c.len() > 1 {
                out += &format!("({})", c.join(" "));
            }
        }
        if out.is_empty() { "e".into() } else { out }
    };
    let index = |p: [usize; 4]| all.iter().position(|q| *q == p).unwrap_or(0);
    let gens = vec![index([1, 2, 0, 3]) as u32, index([1, 0, 3, 2]) as u32];
    // 右を先に動かす
    build("A₄（4 つの物の偶置換）".into(), all.iter().map(cycles).collect(), gens, &|a, b| index([0, 1, 2, 3].map(|x| all[a][all[b][x]])))
}

/// 位数 `n` の候補（交換できるか）
fn candidates(n: usize, commutes: bool) -> Vec<Known> {
    if commutes {
        // n = d₁d₂…、d₁ | d₂ | …
        fn chains(n: usize, from: usize, out: &mut Vec<Vec<usize>>, now: &mut Vec<usize>) {
            if n == 1 {
                out.push(now.clone());
                return;
            }
            for d in (2..=n).filter(|d| n % d == 0 && d % from == 0) {
                now.push(d);
                chains(n / d, d, out, now);
                now.pop();
            }
        }
        let mut out = Vec::new();
        chains(n, 1, &mut out, &mut Vec::new());
        return if n == 1 { vec![cyclic(&[1])] } else { out.iter().map(|d| cyclic(d)).collect() };
    }
    let mut out = Vec::new();
    if n % 2 == 0 && n >= 6 {
        out.push(dihedral(n / 2));
    }
    if n % 4 == 0 && n >= 8 {
        out.push(dicyclic(n / 4));
    }
    if n == 12 {
        out.push(alternating());
    }
    out
}

/// 生成元の行き先 `to` から作る、`k` の全部の元の行き先（途中で合わなければ None。まだ届かない元は u32::MAX）
fn extended(k: &Known, o: &Opened, e: [u32; 2], to: &[u32]) -> Option<Vec<u32>> {
    let n = o.n;
    let mut map = vec![u32::MAX; n];
    map[e[0] as usize] = e[1];
    let mut queue = vec![e[0]];
    let mut at = 0;
    while at < queue.len() {
        let x = queue[at];
        at += 1;
        for (g, h) in k.gens.iter().zip(to) {
            let y = k.table[x as usize * n + *g as usize];
            let v = o.tables[0][map[x as usize] as usize * n + *h as usize];
            match map[y as usize] {
                u32::MAX if map.contains(&v) => return None,
                u32::MAX => {
                    map[y as usize] = v;
                    queue.push(y);
                }
                w if w != v => return None,
                _ => {}
            }
        }
    }
    Some(map)
}

/// 対応 `k の元 → o の元` を 1 つ
fn isomorphism(k: &Known, o: &Opened, unit: u32) -> Option<Vec<u32>> {
    let n = o.n;
    let e = (0..n as u32).find(|&e| (0..n).all(|a| k.table[e as usize * n + a] as usize == a))?;
    let power = |g: u32| -> usize {
        let (mut x, mut c) = (g, 1);
        while x != e {
            x = k.table[x as usize * n + g as usize];
            c += 1;
        }
        c
    };
    let mine: Vec<usize> = (0..n as u32).map(|a| order(o, 0, unit, a).unwrap_or(0)).collect();
    let mut theirs: Vec<usize> = (0..n as u32).map(power).collect();
    let mut sorted = mine.clone();
    sorted.sort_unstable();
    theirs.sort_unstable();
    if sorted != theirs {
        return None;
    }
    let mut to: Vec<u32> = Vec::new();
    fn go(k: &Known, o: &Opened, e: [u32; 2], want: &[usize], mine: &[usize], to: &mut Vec<u32>) -> Option<Vec<u32>> {
        let map = extended(k, o, e, to)?;
        if to.len() == k.gens.len() {
            let n = o.n;
            let whole = !map.contains(&u32::MAX) && (0..n * n).all(|c| map[k.table[c] as usize] == o.tables[0][map[c / n] as usize * n + map[c % n] as usize]);
            return whole.then_some(map);
        }
        let size = want[to.len()];
        for a in (0..o.n).filter(|a| mine[*a] == size) {
            to.push(a as u32);
            if let Some(m) = go(k, o, e, want, mine, to) {
                return Some(m);
            }
            to.pop();
        }
        None
    }
    let want: Vec<usize> = k.gens.iter().map(|g| power(*g)).collect();
    go(k, o, [e, unit], &want, &mine, &mut to)
}

/// 群 `o` の名前と、対応の例の注（群と確かめた表だけに使う。名前が無ければ None）
pub(crate) fn note(o: &Opened) -> Option<String> {
    let n = o.n;
    if n == 0 || n > MOST {
        return None;
    }
    let unit = laws::unit(o, 0)?;
    let commutes = (0..n).all(|a| (0..a).all(|b| o.tables[0][a * n + b] == o.tables[0][b * n + a]));
    let (known, map) = candidates(n, commutes).into_iter().find_map(|k| isomorphism(&k, o, unit).map(|m| (k, m)))?;
    let mine: Vec<String> = (0..n).map(|a| o.a.text(a as u32)).collect();
    let mut pairs: Vec<(u32, String)> = map.iter().enumerate().map(|(k, a)| (*a, format!("{} ↦ {}", mine[*a as usize], known.elems[k]))).collect();
    pairs.sort_unstable();
    let list: Vec<String> = pairs.into_iter().map(|p| p.1).collect();
    Some(format!("{} と同じ形（同型）。対応の 1 つ: {}", known.name, list.join("、")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一覧の表は、どれも群で、互いに同じ形でない。位数 15 までの群の数は 1, 1, 1, 2, 1, 2, 1, 5, 2, 2, 1, 5, 1, 2, 1
    #[test]
    fn the_list_has_every_small_group() {
        let counts = (1..=15).map(|n| candidates(n, true).len() + candidates(n, false).len()).collect::<Vec<_>>();
        assert_eq!(counts, [1, 1, 1, 2, 1, 2, 1, 5, 2, 2, 1, 5, 1, 2, 1]);
        for n in 1..=15 {
            for commutes in [true, false] {
                for k in candidates(n, commutes) {
                    let at = |a: usize, b: usize| k.table[a * n + b] as usize;
                    assert_eq!(k.elems.len(), n);
                    assert!((0..n).all(|a| (0..n).all(|b| (0..n).all(|c| at(at(a, b), c) == at(a, at(b, c))))), "{}", k.name);
                    assert!((0..n).all(|a| (0..n).any(|b| at(a, b) == 0)), "{}", k.name);
                    assert_eq!((0..n).all(|a| (0..n).all(|b| at(a, b) == at(b, a))), commutes, "{}", k.name);
                    assert!((0..n).all(|a| (0..a).all(|b| k.elems[a] != k.elems[b])), "{:?}", k.elems);
                }
            }
        }
    }
}
