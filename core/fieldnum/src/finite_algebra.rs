//! 有限の代数の演算表・法則の検査（文書 32 の BA2）。式を知らない純粋な関数だけを置く。
//!
//! 元は番号 0, 1, …, n−1。演算は番号の表（$a \cdot n + b$ 番目に、$a$ と $b$ の値）。名前や式と番号の行き来は、計算エンジンの
//! `algebra` がする

/// 有限の代数
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Finite {
    pub n: usize,
    /// $a \land b$・$a \lor b$（`a * n + b` 番目）
    pub meet: Vec<u32>,
    pub join: Vec<u32>,
    pub not: Option<Vec<u32>>,
    pub imp: Option<Vec<u32>>,
    pub zero: Option<u32>,
    pub one: Option<u32>,
    /// 指定値（真とみなす値）か
    pub designated: Vec<bool>,
}

/// 2 つの元の演算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Meet,
    Join,
    Imp,
}

/// 式（文字は番号）
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Var(usize),
    Const(u32),
    Not(Box<Node>),
    Bin(Op, Box<Node>, Box<Node>),
}

/// 調べること
#[derive(Debug, Clone, PartialEq)]
pub enum Goal {
    /// 2 つの値が同じ
    Same(Node, Node),
    /// 値が指定値に入る
    Designated(Node),
}

/// 調べた結果
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// 全部の割り当て（数）で成り立つ
    All(u64),
    /// 最初の反例（文字の番号の順の値）
    Counter(Vec<u32>),
    /// 途中でやめた（調べた割り当ての数。ここまでに反例は無い）
    Partial(u64),
}

/// 途中でやめるかを見る間隔（割り当ての数）
const STEP: u64 = 1024;

impl Finite {
    pub fn meet(&self, a: u32, b: u32) -> u32 {
        self.meet[a as usize * self.n + b as usize]
    }

    pub fn join(&self, a: u32, b: u32) -> u32 {
        self.join[a as usize * self.n + b as usize]
    }

    /// $a \le b$（$a \land b = a$）
    pub fn le(&self, a: u32, b: u32) -> bool {
        self.meet(a, b) == a
    }

    /// 式の値。否定・含意の表が無いのに使えば None
    pub fn value(&self, e: &Node, at: &[u32]) -> Option<u32> {
        Some(match e {
            Node::Var(k) => at[*k],
            Node::Const(c) => *c,
            Node::Not(a) => self.not.as_ref()?[self.value(a, at)? as usize],
            Node::Bin(op, a, b) => {
                let (a, b) = (self.value(a, at)?, self.value(b, at)?);
                match op {
                    Op::Meet => self.meet(a, b),
                    Op::Join => self.join(a, b),
                    Op::Imp => self.imp.as_ref()?[a as usize * self.n + b as usize],
                }
            }
        })
    }

    /// 全部の元の下にある元・上にある元（$0$ と $1$。順序から決める。無ければ None）
    pub fn bounds(&self) -> (Option<u32>, Option<u32>) {
        let all = 0..self.n as u32;
        (all.clone().find(|&z| all.clone().all(|a| self.le(z, a))), all.clone().find(|&o| all.clone().all(|a| self.le(a, o))))
    }

    /// $\{z \mid a \land z \le b\}$ の、順序でいちばん大きい元（無ければ None）
    pub fn residual(&self, a: u32, b: u32) -> Option<u32> {
        let ok = |z: u32| self.le(self.meet(a, z), b);
        let all = 0..self.n as u32;
        let best = all.clone().filter(|&z| ok(z)).reduce(|z, w| if self.le(z, w) { w } else { z })?;
        all.clone().all(|w| !ok(w) || self.le(w, best)).then_some(best)
    }
}

/// 前提が全部指定値に入る割り当てで、結論が成り立つか。割り当ては、先の文字がゆっくり動く順（辞書の順）。
/// `from` 番目から続け、`more()` が偽なら途中で返す。否定・含意の表が無い式は渡さないこと（渡せば反例と答える）
pub fn check(a: &Finite, vars: usize, given: &[Node], goal: &Goal, from: u64, more: &mut dyn FnMut() -> bool) -> Found {
    let n = a.n as u64;
    let total = u32::try_from(vars).ok().and_then(|k| n.checked_pow(k));
    let mut at = vec![0u32; vars];
    let mut rest = from;
    if n > 0 {
        for v in at.iter_mut().rev() {
            *v = (rest % n) as u32;
            rest /= n;
        }
    }
    let inside = |e: &Node, at: &[u32]| a.value(e, at).is_some_and(|v| a.designated[v as usize]);
    let mut k = from;
    while total.is_none_or(|t| k < t) {
        if k > from && k % STEP == 0 && !more() {
            return Found::Partial(k);
        }
        let holds = !given.iter().all(|g| inside(g, &at))
            || match goal {
                Goal::Same(s, t) => a.value(s, &at).is_some_and(|v| Some(v) == a.value(t, &at)),
                Goal::Designated(e) => inside(e, &at),
            };
        if !holds {
            return Found::Counter(at);
        }
        k += 1;
        for v in at.iter_mut().rev() {
            *v += 1;
            if u64::from(*v) < n {
                break;
            }
            *v = 0;
        }
    }
    Found::All(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 数の並び `at` の上の代数（指定値はいちばん大きい元）
    fn on(at: &[u32], meet: impl Fn(u32, u32) -> u32, join: impl Fn(u32, u32) -> u32, not: impl Fn(u32) -> u32) -> Finite {
        let index = |v: u32| at.iter().position(|x| *x == v).expect("台の元") as u32;
        let table = |f: &dyn Fn(u32, u32) -> u32| at.iter().flat_map(|a| at.iter().map(|b| index(f(*a, *b))).collect::<Vec<_>>()).collect();
        let mut a = Finite { n: at.len(), meet: table(&meet), join: table(&join), not: Some(at.iter().map(|x| index(not(*x))).collect()), ..Finite::default() };
        (a.zero, a.one) = a.bounds();
        a.designated = (0..at.len() as u32).map(|k| Some(k) == a.one).collect();
        a
    }

    fn gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    fn divisors(n: u32) -> Finite {
        let at: Vec<u32> = (1..=n).filter(|d| n % d == 0).collect();
        on(&at, gcd, |a, b| a / gcd(a, b) * b, move |a| n / a)
    }

    fn three(designated: [bool; 3]) -> Finite {
        Finite { designated: designated.to_vec(), ..on(&[0, 1, 2], u32::min, u32::max, |a| 2 - a) }
    }

    fn v(k: usize) -> Node {
        Node::Var(k)
    }

    fn not(a: Node) -> Node {
        Node::Not(Box::new(a))
    }

    fn bin(op: Op, a: Node, b: Node) -> Node {
        Node::Bin(op, Box::new(a), Box::new(b))
    }

    fn whole(a: &Finite, vars: usize, given: &[Node], goal: Goal) -> Found {
        check(a, vars, given, &goal, 0, &mut || true)
    }

    #[test]
    fn excluded_middle_depends_on_the_algebra() {
        let e = || bin(Op::Join, v(0), not(v(0)));
        assert_eq!(whole(&three([false, false, true]), 1, &[], Goal::Designated(e())), Found::Counter(vec![1]));
        assert_eq!(whole(&three([false, true, true]), 1, &[], Goal::Designated(e())), Found::All(3));
        let (a, b) = (divisors(30), divisors(36));
        assert_eq!(whole(&a, 1, &[], Goal::Same(e(), Node::Const(a.one.unwrap()))), Found::All(8));
        // 36 の約数 1, 2, 3, … の 2 番目は 2
        assert_eq!(whole(&b, 1, &[], Goal::Same(e(), Node::Const(b.one.unwrap()))), Found::Counter(vec![1]));
    }

    #[test]
    fn consequence_looks_at_the_premises() {
        let both = || bin(Op::Meet, v(0), not(v(0)));
        assert_eq!(whole(&three([false, false, true]), 2, &[both()], Goal::Designated(v(1))), Found::All(9));
        assert_eq!(whole(&three([false, true, true]), 2, &[both()], Goal::Designated(v(1))), Found::Counter(vec![1, 0]));
        // x、¬x∨y から y
        let given = || [v(0), bin(Op::Join, not(v(0)), v(1))];
        assert_eq!(whole(&three([false, true, true]), 2, &given(), Goal::Designated(v(1))), Found::Counter(vec![1, 0]));
        assert_eq!(whole(&three([false, false, true]), 2, &given(), Goal::Designated(v(1))), Found::All(9));
    }

    #[test]
    fn bounds_and_residuals() {
        let a = divisors(36);
        assert_eq!(a.bounds(), (Some(0), Some(8)));
        // 6 ⇒ 2 = 4（1, 2, 3, 4, 6 の 4 番目）、6 ⇒ 1 = 1
        assert_eq!((a.residual(4, 1), a.residual(4, 0)), (Some(3), Some(0)));
        // 30 の約数では ¬a∨b と同じ
        let b = divisors(30);
        for x in 0..8 {
            for y in 0..8 {
                assert_eq!(b.residual(x, y), Some(b.join(b.not.as_ref().unwrap()[x as usize], y)));
            }
        }
    }

    /// 途中でやめて続けても、同じ答え
    #[test]
    fn stops_and_goes_on() {
        let a = divisors(30);
        // x∧(y∨z∨w) = (x∧(y∨z))∨(x∧w): 8⁴ = 4096 組
        let yz = || bin(Op::Join, v(1), v(2));
        let law = Goal::Same(bin(Op::Meet, v(0), bin(Op::Join, yz(), v(3))), bin(Op::Join, bin(Op::Meet, v(0), yz()), bin(Op::Meet, v(0), v(3))));
        let (mut from, mut rounds) = (0, 0);
        loop {
            rounds += 1;
            match check(&a, 4, &[], &law, from, &mut || false) {
                Found::Partial(k) => from = k,
                found => {
                    assert_eq!(found, Found::All(4096));
                    break;
                }
            }
        }
        assert_eq!(rounds, 4);
    }

    #[test]
    fn small_cases() {
        // 台が空なら、文字のある文は 0 組で成り立つ。文字が無ければ 1 組
        assert_eq!(whole(&Finite::default(), 1, &[], Goal::Designated(v(0))), Found::All(0));
        assert_eq!(whole(&three([false, false, true]), 0, &[], Goal::Designated(Node::Const(2))), Found::All(1));
        assert_eq!(whole(&three([false, false, true]), 0, &[], Goal::Designated(Node::Const(1))), Found::Counter(vec![]));
    }
}
