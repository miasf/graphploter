//! テンソルの値 [`Tensor`]: 形（軸ごとの大きさ）と、成分を求める 1 つの入口 [`Tensor::at`]。
//!
//! - 成分は厳密な式 [`Term`]。**聞かれた番号だけ**計算して覚える（作っただけでは何も計算しない）
//! - 番号は 1 から。全部を並べる [`Tensor::cells`] は行優先（後ろの番号がいちばん速く動く）
//! - 決めていない成分は [`Halt::Undecided`]。0 とは別のもの
//! - 演算（積・縮約・軸の入れ替え・切り口・和）も、成分の求め方をつなぐだけ。形だけで分かること（大きさ・成分の数）は、いつもすぐ答える

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::exact::num::{Int, Rat};
use crate::exact::term::{self, Term};

/// 成分が求まらなかった理由
#[derive(Debug, Clone, PartialEq)]
pub enum Halt {
    /// 決めていない成分（番号）
    Undecided(Vec<usize>),
    /// 時間の守りで止めた
    Late,
    Say(String),
}

pub type Got<T> = Result<T, Halt>;

pub(crate) fn say<T>(text: impl Into<String>) -> Got<T> {
    Err(Halt::Say(text.into()))
}

impl Halt {
    pub fn text(&self) -> String {
        match self {
            Halt::Undecided(at) => format!("番号 {} の成分は未定です（この断面を決めた行がありません。0 とは限りません）", place(at)),
            Halt::Late => "成分が多く、時間内に計算し切れませんでした".into(),
            Halt::Say(s) => s.clone(),
        }
    }
}

/// 番号の並び `(1, 2, 1)`
pub fn place(at: &[usize]) -> String {
    format!("({})", at.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// 形の字 `2×3×3`（同じ大きさが長く続けば `2×2×⋯×2（40 個）`）
pub fn shape_text(shape: &[usize]) -> String {
    match shape {
        [n, .., _] if shape.len() > 8 && shape.iter().all(|m| m == n) => format!("{n}×{n}×⋯×{n}（{} 個）", shape.len()),
        _ => shape.iter().map(usize::to_string).collect::<Vec<_>>().join("×"),
    }
}

type Rule = dyn Fn(&[usize]) -> Got<Term>;

struct Inner {
    shape: Vec<usize>,
    rule: Box<Rule>,
    /// 求めた成分（並べた値から読むだけのものは覚えない）
    known: Option<RefCell<HashMap<Vec<usize>, Got<Term>>>>,
    /// テンソル積で作ったなら、その因子（軸の並びの順。内積・大きさを、全部の成分を並べずに計算する）
    parts: Vec<Tensor>,
}

/// テンソル（軸 0 本は数、1 本はベクトル、2 本は行列と同じ成分の並び）
#[derive(Clone)]
pub struct Tensor(Rc<Inner>);

impl std::fmt::Debug for Tensor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tensor({})", shape_text(self.shape()))
    }
}

/// 形の全部の番号を、行優先に動く
pub struct Places {
    shape: Vec<usize>,
    next: Option<Vec<usize>>,
}

pub fn places(shape: &[usize]) -> Places {
    Places { shape: shape.to_vec(), next: (!shape.contains(&0)).then(|| vec![1; shape.len()]) }
}

impl Iterator for Places {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Vec<usize>> {
        let now = self.next.take()?;
        let mut after = now.clone();
        for k in (0..after.len()).rev() {
            if after[k] < self.shape[k] {
                after[k] += 1;
                self.next = Some(after);
                break;
            }
            after[k] = 1;
        }
        Some(now)
    }
}

impl Tensor {
    /// 成分の求め方から。`rule` に渡る番号は 1 から大きさまでで、軸の数だけある
    pub fn new(shape: Vec<usize>, rule: impl Fn(&[usize]) -> Got<Term> + 'static) -> Tensor {
        Tensor(Rc::new(Inner { shape, rule: Box::new(rule), known: Some(RefCell::default()), parts: Vec::new() }))
    }

    /// 行優先に並べた成分から
    pub fn dense(shape: Vec<usize>, cells: Vec<Term>) -> Got<Tensor> {
        if Int::from(cells.len()) != count(&shape) {
            return say(format!("{} の成分は {} 個ですが、{} 個あります", shape_text(&shape), count(&shape), cells.len()));
        }
        let own = shape.clone();
        let rule = move |at: &[usize]| Ok(cells[at.iter().zip(&own).fold(0, |s, (i, n)| s * n + i - 1)].clone());
        Ok(Tensor(Rc::new(Inner { shape, rule: Box::new(rule), known: None, parts: Vec::new() })))
    }

    pub fn scalar(value: Term) -> Tensor {
        Tensor(Rc::new(Inner { shape: Vec::new(), rule: Box::new(move |_| Ok(value.clone())), known: None, parts: Vec::new() }))
    }

    /// 組・行列・数の厳密な値から（ほかの形の値なら None）
    pub fn of_term(t: &Term) -> Option<Tensor> {
        match t {
            Term::Tuple(v) | Term::List(v) if v.iter().all(plain) => Tensor::dense(vec![v.len()], v.clone()).ok(),
            Term::Matrix(r, c, v) if v.iter().all(plain) => Tensor::dense(vec![*r, *c], v.clone()).ok(),
            t if plain(t) => Some(Tensor::scalar(t.clone())),
            _ => None,
        }
    }

    /// 軸ごとの大きさ
    pub fn shape(&self) -> &[usize] {
        &self.0.shape
    }

    /// 軸の数
    pub fn axes(&self) -> usize {
        self.shape().len()
    }

    /// 成分の数（並べずに答える）
    pub fn count(&self) -> Int {
        count(self.shape())
    }

    /// 番号 `at`（1 から）の成分
    pub fn at(&self, at: &[usize]) -> Got<Term> {
        let shape = self.shape();
        if at.len() != shape.len() {
            return say(format!("このテンソルの番号は {} 個ですが、{} 個あります", shape.len(), at.len()));
        }
        if let Some(k) = (0..at.len()).find(|&k| !(1..=shape[k]).contains(&at[k])) {
            return say(format!("{} 番目の番号 {} は範囲の外です（1 から {} まで）", k + 1, at[k], shape[k]));
        }
        let Some(known) = &self.0.known else { return (self.0.rule)(at) };
        if let Some(v) = known.borrow().get(at) {
            return v.clone();
        }
        let v = (self.0.rule)(at);
        // 時間切れは覚えない（続きの頼みで、もう一度計算する）
        if v != Err(Halt::Late) {
            known.borrow_mut().insert(at.to_vec(), v.clone());
        }
        v
    }

    /// 全部の成分（行優先）
    pub fn cells(&self) -> Got<Vec<Term>> {
        let job = crate::timing::job();
        let mut out = Vec::new();
        for (k, at) in places(self.shape()).enumerate() {
            if k % 64 == 63 && job.out_of_time() {
                return Err(Halt::Late);
            }
            out.push(self.at(&at)?);
        }
        Ok(out)
    }

    /// 数・組・行列としての厳密な値（軸 2 本まで）
    pub fn term(&self) -> Got<Term> {
        let mut cells = self.cells()?;
        match *self.shape() {
            [] => Ok(cells.remove(0)),
            [_] => Ok(Term::Tuple(cells)),
            [r, c] => Ok(Term::Matrix(r, c, cells)),
            _ => say(format!("軸が {} 本あるので、行列としては書けません", self.axes())),
        }
    }

    /// 成分ごとに直す
    pub fn map(&self, f: impl Fn(Term) -> Term + 'static) -> Tensor {
        let t = self.clone();
        Tensor::new(self.shape().to_vec(), move |at| t.at(at).map(&f))
    }

    pub fn scaled(&self, c: Term) -> Tensor {
        if !self.0.parts.is_empty() {
            return Tensor::scalar(c).outer(self);
        }
        self.map(move |x| product(vec![c.clone(), x]))
    }

    /// テンソル積の因子（積でなければ、自分だけ）
    fn parts(&self) -> Vec<Tensor> {
        if self.0.parts.is_empty() { vec![self.clone()] } else { self.0.parts.clone() }
    }

    /// 内積 $\sum S_{i\cdots}T_{i\cdots}$（形が同じときだけ）。どちらも同じ形の因子の積なら、因子ごとの内積の積
    pub fn dot(&self, o: &Tensor) -> Got<Term> {
        if self.shape() != o.shape() {
            return say(format!("形の違うテンソルの内積は決まりません（{} と {}）", described(self.shape()), described(o.shape())));
        }
        let split = |t: &Tensor| -> (Vec<Tensor>, Vec<Tensor>) { t.parts().into_iter().partition(|p| p.axes() == 0) };
        let ((c, a), (d, b)) = (split(self), split(o));
        if a.len() > 1 && a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x.shape() == y.shape()) {
            let numbers = c.iter().chain(&d).map(|t| t.at(&[])).collect::<Got<Vec<Term>>>()?;
            let inner = a.iter().zip(&b).map(|(x, y)| x.dot(y)).collect::<Got<Vec<Term>>>()?;
            return Ok(product(numbers.into_iter().chain(inner).collect()));
        }
        let job = crate::timing::job();
        let mut sum = Vec::new();
        for (k, at) in places(self.shape()).enumerate() {
            if k % 64 == 63 && job.out_of_time() {
                return Err(Halt::Late);
            }
            sum.push(product(vec![self.at(&at)?, o.at(&at)?]));
        }
        Ok(term::add(sum))
    }

    /// 成分ごとの和（形が同じときだけ）
    pub fn plus(&self, o: &Tensor) -> Got<Tensor> {
        if self.shape() != o.shape() {
            return say(format!("形の違うテンソルは足せません（{} と {}）", described(self.shape()), described(o.shape())));
        }
        let (a, b) = (self.clone(), o.clone());
        Ok(Tensor::new(self.shape().to_vec(), move |at| Ok(term::add(vec![a.at(at)?, b.at(at)?]))))
    }

    /// テンソル積（軸を並べる）
    pub fn outer(&self, o: &Tensor) -> Tensor {
        let (a, b, n) = (self.clone(), o.clone(), self.axes());
        let shape = [self.shape(), o.shape()].concat();
        let rule = move |at: &[usize]| {
            let x = a.at(&at[..n])?;
            // 0 を掛けても、未定の成分は未定のまま
            let y = b.at(&at[n..])?;
            Ok(product(vec![x, y]))
        };
        Tensor(Rc::new(Inner { shape, rule: Box::new(rule), known: Some(RefCell::default()), parts: [self.parts(), o.parts()].concat() }))
    }

    /// 軸の入れ替え: 答えの `k` 本目の軸は、もとの `order[k]` 本目（0 から）
    pub fn permuted(&self, order: &[usize]) -> Got<Tensor> {
        let mut seen = vec![false; self.axes()];
        order.iter().filter(|k| **k < self.axes()).for_each(|&k| seen[k] = true);
        if order.len() != self.axes() || seen.contains(&false) {
            return say("軸の入れ替えは、すべての軸を 1 回ずつ並べてください");
        }
        let (t, order) = (self.clone(), order.to_vec());
        Ok(Tensor::new(order.iter().map(|&k| self.shape()[k]).collect(), move |at| {
            let mut from = vec![0; at.len()];
            order.iter().zip(at).for_each(|(&k, &i)| from[k] = i);
            t.at(&from)
        }))
    }

    /// 番号を決めた切り口: `fixed[k]` が Some なら `k` 本目の番号をその値に留め、None の軸を残す
    pub fn sliced(&self, fixed: &[Option<usize>]) -> Got<Tensor> {
        if fixed.len() != self.axes() {
            return say(format!("このテンソルの番号は {} 個ですが、{} 個あります", self.axes(), fixed.len()));
        }
        if let Some((k, i)) = fixed.iter().enumerate().find_map(|(k, f)| f.filter(|i| !(1..=self.shape()[k]).contains(i)).map(|i| (k, i))) {
            return say(format!("{} 番目の番号 {i} は範囲の外です（1 から {} まで）", k + 1, self.shape()[k]));
        }
        let (t, fixed) = (self.clone(), fixed.to_vec());
        let shape = fixed.iter().zip(self.shape()).filter(|(f, _)| f.is_none()).map(|(_, n)| *n).collect();
        Ok(Tensor::new(shape, move |at| {
            let mut rest = at.iter();
            let full: Vec<usize> = fixed.iter().map(|f| f.unwrap_or_else(|| *rest.next().expect("残した軸の番号"))).collect();
            t.at(&full)
        }))
    }

    /// 全部の番号の置き換えの、符号つき（`alternate`）の和を軸の数の階乗で割ったもの（対称化・交代化）
    pub fn symmetrized(&self, alternate: bool) -> Got<Tensor> {
        if self.shape().windows(2).any(|w| w[0] != w[1]) {
            return say(format!("対称化・交代化は、軸の大きさがすべて同じときに決まります（この形は {}）", shape_text(self.shape())));
        }
        let t = self.clone();
        let n = self.axes();
        Ok(Tensor::new(self.shape().to_vec(), move |at| {
            // 番号が重なれば交代化は 0。そうでなければ、違う並びだけを数える
            let job = crate::timing::job();
            let mut sum = Vec::new();
            let mut order: Vec<usize> = (0..n).collect();
            let mut count = 0u64;
            loop {
                let x = t.at(&order.iter().map(|&k| at[k]).collect::<Vec<_>>())?;
                sum.push(if alternate && odd(&order) { term::neg(x) } else { x });
                count += 1;
                if count % 64 == 0 && job.out_of_time() {
                    return Err(Halt::Late);
                }
                if !advance(&mut order) {
                    break;
                }
            }
            Ok(product(vec![Term::rat(1, count), term::add(sum)]))
        }))
    }
}

/// 辞書の順で次の並び（最後の並びなら偽）
pub fn advance(p: &mut [usize]) -> bool {
    let Some(k) = (1..p.len()).rev().find(|&k| p[k - 1] < p[k]) else { return false };
    let j = (k..p.len()).rev().find(|&j| p[j] > p[k - 1]).expect("大きい元");
    p.swap(k - 1, j);
    p[k..].reverse();
    true
}

/// 奇置換か
pub fn odd(p: &[usize]) -> bool {
    (0..p.len()).flat_map(|i| (i + 1..p.len()).map(move |j| (i, j))).filter(|&(i, j)| p[i] > p[j]).count() % 2 == 1
}

/// 番号の付いた因子の積の、縮約（アインシュタインの和）。`factors` の番号は文字の番号 `0..sizes.len()`、`out` は答えに残す番号。
/// `out` に無い番号を、1 から `sizes` まで動かして足す
pub fn contraction(factors: Vec<(Tensor, Vec<usize>)>, sizes: Vec<usize>, out: Vec<usize>) -> Tensor {
    let summed: Vec<usize> = (0..sizes.len()).filter(|k| !out.contains(k)).collect();
    let shape = out.iter().map(|&k| sizes[k]).collect();
    Tensor::new(shape, move |at| {
        let job = crate::timing::job();
        let mut now = vec![0; sizes.len()];
        out.iter().zip(at).for_each(|(&k, &i)| now[k] = i);
        // 同じ番号が答えに 2 回あれば、対角の外は 0
        if out.iter().zip(at).any(|(&k, &i)| now[k] != i) {
            return Ok(Term::zero());
        }
        let ranges: Vec<usize> = summed.iter().map(|&k| sizes[k]).collect();
        let mut sum = Vec::new();
        for (count, moving) in places(&ranges).enumerate() {
            if count % 64 == 63 && job.out_of_time() {
                return Err(Halt::Late);
            }
            summed.iter().zip(&moving).for_each(|(&k, &i)| now[k] = i);
            let parts = factors.iter().map(|(t, l)| t.at(&l.iter().map(|&k| now[k]).collect::<Vec<_>>())).collect::<Got<Vec<Term>>>()?;
            let x = product(parts);
            if !x.is_zero() {
                sum.push(x);
            }
        }
        Ok(term::add(sum))
    })
}

/// 形の成分の数
pub fn count(shape: &[usize]) -> Int {
    shape.iter().fold(Int::ONE, |s, n| s * Int::from(*n))
}

/// 形の言い方（軸 0 本は「数」）
pub fn described(shape: &[usize]) -> String {
    match shape {
        [] => "数".into(),
        [n] => format!("成分が {n} 個のベクトル"),
        _ => shape_text(shape),
    }
}

/// 数の成分か（組・行列でない）
fn plain(t: &Term) -> bool {
    !matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..))
}

/// 積。有理数どうしは早く
fn product(parts: Vec<Term>) -> Term {
    if parts.iter().any(Term::is_zero) {
        return Term::zero();
    }
    if parts.iter().all(|t| matches!(t, Term::Num(_))) {
        return Term::Num(parts.iter().filter_map(Term::as_rat).fold(Rat::ONE, |s, q| s * q));
    }
    term::mul(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(v: &[i64]) -> Vec<Term> {
        v.iter().map(|x| Term::int(*x)).collect()
    }

    #[test]
    fn order_and_shape() {
        let all: Vec<_> = places(&[2, 3]).collect();
        assert_eq!(all, [[1, 1], [1, 2], [1, 3], [2, 1], [2, 2], [2, 3]]);
        assert_eq!(places(&[]).count(), 1);
        let t = Tensor::dense(vec![2, 3], numbers(&[1, 2, 3, 4, 5, 6])).unwrap();
        assert_eq!(t.at(&[2, 1]), Ok(Term::int(4)));
        assert_eq!(t.permuted(&[1, 0]).unwrap().cells().unwrap(), numbers(&[1, 4, 2, 5, 3, 6]));
        assert_eq!(t.sliced(&[None, Some(2)]).unwrap().cells().unwrap(), numbers(&[2, 5]));
        assert!(t.at(&[3, 1]).is_err() && t.at(&[1]).is_err() && t.at(&[0, 1]).is_err());
        assert!(Tensor::dense(vec![2, 2], numbers(&[1])).is_err());
    }

    #[test]
    fn only_what_is_asked() {
        // 2^40 個の成分のうち、1 つだけ
        let big = Tensor::new(vec![2; 40], |at| Ok(Term::int(at.iter().sum::<usize>() as i64)));
        assert_eq!(big.count(), Int::from(1u64 << 40));
        assert_eq!(big.at(&[2; 40]), Ok(Term::int(80)));
        assert_eq!(shape_text(big.shape()), "2×2×⋯×2（40 個）");
    }

    #[test]
    fn products_and_sums() {
        let v = |x: &[i64]| Tensor::dense(vec![x.len()], numbers(x)).unwrap();
        let t = v(&[1, 2]).outer(&v(&[3, 4])).outer(&v(&[5, 6]));
        assert_eq!(t.cells().unwrap(), numbers(&[15, 18, 20, 24, 30, 36, 40, 48]));
        // 行列の積
        let (a, b) = (Tensor::dense(vec![2, 2], numbers(&[1, 2, 3, 4])).unwrap(), Tensor::dense(vec![2, 2], numbers(&[0, 1, 1, 0])).unwrap());
        let c = contraction(vec![(a.clone(), vec![0, 1]), (b, vec![1, 2])], vec![2, 2, 2], vec![0, 2]);
        assert_eq!(c.cells().unwrap(), numbers(&[2, 1, 4, 3]));
        assert_eq!(contraction(vec![(a, vec![0, 0])], vec![2], vec![]).cells().unwrap(), numbers(&[5]));
        assert!(v(&[1, 2]).plus(&v(&[1, 2, 3])).is_err());
    }

    #[test]
    fn inner_product_of_long_products() {
        // ‖v^{⊗40}‖² = 5^40、2^40 個の成分を並べずに
        let v = Tensor::dense(vec![2], numbers(&[1, 2])).unwrap();
        let t = (1..40).fold(v.clone(), |t, _| t.outer(&v));
        assert_eq!(t.dot(&t), Ok(term::pow(Term::int(5), Term::int(40))));
        assert_eq!(t.scaled(Term::int(3)).dot(&t), Ok(term::mul(vec![Term::int(3), term::pow(Term::int(5), Term::int(40))])));
        let short = v.outer(&v);
        assert_eq!(short.dot(&short.map(|x| x)), Ok(Term::int(25)));
    }

    #[test]
    fn undecided_is_not_zero() {
        let t = Tensor::new(vec![2, 2], |at| if at[1] == 1 { Ok(Term::int(7)) } else { Err(Halt::Undecided(at.to_vec())) });
        assert_eq!(t.at(&[1, 1]), Ok(Term::int(7)));
        assert_eq!(t.cells(), Err(Halt::Undecided(vec![1, 2])));
        assert!(t.scaled(Term::zero()).at(&[1, 2]).is_err());
    }

    #[test]
    fn symmetric_and_alternating() {
        let t = Tensor::dense(vec![2, 2], numbers(&[1, 2, 4, 3])).unwrap();
        assert_eq!(t.symmetrized(false).unwrap().cells().unwrap(), numbers(&[1, 3, 3, 3]));
        assert_eq!(t.symmetrized(true).unwrap().cells().unwrap(), numbers(&[0, -1, 1, 0]));
    }
}
