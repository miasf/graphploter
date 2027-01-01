//! 群の語の書き直し（クヌース・ベンディックスの完備化）。
//!
//! 語は、文字 $k\ge1$ とその逆元 $-k$ の並び。条件の等式 $u=v$ を「大きい語 → 小さい語」の規則にし（長さ、同じ長さなら辞書の順）、
//! 規則の左辺の重なりから出る等式も足す。規則は全部、条件から出る等式なので、2 つの語が同じ形に直れば等しい（逆は、規則が出そろったときだけ言える）

/// 語
pub(crate) type Word = Vec<i32>;

/// 規則の数・語の長さ・仕事の量の上限（時計でなく、仕事の量で区切る）
const RULES: usize = 260;
const LONG: usize = 36;
const WORK: usize = 3_000_000;

pub(crate) fn inverse(w: &[i32]) -> Word {
    w.iter().rev().map(|k| -k).collect()
}

/// 隣の $xx^{-1}$ を消した語
pub(crate) fn free(w: &[i32]) -> Word {
    let mut out = Word::new();
    for k in w {
        if out.last() == Some(&-k) {
            out.pop();
        } else {
            out.push(*k);
        }
    }
    out
}

fn key(k: i32) -> (i32, bool) {
    (k.abs(), k < 0)
}

fn smaller(a: &[i32], b: &[i32]) -> bool {
    a.len() < b.len() || a.len() == b.len() && a.iter().map(|k| key(*k)).lt(b.iter().map(|k| key(*k)))
}

#[derive(Default)]
pub(crate) struct Rules {
    rules: Vec<(Word, Word)>,
    /// 規則が出そろったか（このときだけ、直した形の違う語は等しくない）
    pub full: bool,
}

impl Rules {
    /// 文字 1〜`letters` の群で、等式 `given` から出る規則
    pub fn new(letters: i32, given: &[(Word, Word)]) -> Rules {
        let mut out = Rules::default();
        let mut left: Vec<(Word, Word)> = (1..=letters).flat_map(|k| [(vec![k, -k], Word::new()), (vec![-k, k], Word::new())]).collect();
        for (a, b) in given {
            left.push((a.clone(), b.clone()));
            left.push((inverse(a), inverse(b)));
        }
        let mut work = 0usize;
        let mut cut = false;
        while let Some(at) = (0..left.len()).min_by_key(|k| left[*k].0.len() + left[*k].1.len()) {
            let (a, b) = left.swap_remove(at);
            let (a, b) = (out.reduce(&a, &mut work), out.reduce(&b, &mut work));
            work += left.len();
            if work > WORK {
                cut = true;
                break;
            }
            if a == b {
                continue;
            }
            let (big, small) = if smaller(&a, &b) { (b, a) } else { (a, b) };
            if big.len() > LONG || out.rules.len() >= RULES {
                cut = true;
                continue;
            }
            // 新しい規則で直せる前の規則は、等式に戻す
            let (keep, again): (Vec<_>, Vec<_>) = std::mem::take(&mut out.rules).into_iter().partition(|(l, _)| !l.windows(big.len()).any(|w| w == big));
            out.rules = keep;
            left.extend(again);
            for (l, r) in &out.rules {
                overlaps(&big, &small, l, r, &mut left);
                overlaps(l, r, &big, &small, &mut left);
                work += l.len() * big.len();
            }
            overlaps(&big, &small, &big, &small, &mut left);
            out.rules.push((big, small));
        }
        out.full = !cut;
        out
    }

    fn reduce(&self, w: &[i32], work: &mut usize) -> Word {
        let mut todo: Vec<i32> = w.iter().rev().copied().collect();
        let mut out = Word::new();
        while let Some(k) = todo.pop() {
            out.push(k);
            *work += self.rules.len() / 8 + 1;
            if let Some((l, r)) = self.rules.iter().find(|(l, _)| out.ends_with(l)) {
                out.truncate(out.len() - l.len());
                todo.extend(r.iter().rev());
            }
        }
        out
    }

    /// 規則で直した形
    pub fn normal(&self, w: &[i32]) -> Word {
        self.reduce(w, &mut 0)
    }

    pub fn same(&self, a: &[i32], b: &[i32]) -> bool {
        self.normal(a) == self.normal(b)
    }
}

/// 左の規則の終わりと右の規則の始まりの重なりから出る等式
fn overlaps(l: &[i32], r: &[i32], m: &[i32], s: &[i32], out: &mut Vec<(Word, Word)>) {
    for k in 1..l.len().min(m.len()) {
        if l[l.len() - k..] == m[..k] {
            let a: Word = r.iter().chain(&m[k..]).copied().collect();
            let b: Word = l[..l.len() - k].iter().chain(s).copied().collect();
            out.push((a, b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_follow_from_relations() {
        // a² = b² = (ab)² = 1 なら ab = ba
        let r = Rules::new(2, &[(vec![1, 1], vec![]), (vec![2, 2], vec![]), (vec![1, 2, 1, 2], vec![])]);
        assert!(r.full && r.same(&[1, 2], &[2, 1]) && !r.same(&[1], &[2]));
        // a² = b² = 1 だけでは出ない
        let r = Rules::new(2, &[(vec![1, 1], vec![]), (vec![2, 2], vec![])]);
        assert!(r.full && !r.same(&[1, 2], &[2, 1]));
        // bab⁻¹ = a² なら b²ab⁻² = a⁴
        let r = Rules::new(2, &[(vec![2, 1, -2], vec![1, 1])]);
        assert!(r.same(&[2, 2, 1, -2, -2], &[1, 1, 1, 1]) && !r.same(&[2, 2, 1, -2, -2], &[1, 1, 1]));
        // ab = b²a, ba = a²b なら a = b = 1
        let r = Rules::new(2, &[(vec![1, 2], vec![2, 2, 1]), (vec![2, 1], vec![1, 1, 2])]);
        assert!(r.same(&[1], &[]) && r.same(&[2], &[]));
        assert_eq!(free(&[1, 2, -2, -1, 1]), vec![1]);
    }
}
