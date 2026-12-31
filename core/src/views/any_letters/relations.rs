//! 決めていない関係の、合成と逆の文: $(S\circ R)^{-1}=R^{-1}\circ S^{-1}$・$T\circ(S\circ R)=(T\circ S)\circ R$・
//! $R\circ(S\cap T)\subseteq(R\circ S)\cap(R\circ T)$。
//!
//! ∘・逆・∩・∪ だけの式は、「点 $a$ から $b$ へ、この矢印の図がある」という図の並びになる。$P\subseteq Q$ がどの関係でも成り立つのは、$P$ の図のどれにも、
//! $Q$ の図のどれかを（両端を動かさずに、矢印を保って）写せるときで、そのときだけ。写せない図は、そのまま反例の関係になる

use super::words::{shown, T};
use super::Found;

/// 矢印の図: 点 0 から点 1 へ。`edges` は（元・関係の番号・先）
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    points: usize,
    edges: Vec<(usize, usize, usize)>,
}

/// 図の数・点の数の目安
const SHAPES: usize = 32;

impl Shape {
    /// 両端を p・q に、中の点を新しい番号にして足す
    fn add(&mut self, other: &Shape, p: usize, q: usize) {
        let from = self.points;
        let put = |k: usize| match k {
            0 => p,
            1 => q,
            k => from + k - 2,
        };
        self.edges.extend(other.edges.iter().map(|(a, r, b)| (put(*a), *r, put(*b))));
        self.points += other.points - 2;
    }

    /// この図を `into` へ、両端を動かさずに写せるか
    fn maps(&self, into: &Shape) -> bool {
        fn go(s: &Shape, into: &Shape, at: &mut Vec<Option<usize>>, k: usize) -> bool {
            let Some((a, r, b)) = s.edges.get(k) else { return true };
            into.edges.iter().filter(|e| e.1 == *r).any(|e| {
                let before = at.clone();
                let ok = [(a, e.0), (b, e.2)].into_iter().all(|(p, v)| *at[*p].get_or_insert(v) == v);
                if ok && go(s, into, at, k + 1) {
                    return true;
                }
                *at = before;
                false
            })
        }
        let mut at = vec![None; self.points];
        (at[0], at[1]) = (Some(0), Some(1));
        go(self, into, &mut at, 0)
    }
}

struct Page<'a> {
    t: &'a [T],
    at: usize,
    known: &'a dyn Fn(&str) -> bool,
    names: Vec<String>,
    /// ∘ か逆を使ったか
    worked: bool,
}

impl Page<'_> {
    fn sign(&mut self, c: char) -> bool {
        let yes = self.t.get(self.at) == Some(&T::Sign(c));
        self.at += usize::from(yes);
        yes
    }

    fn join(&mut self) -> Option<Vec<Shape>> {
        let mut a = self.meet()?;
        while self.sign('∪') {
            a.extend(self.meet()?);
        }
        (a.len() <= SHAPES).then_some(a)
    }

    fn meet(&mut self) -> Option<Vec<Shape>> {
        let mut a = self.chain()?;
        while self.sign('∩') {
            let b = self.chain()?;
            a = pairs(&a, &b, |x, y| {
                let mut s = x.clone();
                s.add(y, 0, 1);
                s
            })?;
        }
        Some(a)
    }

    /// S∘R は、R で行ってから S で行く
    fn chain(&mut self) -> Option<Vec<Shape>> {
        let mut a = self.post()?;
        while self.sign('∘') {
            self.worked = true;
            let b = self.post()?;
            a = pairs(&a, &b, |s, r| {
                let mut out = Shape { points: 3, edges: Vec::new() };
                out.add(r, 0, 2);
                out.add(s, 2, 1);
                out
            })?;
        }
        Some(a)
    }

    fn post(&mut self) -> Option<Vec<Shape>> {
        let t = self.t.get(self.at)?.clone();
        self.at += 1;
        let mut a = match t {
            T::Name(n) if n.starts_with(|c: char| c.is_ascii_uppercase()) && !(self.known)(&n) => {
                let k = self.names.iter().position(|m| *m == n).unwrap_or_else(|| {
                    self.names.push(n);
                    self.names.len() - 1
                });
                vec![Shape { points: 2, edges: vec![(0, k, 1)] }]
            }
            T::Sign('(') => {
                let a = self.join()?;
                self.sign(')').then_some(a)?
            }
            _ => return None,
        };
        while self.t.get(self.at) == Some(&T::Inverse) {
            self.at += 1;
            self.worked = true;
            let turn = |k: usize| if k < 2 { 1 - k } else { k };
            a.iter_mut().for_each(|s| s.edges.iter_mut().for_each(|e| *e = (turn(e.0), e.1, turn(e.2))));
        }
        Some(a)
    }
}

fn pairs(a: &[Shape], b: &[Shape], f: impl Fn(&Shape, &Shape) -> Shape) -> Option<Vec<Shape>> {
    (a.len() * b.len() <= SHAPES).then(|| a.iter().flat_map(|x| b.iter().map(|y| f(x, y)).collect::<Vec<_>>()).collect())
}

/// `a` ⊆ `b` を破る図
fn outside<'a>(a: &'a [Shape], b: &[Shape]) -> Option<&'a Shape> {
    a.iter().find(|s| !b.iter().any(|t| t.maps(s)))
}

/// 行の答え。関係の文字の ∘・逆の文でなければ None
pub(super) fn answer(t: &[T], known: &dyn Fn(&str) -> bool) -> Option<Found> {
    let mut page = Page { t, at: 0, known, names: Vec::new(), worked: false };
    let a = page.join()?;
    let Some(T::Sign(c @ ('=' | '⊆' | '⊂' | '⊇' | '⊃'))) = t.get(page.at).cloned() else { return None };
    page.at += 1;
    let b = page.join()?;
    if page.at != t.len() || !page.worked {
        return None;
    }
    // S = R∘R は、新しい関係 S の定義。R∘R = R・R = R⁻¹ は、R についての条件（どの R でもの文ではない）
    let letter = |s: &[Shape]| s.len() == 1 && s[0].edges.len() == 1 && s[0].edges[0].0 == 0;
    if c == '=' && letter(&a) && !b.iter().any(|s| s.edges.iter().any(|e| e.1 == a[0].edges[0].1)) {
        return None;
    }
    let broken = match c {
        '=' => outside(&a, &b).map(|s| (s, true)).or_else(|| outside(&b, &a).map(|s| (s, false))),
        '⊆' | '⊂' => outside(&a, &b).map(|s| (s, true)),
        _ => outside(&b, &a).map(|s| (s, false)),
    };
    let mut notes = Vec::new();
    if let Some((s, left)) = broken {
        let list = |k: usize| {
            let v: Vec<String> = s.edges.iter().filter(|e| e.1 == k).map(|e| format!("({}, {})", e.0 + 1, e.2 + 1)).collect();
            if v.is_empty() { "∅".to_string() } else { format!("{{{}}}", v.join(", ")) }
        };
        let own = page.names.iter().enumerate().map(|(k, n)| format!("{} = {}", shown(n), list(k))).collect::<Vec<_>>().join("、");
        notes.push(format!("反例: {own} のとき、(1, 2) は{}だけに入る", if left { "左辺" } else { "右辺" }));
    } else {
        notes.push("両辺を矢印の図にして、片方の図がもう片方の中にいつも見つかることを確かめました（証明）".into());
    }
    notes.push("関係の合成 S∘R は、写像の合成と同じく、右の R を先に使います".into());
    let names = page.names.iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ");
    Some(Found { truth: Some(broken.is_none()), every: format!("どの関係 {names} でも"), notes })
}
