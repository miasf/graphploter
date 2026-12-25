//! 番号の組を動かす和（文書 40 の EX7）: コーシー–ビネの $\det(AB)=\sum_S\det A_S\det B_S$ と、主小行列式の和 $\sum_{|S|=k}\det A_S$。
//!
//! | 書き方 | 組 S |
//! |---|---|
//! | `@sumset(S; ⊤) @det{A_S}@det{B_S}` | 大きさは、行列の行の数と列の数の小さいほう |
//! | `@sumset(S; S⊂⦃1,2,3⦄,abs(S)=2)`・`@sumset(S; S∈nCr(@gauss(3),2))` | 書いてあるもの |
//! | `@sumset(i; 1<=i<j<=n) @det A_(ij) @det B_(ij)`（3 つから上の番号も） | $\{i,j\}$。n が決まっていなければ、行列の大きさから |
//!
//! $A_S$ は、横長の行列なら列 S、縦長なら行 S を抜いた正方行列。正方行列なら、行も列も S（主小行列）。
//! 和は、組を全部作って 1 つずつ行列式を計算して足す（$\det(AB)$ とは別の計算）

use std::collections::BTreeSet;

use fieldnum::canonical::Ring;
use fieldnum::exterior::{keys, Matrix};

use super::read::{Def, Env, Reader};
use super::scalar::C;
use super::value::{say, Got, Halt, Value};
use crate::expand::screen_name;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 字の並びだけの見分け: 組を動かす和で、行列式のある行
pub(super) fn hint(line: &str) -> bool {
    line.contains("@sumset(") && line.contains("@det")
}

impl Reader<'_> {
    /// 名前の行列（縦・横のベクトルも、1 列の行列として）
    fn table_of(&self, name: &str, env: &Env) -> Option<Matrix<C>> {
        let x = match env.get(name) {
            Some(x) => x.clone(),
            None if matches!(self.sheet.defs.get(name), Some(Def::Value(_))) => self.name(name, &Env::new()).ok()?,
            None => return None,
        };
        match x {
            Value::Map(m) => m.matrix().cloned(),
            Value::Elem(e) if e.is_degree(1) => e.dim.map(|n| Matrix::new(e.components(&self.s, n).into_iter().map(|c| vec![c]).collect(), 1)),
            _ => None,
        }
    }

    /// `A_S` の形の名前の、行列 A の名前。決めた名前か、大文字 1 つだけ（`{hat_i}` は番号 i を除く印で、行列 hat の組 i ではない）
    fn headed<'n>(&self, v: &'n str, set: &str, env: &Env) -> Option<&'n str> {
        let head = v.strip_suffix(set)?.strip_suffix('_')?;
        let capital = head.len() == 1 && head.starts_with(|c: char| c.is_ascii_uppercase());
        (capital || self.sheet.defs.contains_key(head) || env.contains_key(head)).then_some(head)
    }

    /// `A_S`（S は動かしている組）なら、その小行列
    pub(super) fn picked(&self, v: &str, env: &Env) -> Got<Option<Value>> {
        let Some((head, key)) = self.sets.borrow().iter().rev().find_map(|x| Some((self.headed(v, &x.0, env)?, x.1.clone()))) else { return Ok(None) };
        let Some(m) = self.table_of(head, env) else { return say(format!("{} が決まっていません。行列を A=… の行で決めてください", screen_name(head))) };
        self.taken(head, &m, &key).map(Some)
    }

    /// 行列 `m` の、番号 `key` の小行列
    fn taken(&self, name: &str, m: &Matrix<C>, key: &[usize]) -> Got<Value> {
        self.sure.set(true);
        let (p, q, k) = (m.rows.len(), m.cols, key.len());
        let name = screen_name(name);
        let (rows, cols): (Vec<usize>, Vec<usize>) = if p == q {
            (key.to_vec(), key.to_vec())
        } else if p == k {
            ((0..p).collect(), key.to_vec())
        } else if q == k {
            (key.to_vec(), (0..q).collect())
        } else {
            return say(format!("{name} は {p}×{q} の行列なので、番号を {k} 個選んでも正方行列になりません（{} 個選んでください）", p.min(q)));
        };
        if let Some(i) = rows.iter().chain(&cols).find(|i| **i >= p.max(q)).or_else(|| rows.iter().find(|i| **i >= p)).or_else(|| cols.iter().find(|i| **i >= q)) {
            return say(format!("{name} は {p}×{q} の行列なので、{} 番目はありません", i + 1));
        }
        Ok(Value::Map(super::value::Map::plain(Matrix::new(rows.iter().map(|i| cols.iter().map(|j| m.rows[*i][*j].clone()).collect()).collect(), cols.len()))))
    }

    /// `@det` の後ろの `A_(ij)`: 正方でない行列なら、番号の組 $\{i,j\}$ の小行列。その形でなければ None（位置は動かさない）
    pub(super) fn minor(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Option<Value>> {
        let mut k = *at;
        let mut open = Vec::new();
        while t.tok(k) == Some(&Tok::LParen) {
            open.push(k);
            k += 1;
        }
        let (Some(Tok::Var(v)), Some(Tok::Sub), Some(close)) = (t.tok(k), t.tok(k + 1), t.close(k + 2).filter(|e| *e < end)) else { return Ok(None) };
        let mut inside = (k + 3, close);
        // A_{\{i,j\}}
        if matches!(t.tok(inside.0), Some(Tok::LParen | Tok::Sym('⦃'))) && t.close(inside.0) == Some(close - 1) {
            inside = (inside.0 + 1, close - 1);
        }
        let indices: Vec<usize> = (inside.0..inside.1).filter(|j| t.tok(*j) != Some(&Tok::Comma)).collect();
        let single = |j: &usize| matches!(t.tok(*j), Some(Tok::Num(_))) || matches!(t.tok(*j), Some(Tok::Var(n)) if matches!(env.get(n), Some(Value::Num(_))));
        if indices.len() < 2 || !indices.iter().all(single) {
            return Ok(None);
        }
        let Some(m) = self.table_of(v, env).filter(|m| m.rows.len() != m.cols && m.rows.len().min(m.cols) == indices.len()) else { return Ok(None) };
        let mut next = close + 1;
        for o in open.into_iter().rev() {
            if t.close(o) != Some(next) {
                return Ok(None);
            }
            next += 1;
        }
        let key: Vec<usize> = indices.iter().map(|j| self.size_at(t, (*j, j + 1), env, "番号")).collect::<Got<_>>()?;
        if key.contains(&0) || key.windows(2).any(|w| w[0] >= w[1]) {
            return say("小行列の番号は、1 から、小さい順に書いてください");
        }
        let out = self.taken(v, &m, &key.iter().map(|i| i - 1).collect::<Vec<_>>())?;
        self.note(v);
        *at = next;
        Ok(Some(out))
    }

    /// `body..end` の中で添字の付いた行列の、形
    fn shapes(&self, t: &Scan, body: usize, end: usize, set: Option<&str>, env: &Env) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for k in body..end {
            let Some(Tok::Var(v)) = t.tok(k) else { continue };
            let head = match set {
                Some(s) => self.headed(v, s, env).map(str::to_string),
                None => (t.tok(k + 1) == Some(&Tok::Sub)).then(|| if self.sheet.defs.contains_key(v) || env.contains_key(v) { v.clone() } else { v.to_uppercase() }),
            };
            if let Some(m) = head.and_then(|h| self.table_of(&h, env)) {
                out.push((m.rows.len(), m.cols));
            }
        }
        out
    }

    /// 番号 2 つの和の、書いてあるが決めていない上の端 n: 中身の行列の、長いほうの大きさ
    pub(super) fn upper(&self, t: &Scan, (a, b): (usize, usize), body: usize, end: usize, env: &Env) -> Option<i64> {
        let Some(Tok::Var(n)) = t.tok(a) else { return None };
        if b != a + 1 || env.contains_key(n) || self.sheet.params.contains_key(n) || self.sheet.defs.contains_key(n) {
            return None;
        }
        let long: BTreeSet<usize> = self.shapes(t, body, end, None, env).into_iter().map(|(p, q)| p.max(q)).collect();
        match long.into_iter().collect::<Vec<_>>()[..] {
            [k] => Some(k as i64),
            _ => None,
        }
    }

    /// 組 S を動かす和。`*at` は括弧の始まり。この形でなければ None
    pub(super) fn over_sets(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Option<Value>> {
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let (Some(Tok::Var(s)), Some(Tok::Semi)) = (t.tok(*at + 1).cloned(), t.tok(*at + 2)) else { return Ok(None) };
        let body = close + 1;
        let mut to = body;
        self.skip(t, &mut to, end);
        if !(body..to).any(|k| matches!(t.tok(k), Some(Tok::Var(v)) if self.headed(v, &s, env).is_some())) {
            return self.chained(t, at, close, end, env);
        }
        self.sure.set(true);
        let shapes = self.shapes(t, body, to, Some(&s), env);
        let (n, size) = self.family_of(t, (*at + 3, close), &s, &shapes, env)?;
        let all: Vec<Vec<usize>> = match size {
            Some(k) => keys(n, k, 20_000).ok_or(Halt::Big)?,
            None if n <= 12 => (0..=n).flat_map(|k| keys(n, k, 20_000).unwrap_or_default()).collect(),
            None => return Err(Halt::Big),
        };
        let mut out = Value::Num(self.s.ring.zero());
        for key in all {
            self.sets.borrow_mut().push((s.clone(), key));
            let v = self.range(t, body, to, env);
            self.sets.borrow_mut().pop();
            out = out.plus(&self.s, &v?, false)?;
            if self.s.stopped() {
                return Err(Halt::Big);
            }
        }
        *at = to;
        Ok(Some(out))
    }

    /// 条件から、番号の範囲 1..n と、組の大きさ
    fn family_of(&self, t: &Scan, (a, b): (usize, usize), s: &str, shapes: &[(usize, usize)], env: &Env) -> Got<(usize, Option<usize>)> {
        let shape = || Halt::Say(format!("{s} の範囲は、|{s}|=2 か {s}⊂{{1,2,3}}, |{s}|=2 のように書いてください"));
        // 行列の大きさから
        let long: BTreeSet<usize> = shapes.iter().map(|(p, q)| *p.max(q)).collect();
        let short: BTreeSet<usize> = shapes.iter().filter(|(p, q)| p != q).map(|(p, q)| *p.min(q)).collect();
        let one = |v: &BTreeSet<usize>| if v.len() == 1 { v.first().copied() } else { None };
        let (mut n, mut size, mut whole) = (one(&long), None, false);
        let mut from = a;
        let cuts: Vec<usize> = (a..b).filter(|k| t.around(*k).len() == t.around(a).len() && matches!(t.tok(*k), Some(Tok::Comma | Tok::Sym('∧')))).chain([b]).collect();
        let is_set = |k: usize| matches!(t.tok(k), Some(Tok::Var(v)) if v == s);
        // {1,2,…,n}・[n]
        let top = |x: usize, y: usize| -> Got<usize> {
            match t.tok(x) {
                Some(Tok::Op(o)) if o == "gauss" && t.close(x + 1) == Some(y - 1) => self.size_at(t, (x + 2, y - 1), env, "番号の範囲"),
                Some(Tok::LBracket) if t.close(x) == Some(y - 1) => self.size_at(t, (x + 1, y - 1), env, "番号の範囲"),
                Some(Tok::Sym('⦃')) if t.close(x) == Some(y - 1) => {
                    let parts: Vec<(usize, usize)> = {
                        let commas: Vec<usize> = (x + 1..y - 1).filter(|k| t.tok(*k) == Some(&Tok::Comma)).collect();
                        let mut edges = vec![x];
                        edges.extend(commas);
                        edges.push(y - 1);
                        edges.windows(2).map(|w| (w[0] + 1, w[1])).collect()
                    };
                    let dots = parts.iter().any(|p| t.tok(p.0) == Some(&Tok::Ellipsis));
                    let last = parts.last().copied().ok_or_else(shape)?;
                    let n = self.size_at(t, last, env, "番号の範囲")?;
                    // 1, 2, …, n の並びだけ
                    let own: Vec<usize> = parts.iter().take_while(|p| t.tok(p.0) != Some(&Tok::Ellipsis)).map(|p| self.size_at(t, *p, env, "番号")).collect::<Got<_>>()?;
                    let right = own.iter().enumerate().all(|(k, x)| *x == k + 1) && (dots || own.len() == n);
                    if right { Ok(n) } else { say(format!("{s} の範囲は、1 から順に {{1,2,…,n}} と書いてください")) }
                }
                _ => Err(shape()),
            }
        };
        for c in cuts {
            let (x, y) = (from, c);
            from = c + 1;
            match t.tok(x) {
                Some(Tok::Sym('⊤')) if y == x + 1 => {}
                // |S| = 2
                Some(Tok::Func(Func::Abs)) if t.close(x + 1) == Some(x + 3) && is_set(x + 2) && t.tok(x + 4) == Some(&Tok::Rel(Rel::Eq)) => size = Some(self.size_at(t, (x + 5, y), env, "組の大きさ")?),
                Some(_) if is_set(x) && matches!(t.tok(x + 1), Some(Tok::Sym('⊂' | '⊆'))) => {
                    n = Some(top(x + 2, y)?);
                    whole = true;
                }
                // S ∈ C([n], k)
                Some(_) if is_set(x) && t.tok(x + 1) == Some(&Tok::Sym('∈')) && t.tok(x + 2) == Some(&Tok::Func(Func::NCr)) && t.close(x + 3) == Some(y - 1) => {
                    let mid = (x + 4..y - 1).find(|k| t.tok(*k) == Some(&Tok::Comma) && t.around(*k).first() == Some(&(x + 3))).ok_or_else(shape)?;
                    n = Some(top(x + 4, mid)?);
                    size = Some(self.size_at(t, (mid + 1, y - 1), env, "組の大きさ")?);
                }
                _ => return Err(shape()),
            }
        }
        let n = n.ok_or_else(|| Halt::Say(format!("{s} の動く範囲が決まりません。{s}⊂{{1,2,3}} のように書いてください")))?;
        match size.or_else(|| one(&short)) {
            Some(k) => Ok((n, Some(k))),
            // 正方行列だけなら、S⊂{1,…,n} の全部
            None if whole => Ok((n, None)),
            None => say(format!("組 {s} の大きさが決まりません。|{s}|=2 のように書いてください")),
        }
    }

    /// 3 つから上の番号の `@sumset(i; 1<=i<j<k<=n)`（大小は < だけ）。この形でなければ None
    fn chained(&self, t: &Scan, at: &mut usize, close: usize, end: usize, env: &Env) -> Got<Option<Value>> {
        let marks: Vec<usize> = (*at + 3..close).filter(|k| matches!(t.tok(*k), Some(Tok::Rel(_)))).collect();
        let mut edges = vec![*at + 2];
        edges.extend(&marks);
        edges.push(close);
        let parts: Vec<(usize, usize)> = edges.windows(2).map(|w| (w[0] + 1, w[1])).collect();
        let letter = |(a, b): (usize, usize)| match t.tok(a) {
            Some(Tok::Var(v)) if b == a + 1 && !self.sheet.params.contains_key(v) => Some(v.clone()),
            _ => None,
        };
        // 下の端 ≤ i < j < k ≤ 上の端
        let count = parts.len().saturating_sub(2);
        let shape = count >= 3
            && marks.iter().enumerate().all(|(k, m)| t.tok(*m) == Some(&Tok::Rel(if k == 0 || k == count { Rel::Le } else { Rel::Lt })));
        if !shape {
            return Ok(None);
        }
        let Some(letters) = parts[1..=count].iter().map(|p| letter(*p)).collect::<Option<Vec<String>>>() else { return Ok(None) };
        let body = close + 1;
        let mut to = body;
        self.skip(t, &mut to, end);
        for l in &letters {
            self.skip_wedges(l, t, &mut to, end);
        }
        let low = self.whole_at(t, parts[0], env, "番号の範囲")?;
        let high = match self.upper(t, parts[count + 1], body, to, env) {
            Some(n) => n,
            None => self.whole_at(t, parts[count + 1], env, "番号の範囲")?,
        };
        let n = usize::try_from(high - low + 1).unwrap_or(0);
        let mut out = Value::Num(self.s.ring.zero());
        for key in keys(n, count, 20_000).ok_or(Halt::Big)? {
            let mut inner = env.clone();
            letters.iter().zip(&key).for_each(|(l, k)| {
                inner.insert(l.clone(), Value::Num(super::scalar::plain(low + *k as i64)));
            });
            out = out.plus(&self.s, &self.range(t, body, to, &inner)?, false)?;
            if self.s.stopped() {
                return Err(Halt::Big);
            }
        }
        *at = to;
        Ok(Some(out))
    }
}
