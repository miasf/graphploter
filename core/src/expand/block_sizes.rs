//! 行列の大きさの未知数の連立（ブロック行列の区切り）。
//!
//! 大きさについて分かることを、2 つに分ける。
//!
//! - **必ず成り立つ条件**（[`System::strong`]）: 同じ行のブロックは同じ高さ・同じ列は同じ幅・$I$ は正方・積は内側・和と等式は外側がそろう。
//!   全体の大きさは、並べたブロックの大きさの和
//! - **補い方**（[`System::aligned`]）: 同じ大きさを同じ数に分けた 2 つは、同じ所で分けたとみなす。区切りの数が同じだけでは、区切りが同じとは
//!   限らないので、これを使って出した答えには、そう書く（[`crate::views::block_rows`]）
//!
//! 必ず成り立つ条件だけで大きさが決まらないときは、あり得る大きさを数え上げる（[`System::solutions`]。全体の大きさが分かっていれば有限個）か、
//! いくらでも大きくできる大きさ（[`System::free`]）について、有限個の大きさで確かめれば全部で言えるか（[`System::regular`]）を見る。

/// 大きさの未知数の連立（同じ大きさのものをまとめる）
#[derive(Clone, Default)]
pub(crate) struct System {
    parent: Vec<usize>,
    known: Vec<Option<usize>>,
    /// 番号が入るために要る大きさ
    least: Vec<usize>,
    /// 全体の大きさ ＝ 並べたブロックの大きさの和
    pub(crate) sums: Vec<(usize, Vec<usize>)>,
    /// 合わなかった 2 つの大きさの文
    pub(crate) clash: Option<String>,
}

/// 区切りの並び: 分かっている大きさ（続きはまとめる）か、決まらない大きさの未知数
#[derive(PartialEq)]
enum Piece {
    Known(usize),
    Open(usize),
}

impl System {
    pub(crate) fn fresh(&mut self, known: Option<usize>, least: usize) -> usize {
        self.parent.push(self.parent.len());
        self.known.push(known);
        self.least.push(least);
        self.parent.len() - 1
    }

    pub(crate) fn root(&self, mut k: usize) -> usize {
        while self.parent[k] != k {
            k = self.parent[k];
        }
        k
    }

    pub(crate) fn size(&self, k: usize) -> Option<usize> {
        self.known[self.root(k)]
    }

    pub(crate) fn least(&self, k: usize) -> usize {
        self.least[self.root(k)]
    }

    /// 未知数 k を、n 以上に
    pub(crate) fn raise(&mut self, k: usize, n: usize) {
        let k = self.root(k);
        self.least[k] = self.least[k].max(n);
    }

    fn refuse<T>(&mut self, why: String) -> Option<T> {
        self.clash.get_or_insert(why);
        None
    }

    /// 2 つの大きさが同じ。違うと分かっていれば None
    pub(crate) fn same(&mut self, a: usize, b: usize) -> Option<()> {
        let (a, b) = (self.root(a), self.root(b));
        if a == b {
            return Some(());
        }
        let known = match (self.known[a], self.known[b]) {
            (Some(x), Some(y)) if x != y => return self.refuse(format!("{x} と {y} が同じでなければなりません")),
            (x, y) => x.or(y),
        };
        self.parent[b] = a;
        self.known[a] = known;
        self.least[a] = self.least[a].max(self.least[b]);
        Some(())
    }

    pub(crate) fn set(&mut self, k: usize, n: usize) -> Option<()> {
        let one = self.fresh(Some(n), n);
        self.same(k, one)
    }

    /// 並べた大きさの、分かっている和と、分からない未知数（代表。重なりはそのまま）
    fn split(&self, parts: &[usize]) -> (usize, Vec<usize>) {
        let known = parts.iter().filter_map(|p| self.size(*p)).sum();
        (known, parts.iter().map(|p| self.root(*p)).filter(|p| self.known[*p].is_none()).collect())
    }

    /// 和 `whole` から分かっている `known` を引いた残りが、未知数の並び `open` の和。1 通りに決まれば決めて true
    fn share(&mut self, open: &[usize], whole: usize, known: usize) -> Option<bool> {
        let least: usize = open.iter().map(|p| self.least(*p)).sum();
        let Some(rest) = whole.checked_sub(known).filter(|n| *n >= least) else {
            let more = if open.is_empty() { "" } else { " 以上" };
            return self.refuse(format!("全体は {whole} なのに、並べたブロックの大きさの和は {}{more}です", known + least));
        };
        let [first, ..] = open else {
            return if rest == 0 { Some(false) } else { self.refuse(format!("全体は {whole} なのに、並べたブロックの大きさの和は {known} です")) };
        };
        // どれも一番小さい大きさ
        if rest == least {
            for p in open {
                self.set(*p, self.least(*p))?;
            }
            return Some(true);
        }
        if open.iter().any(|p| p != first) {
            return Some(false);
        }
        if rest % open.len() != 0 {
            return self.refuse(format!("{rest} を {} 個の同じ大きさには分けられません", open.len()));
        }
        self.set(*first, rest / open.len())?;
        Some(true)
    }

    /// 必ず成り立つ条件から決まるものを、増えなくなるまで決める。合わなければ None
    pub(crate) fn strong(&mut self) -> Option<()> {
        loop {
            let mut moved = false;
            for k in 0..self.sums.len() {
                let (total, parts) = self.sums[k].clone();
                let (known, open) = self.split(&parts);
                match self.size(total) {
                    Some(n) => moved |= self.share(&open, n, known)?,
                    None if open.is_empty() => {
                        self.set(total, known)?;
                        moved = true;
                    }
                    None => {}
                }
            }
            // 同じ全体を分けた 2 つの和の、共通の部分を引いた残り
            for a in 0..self.sums.len() {
                for b in 0..a {
                    // 同じ大きさを並べ替えただけの 2 つの和は、同じ大きさ（(O I; I O) は正方）
                    if self.root(self.sums[a].0) != self.root(self.sums[b].0) {
                        let ((x, mut p), (y, mut q)) = (self.split(&self.sums[a].1), self.split(&self.sums[b].1));
                        p.sort_unstable();
                        q.sort_unstable();
                        if x == y && p == q {
                            self.same(self.sums[a].0, self.sums[b].0)?;
                            moved = true;
                        }
                    }
                    if self.root(self.sums[a].0) != self.root(self.sums[b].0) || self.size(self.sums[a].0).is_some() {
                        continue;
                    }
                    let ((mut x, mut p), (mut y, mut q)) = (self.split(&self.sums[a].1.clone()), self.split(&self.sums[b].1.clone()));
                    p.retain(|r| match q.iter().position(|s| s == r) {
                        Some(at) => {
                            q.remove(at);
                            false
                        }
                        None => true,
                    });
                    if p.is_empty() {
                        std::mem::swap(&mut p, &mut q);
                        std::mem::swap(&mut x, &mut y);
                    }
                    if q.is_empty() {
                        moved |= self.share(&p, y, x)?;
                    } else if x == y && p.len() == q.len() && p.iter().all(|r| *r == p[0]) && q.iter().all(|r| *r == q[0]) {
                        // a ＋ a ＝ b ＋ b なら a ＝ b
                        self.same(p[0], q[0])?;
                        moved = true;
                    } else if p.len() == 1 && q.len() == 1 {
                        // 2 ＋ a ＝ 3 ＋ b なら a ＝ 1 ＋ b
                        let (big, small, more, sum) = if x < y { (p[0], q[0], y - x, a) } else { (q[0], p[0], x - y, b) };
                        if !self.sums.iter().any(|(t, _)| self.root(*t) == big) {
                            let extra = self.fresh(Some(more), 1);
                            let last = self.sums[sum].1.last().is_some_and(|k| self.root(*k) == big);
                            self.sums.push((big, if last { vec![extra, small] } else { vec![small, extra] }));
                            moved = true;
                        }
                    }
                }
            }
            if !moved {
                return Some(());
            }
        }
    }

    /// 決まらない区切りを、同じ数に分けた 2 つは同じ所で分けたとみなして補う（$\mathrm{Some}(補ったか)$）。合わなければ None
    pub(crate) fn aligned(&mut self) -> Option<bool> {
        let mut used = false;
        loop {
            self.strong()?;
            let pair = (0..self.sums.len()).flat_map(|a| (0..a).map(move |b| (a, b))).find(|(a, b)| {
                let (x, y) = (&self.sums[*a], &self.sums[*b]);
                (self.root(x.0) == self.root(y.0) || self.size(x.0).is_some() && self.size(x.0) == self.size(y.0)) && x.1.len() == y.1.len() && !self.agree(&x.1, &y.1) && x.1.iter().zip(&y.1).any(|(p, q)| self.root(*p) != self.root(*q) && (self.size(*p).is_none() || self.size(*p) != self.size(*q)))
            });
            let Some((a, b)) = pair else { return Some(used) };
            used = true;
            let pairs: Vec<(usize, usize)> = self.sums[a].1.iter().copied().zip(self.sums[b].1.iter().copied()).collect();
            for (p, q) in pairs {
                self.same(p, q)?;
            }
        }
    }

    /// 決まらない未知数の代表
    pub(crate) fn open(&self) -> Vec<usize> {
        (0..self.parent.len()).filter(|k| self.parent[*k] == *k && self.known[*k].is_none()).collect()
    }

    /// 決まらない未知数のうち、ほかの大きさの和ではないもの
    pub(crate) fn free(&self) -> Vec<usize> {
        self.open().into_iter().filter(|k| !self.sums.iter().any(|(t, _)| self.root(*t) == *k)).collect()
    }

    /// 未知数ごとの大きさの上の端（全体の大きさから分かるものだけ）
    fn bounds(&self) -> Vec<Option<usize>> {
        let mut top = self.known.clone();
        let lower = |top: &mut Vec<Option<usize>>, k: usize, n: usize| {
            let less = top[k].is_none_or(|m| n < m);
            if less {
                top[k] = Some(n);
            }
            less
        };
        loop {
            let mut moved = false;
            for (total, parts) in &self.sums {
                let total = self.root(*total);
                if let Some(n) = top[total] {
                    for p in parts {
                        moved |= lower(&mut top, self.root(*p), n.saturating_sub(parts.len() - 1));
                    }
                }
                if let Some(n) = parts.iter().map(|p| top[self.root(*p)]).sum::<Option<usize>>() {
                    moved |= lower(&mut top, total, n);
                }
            }
            if !moved {
                return top;
            }
        }
    }

    /// 全体の大きさから有限個に限られる未知数を、あり得る値の全部で決めた連立。`limit` 個より多ければ None
    pub(crate) fn solutions(&self, limit: usize) -> Option<Vec<System>> {
        let mut out = Vec::new();
        let mut rest = vec![self.clone()];
        while let Some(s) = rest.pop() {
            let top = s.bounds();
            let free = s.free();
            let Some((k, n)) = s.open().into_iter().filter_map(|k| Some((k, top[k]?))).min_by_key(|(k, _)| (!free.contains(k), *k)) else {
                out.push(s);
                if out.len() > limit {
                    return None;
                }
                continue;
            };
            for v in (s.least(k)..=n).rev() {
                let mut t = s.clone();
                if t.set(k, v).and_then(|()| t.strong()).is_some() {
                    rest.push(t);
                }
            }
            if rest.len() > limit {
                return None;
            }
        }
        Some(out)
    }

    /// 並べた大きさを、決まらない区切りの一番細かい並びに直したもの
    fn row(&self, parts: &[usize], depth: usize) -> Option<Vec<Piece>> {
        let mut row: Vec<Piece> = Vec::new();
        for p in parts {
            for piece in self.pieces(*p, depth)? {
                match (row.last_mut(), piece) {
                    (Some(Piece::Known(a)), Piece::Known(b)) => *a += b,
                    (_, piece) => row.push(piece),
                }
            }
        }
        Some(row)
    }

    /// 2 つの分け方が、同じ区切りか
    fn agree(&self, a: &[usize], b: &[usize]) -> bool {
        self.row(a, 40).is_some_and(|a| self.row(b, 40).is_some_and(|b| a == b))
    }

    /// 1 つの大きさの [`System::row`]。分け方が 2 通りあって区切りが違えば None
    fn pieces(&self, k: usize, depth: usize) -> Option<Vec<Piece>> {
        if depth == 0 {
            return None;
        }
        if let Some(n) = self.size(k) {
            return Some(vec![Piece::Known(n)]);
        }
        let k = self.root(k);
        let mut found: Option<Vec<Piece>> = None;
        for (_, parts) in self.sums.iter().filter(|(t, _)| self.root(*t) == k) {
            let row = self.row(parts, depth - 1)?;
            if found.as_ref().is_some_and(|f| *f != row) {
                return None;
            }
            found = Some(row);
        }
        Some(found.unwrap_or_else(|| vec![Piece::Open(k)]))
    }

    /// 同じ大きさの分け方が、どれも同じ区切りか。このとき、$I$・$O$ と大きさの決まった行列だけの式は
    /// $K\oplus(C_1\otimes I_{s_1})\oplus\dots$（$s_i$ は決まらない大きさ。$K$・$C_i$ は $s_i$ によらない）の形で、有限個の大きさで確かめれば全部で言える
    /// （$s_i$ 次の直交行列のどれで基底を取り替えても、式は変わらないので）
    pub(crate) fn regular(&self) -> bool {
        self.open().into_iter().all(|k| self.pieces(k, 40).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_are_solved_without_guessing() {
        // 5 = 2 + a
        let mut s = System::default();
        let (n, two, a) = (s.fresh(Some(5), 1), s.fresh(Some(2), 1), s.fresh(None, 1));
        s.sums.push((n, vec![two, a]));
        assert_eq!(s.strong().and_then(|()| s.size(a)), Some(3));
        // a + a = b + b から a = b
        let mut s = System::default();
        let (n, a, b) = (s.fresh(None, 1), s.fresh(None, 1), s.fresh(None, 1));
        s.sums.extend([(n, vec![a, a]), (n, vec![b, b])]);
        assert!(s.strong().is_some() && s.root(a) == s.root(b) && s.size(a).is_none());
        // a + 2 = 2 + b から a = b。大きさは決まらない
        let mut s = System::default();
        let v: Vec<usize> = (0..3).map(|_| s.fresh(None, 1)).collect();
        let two = s.fresh(Some(2), 1);
        s.sums.push((v[0], vec![v[1], two]));
        s.sums.push((v[0], vec![two, v[2]]));
        assert!(s.strong().is_some() && s.root(v[1]) == s.root(v[2]) && s.size(v[1]).is_none());
        // 並ぶ順が違うので、区切りは同じでない
        assert!(!s.regular());
        // 2 つの区切り a + b = c + d だけでは、a = c と言わない。補えば言う
        let mut s = System::default();
        let v: Vec<usize> = (0..5).map(|_| s.fresh(None, 1)).collect();
        s.sums.push((v[0], vec![v[1], v[2]]));
        s.sums.push((v[0], vec![v[3], v[4]]));
        assert!(s.strong().is_some() && s.root(v[1]) != s.root(v[3]) && !s.regular());
        let mut t = s.clone();
        assert_eq!(t.aligned(), Some(true));
        assert!(t.root(v[1]) == t.root(v[3]) && t.regular());
        // 全体が 4 なら、3 × 3 通り
        s.set(v[0], 4).unwrap();
        assert_eq!(s.solutions(100).unwrap().len(), 9);
        assert!(s.solutions(5).is_none());
        // 2 + a = 3 + b は a = 1 + b。区切りは同じ
        let mut s = System::default();
        let v: Vec<usize> = (0..3).map(|_| s.fresh(None, 1)).collect();
        let (two, three) = (s.fresh(Some(2), 1), s.fresh(Some(3), 1));
        s.sums.push((v[0], vec![two, v[1]]));
        s.sums.push((v[0], vec![three, v[2]]));
        assert!(s.strong().is_some() && s.regular() && s.aligned() == Some(false));
        s.set(v[2], 4).unwrap();
        assert_eq!(s.strong().and_then(|()| s.size(v[1])), Some(5));
        // 2 を 2 つに分ければ、どちらも 1
        let mut s = System::default();
        let (n, a, b) = (s.fresh(Some(2), 1), s.fresh(None, 1), s.fresh(None, 1));
        s.sums.push((n, vec![a, b]));
        assert_eq!(s.strong().and_then(|()| s.size(a).zip(s.size(b))), Some((1, 1)));
        // 3 を 2 つの同じ大きさには分けられない
        let mut s = System::default();
        let (n, a) = (s.fresh(Some(3), 1), s.fresh(None, 1));
        s.sums.push((n, vec![a, a]));
        assert!(s.strong().is_none() && s.clash.is_some());
    }
}
