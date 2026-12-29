//! 次数が文字のままの等式（文書 40 の EX7）: $\forall\alpha\in\Lambda^pV,\ \forall\beta\in\Lambda^qV,\ \alpha\wedge\beta=(-1)^{pq}\beta\wedge\alpha$。
//!
//! 両辺を、動く元の積（語）の和に直す。語は、元を決まった順に並べ替えると $(-1)^{\deg\alpha\deg\beta}$ が出るだけなので、係数は次数の偶奇だけで決まる。
//! 奇数次の元は 2 度入ると 0。次数の文字の偶奇の組は有限個なので、全部を調べる:
//!
//! - どの組でも、並べ替えた語の係数の差がすべて 0 → どの次元・どの次数でも真
//! - 0 でない語が残る組があり、その語が 0 でない元（$\alpha=e_1\wedge\cdots$ のように番号の重ならない基底の積）が空間に取れる → 偽（その次数を言う）
//! - 残る語が、次元が足りずにいつも 0 → 真
//!
//! 元 1 つの $\alpha$ は、次数が偶数 $d$ なら、番号の重ならない積の和を取れば $\alpha^{\wedge m}\ne0$（$md\le\dim V$）。係数の体は $\mathbb R,\mathbb Q,\mathbb C$

use std::collections::BTreeMap;

use fieldnum::canonical::Ring;

use super::general::{General, Sort};
use super::read::{Env, Reader};
use super::scalar::{Letter, C};
use super::value::{say, Got, Halt, Kind, Value};
use super::Shown;
use crate::exact::num::{self, Int, Rat};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 動く元の次数: 整数の係数の、次数の文字の多項式
type Degree = C;

/// 係数 × $(-1)^{e}$ × 語（元の番号の並び）
#[derive(Debug, Clone)]
struct Term {
    by: C,
    sign: C,
    word: Vec<usize>,
}

struct Page<'a, 'b> {
    r: &'a Reader<'b>,
    /// 動く元の、名前と次数
    items: Vec<(String, Degree)>,
}

/// 値を試す、次数の文字の上限（偶奇の組は、0 か 1 と 2 で全部出る）
const TOP: usize = 4;

/// 行が、次数が文字のままの元を動かす文なら、その答え
pub(super) fn statement(r: &Reader, t: &Scan) -> Got<Option<Shown>> {
    let n = t.len_tokens();
    let (items, space, (a, b)) = match heads(r, t, n)? {
        Some(x) => x,
        None => return Ok(None),
    };
    r.sure.set(true);
    if r.field.p().is_some() {
        return say("次数が文字のままの等式は、ℝ・ℚ・ℂ の上の空間で答えます");
    }
    let page = Page { r, items };
    let eq: Vec<usize> = (a..b).filter(|k| t.around(*k).iter().all(|o| *o < a) && matches!(t.tok(*k), Some(Tok::Rel(_) | Tok::Sym('≠' | '∈' | '∉' | '⇔' | '⇒')))).collect();
    let [eq] = eq[..] else { return say("次数が文字のままの文は、等式 1 つ（α∧β = (−1)^{pq} β∧α の形）で書いてください") };
    if t.tok(eq) != Some(&Tok::Rel(Rel::Eq)) {
        return say("次数が文字のままの文は、等式で書いてください");
    }
    let (left, right) = (page.sum(t, a, eq)?, page.sum(t, eq + 1, b)?);
    let ring = &r.s.ring;
    let mut all = left;
    all.extend(right.into_iter().map(|x| Term { by: ring.neg(&x.by), ..x }));
    page.answer(all, &space).map(Some)
}

type Heads = (Vec<(String, Degree)>, General, (usize, usize));

/// 頭の ∀α∈Λ^pV … か、`α∈Λ^pV, β∈Λ^qV ⇒ …`。どれかの次数が文字のままのときだけ
fn heads(r: &Reader, t: &Scan, n: usize) -> Got<Option<Heads>> {
    let mut found: Vec<(String, Value)> = Vec::new();
    let mut a = 0;
    if t.tok(0) == Some(&Tok::Op("forall".into())) {
        while t.tok(a) == Some(&Tok::Op("forall".into())) {
            let Some(close) = t.close(a + 1).filter(|e| *e < n) else { return Ok(None) };
            let (Some(Tok::Var(v)), Some(Tok::Sym('∈'))) = (t.tok(a + 2), t.tok(a + 3)) else { return Ok(None) };
            let Ok(s) = r.range(t, a + 4, close, &Env::new()) else { return Ok(None) };
            found.push((v.clone(), s));
            a = close + 1;
            if t.tok(a) == Some(&Tok::Comma) {
                a += 1;
            }
        }
    } else {
        let Some(arrow) = (0..n).find(|k| t.around(*k).is_empty() && t.tok(*k) == Some(&Tok::Sym('⇒'))) else { return Ok(None) };
        // α, β ∈ Λ^pV も
        let mut waiting: Vec<String> = Vec::new();
        let cuts: Vec<usize> = (0..arrow).filter(|k| t.around(*k).is_empty() && matches!(t.tok(*k), Some(Tok::Comma | Tok::Sym('∧')))).chain([arrow]).collect();
        let mut from = 0;
        for c in cuts {
            let Some(Tok::Var(v)) = t.tok(from) else { return Ok(None) };
            waiting.push(v.clone());
            if t.tok(from + 1) == Some(&Tok::Sym('∈')) {
                let Ok(s) = r.range(t, from + 2, c, &Env::new()) else { return Ok(None) };
                found.extend(waiting.drain(..).map(|v| (v, s.clone())));
            } else if c != from + 1 {
                return Ok(None);
            }
            from = c + 1;
        }
        if !waiting.is_empty() {
            return Ok(None);
        }
        a = arrow + 1;
    }
    let mut space: Option<General> = None;
    let mut items = Vec::new();
    let mut letters = false;
    for (v, s) in found {
        let g = match s {
            Value::General(g) => g,
            Value::Space(s) if matches!(s.kind, Kind::Base | Kind::Power(_)) => match General::of(&r.s, &s) {
                Some(g) => g,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        let one = matches!(g.sort, Sort::Base) && r.s.rational(&g.n) == Some(Rat::ONE);
        let degree = match &g.sort {
            // 数 a∈ℝ
            Sort::Base if one => C::default(),
            Sort::Base => r.s.ring.one(),
            Sort::Power(k) => k.clone(),
            _ => return Ok(None),
        };
        letters |= r.s.rational(&degree).is_none() || r.s.rational(&g.n).is_none();
        if !one {
            if space.as_ref().is_some_and(|x| x.n != g.n || x.field != g.field || x.dual != g.dual) {
                return Ok(None);
            }
            space = Some(General { sort: Sort::Base, ..g });
        }
        items.push((v, degree));
    }
    Ok(space.filter(|_| letters).map(|s| (items, s, super::grades::unwrapped(t, a, n))))
}

impl Page<'_, '_> {
    fn sum(&self, t: &Scan, a: usize, b: usize) -> Got<Vec<Term>> {
        let (a, b) = super::grades::unwrapped(t, a, b);
        let mut out = Vec::new();
        let mut from = a;
        let mut minus = false;
        for k in a..=b {
            let own = k == b || t.around(k).iter().all(|o| *o < a) && matches!(t.tok(k), Some(Tok::Plus | Tok::Minus));
            // 積の途中の − (∧ − β) は符号
            if !own || k < b && k > from && matches!(t.tok(k - 1), Some(Tok::Sym('∧') | Tok::Star)) {
                continue;
            }
            if k > from {
                let ring = &self.r.s.ring;
                out.extend(self.product(t, from, k)?.into_iter().map(|x| if minus { Term { by: ring.neg(&x.by), ..x } } else { x }));
                minus = false;
            }
            minus ^= k < b && t.tok(k) == Some(&Tok::Minus);
            from = k + 1;
        }
        Ok(out)
    }

    /// 因子の積（∧・並べて書いた数の倍）
    fn product(&self, t: &Scan, a: usize, b: usize) -> Got<Vec<Term>> {
        let ring = &self.r.s.ring;
        let mut out = vec![Term { by: ring.one(), sign: C::default(), word: Vec::new() }];
        let mut at = a;
        while at < b {
            if matches!(t.tok(at), Some(Tok::Sym('∧') | Tok::Star)) {
                at += 1;
                if t.tok(at) == Some(&Tok::Minus) {
                    out.iter_mut().for_each(|x| x.by = ring.neg(&x.by));
                    at += 1;
                }
                continue;
            }
            let own = self.factor(t, &mut at, b)?;
            let mut next = Vec::new();
            for x in &out {
                for y in &own {
                    next.push(Term { by: ring.mul(&x.by, &y.by), sign: ring.add(&x.sign, &y.sign), word: x.word.iter().chain(&y.word).copied().collect() });
                }
            }
            if next.len() > 256 {
                return Err(Halt::Big);
            }
            out = next;
        }
        Ok(out)
    }

    fn factor(&self, t: &Scan, at: &mut usize, end: usize) -> Got<Vec<Term>> {
        let ring = &self.r.s.ring;
        let from = *at;
        let stop = match t.tok(from) {
            Some(Tok::LParen) => t.close(from).filter(|e| *e < end).ok_or(Halt::Not)? + 1,
            Some(_) => from + 1,
            None => return Err(Halt::Not),
        };
        let raised = t.tok(stop) == Some(&Tok::Caret) && stop < end;
        let close = if raised { t.close(stop + 1).filter(|e| *e < end).ok_or(Halt::Not)? } else { stop };
        // 動く元
        let item = if let Some(Tok::Var(v)) = t.tok(from) { self.items.iter().position(|x| x.0 == *v) } else { None };
        let inside = item.is_some() || t.tok(from) == Some(&Tok::LParen) && (from..stop).any(|k| matches!(t.tok(k), Some(Tok::Var(v)) if self.items.iter().any(|x| x.0 == *v)));
        *at = if raised { close + 1 } else { stop };
        if inside {
            let base = match item {
                Some(k) => vec![Term { by: ring.one(), sign: C::default(), word: vec![k] }],
                None => self.sum(t, from + 1, stop - 1)?,
            };
            if !raised {
                return Ok(base);
            }
            // α^{∧2}
            if t.tok(stop + 2) != Some(&Tok::Sym('∧')) {
                return say("外積のべきは α^{∧2} か α∧α と書いてください");
            }
            let m = self.r.size_at(t, (stop + 3, close), &Env::new(), "べきの数")?;
            let mut out = vec![Term { by: ring.one(), sign: C::default(), word: Vec::new() }];
            for _ in 0..m {
                out = out.iter().flat_map(|x| base.iter().map(move |y| (x, y))).map(|(x, y)| Term { by: ring.mul(&x.by, &y.by), sign: ring.add(&x.sign, &y.sign), word: x.word.iter().chain(&y.word).copied().collect() }).collect();
                if out.len() > 256 {
                    return Err(Halt::Big);
                }
            }
            return Ok(out);
        }
        // (−1)^{pq}
        let number = |a: usize, b: usize| match self.r.range(t, a, b, &Env::new()) {
            Ok(Value::Num(c)) => Some(c),
            _ => None,
        };
        if raised {
            if number(from, stop).and_then(|c| self.r.s.rational(&c)) == Some(Rat::from(Int::from(-1))) {
                let e = number(stop + 2, close).filter(|e| integral(self.r, e)).ok_or_else(|| Halt::Say("(−1) のべきは、次数の文字の整数の式で書いてください".into()))?;
                return Ok(vec![Term { by: ring.one(), sign: e, word: Vec::new() }]);
            }
        }
        match self.r.range(t, from, *at, &Env::new())? {
            Value::Num(c) => {
                // 決めていない名前 1 つを、数と思って掛けない（γ が動く元のつもりなど）。次数の文字は数
                let degrees: Vec<String> = self.r.s.named(&self.items.iter().map(|x| &x.1).collect::<Vec<_>>());
                if let Some(n) = self.r.s.named(&[&c]).iter().find(|n| !degrees.contains(n) && !self.r.sheet.params.contains_key(*n)) {
                    return say(format!("{0} が決まっていません。動く元なら ∀{0}∈Λ^r V を、数なら {0} の値を足してください", screen_name(n)));
                }
                if self.r.s.opaque(&c) {
                    return Err(Halt::Not);
                }
                Ok(vec![Term { by: c, sign: C::default(), word: Vec::new() }])
            }
            _ => say("次数が文字のままの等式の中で使えるのは、動く元と、数・(−1) のべきだけです"),
        }
    }

    fn at(&self, c: &C, names: &[u32], values: &[usize]) -> Option<Rat> {
        let c = names.iter().zip(values).fold(c.clone(), |c, (v, k)| self.r.s.ring.replace(&c, *v, &self.r.s.int(*k as i64)));
        self.r.s.rational(&self.r.s.at_sliders(&c, self.r.sheet.params)?)
    }

    /// 次数の値を決めたときの、並べ替えた語ごとの係数（0 になる語は除く）。負の次数・整数でない次数は None
    fn left(&self, all: &[Term], names: &[u32], values: &[usize], free: Option<usize>) -> Got<Option<BTreeMap<Vec<usize>, Rat>>> {
        let whole = |c: &C| self.at(c, names, values).and_then(|q| num::as_int(&q)).and_then(|n| i64::try_from(n).ok());
        let mut degrees = Vec::new();
        for (_, d) in &self.items {
            match whole(d).filter(|d| *d >= 0) {
                Some(d) => degrees.push(d as usize),
                None => return Ok(None),
            }
        }
        let mut out: BTreeMap<Vec<usize>, Rat> = BTreeMap::new();
        for x in all {
            let (Some(by), Some(e)) = (self.at(&x.by, names, values), whole(&x.sign)) else { return say("係数に、値の決まらない文字があります") };
            // 並べ替え: 入れ替えるたびに、両方の次数が奇数なら −
            let mut word = x.word.clone();
            let mut odd = e.rem_euclid(2) == 1;
            for i in 1..word.len() {
                let mut j = i;
                while j > 0 && word[j - 1] > word[j] {
                    odd ^= degrees[word[j - 1]] % 2 == 1 && degrees[word[j]] % 2 == 1;
                    word.swap(j - 1, j);
                    j -= 1;
                }
            }
            // 奇数次の元が 2 度・次元が足りない
            let twice = word.windows(2).any(|w| w[0] == w[1] && degrees[w[0]] % 2 == 1);
            let total: usize = word.iter().map(|k| degrees[*k]).sum();
            if twice || free.is_some_and(|n| total > n) {
                continue;
            }
            let slot = out.entry(word).or_insert(Rat::ZERO);
            *slot = slot.clone() + if odd { -by } else { by };
        }
        out.retain(|_, q| !q.is_zero());
        Ok(Some(out))
    }

    fn answer(&self, all: Vec<Term>, space: &General) -> Got<Shown> {
        let s = &self.r.s;
        let refs: Vec<&C> = self.items.iter().map(|x| &x.1).chain(all.iter().flat_map(|x| [&x.by, &x.sign])).collect();
        // 次数の文字（スライダーは今の値）
        let mut names: Vec<u32> = refs.iter().flat_map(|c| c.letters()).filter(|v| !matches!(s.name(*v), Letter::Named(n) if self.r.sheet.params.contains_key(&n))).collect();
        names.sort_unstable();
        names.dedup();
        if names.len() > 4 {
            return Err(Halt::Big);
        }
        // 係数に次数の文字がそのまま入る等式（α∧β = p β∧α）は、偶奇だけでは決まらない
        let plain = all.iter().all(|x| x.by.letters().iter().all(|v| !names.contains(v)));
        let size = s.rational(&s.at_sliders(&space.n, self.r.sheet.params).unwrap_or_default()).and_then(|q| num::as_int(&q)).and_then(|n| usize::try_from(n).ok()).filter(|_| s.named(&[&space.n]).iter().all(|n| self.r.sheet.params.contains_key(n)));
        // 次元が数なら、それより大きい次数の空間は 0 だけ。全部の次数を調べれば足りる
        let own = |k: usize| self.items.iter().any(|x| x.1 == s.ring.letter(names[k]));
        let every = size.is_some_and(|n| n <= 6) && (0..names.len()).all(own);
        let top = size.filter(|_| every).map_or(TOP, |n| n);
        let count = (top + 1).pow(names.len() as u32);
        let list: Vec<String> = names.iter().map(|v| if let Letter::Named(n) = s.name(*v) { screen_name(&n) } else { "?".into() }).collect();
        let mut values: Vec<Vec<usize>> = (0..count).map(|c| (0..names.len()).map(|k| c / (top + 1).pow(k as u32) % (top + 1)).collect()).collect();
        // 読みやすい反例から（どれも 1 以上で小さいもの）
        values.sort_by_key(|w| w.iter().map(|k| if *k == 0 { 3 } else { *k }).sum::<usize>());
        // 偶奇だけで決まるのは、次数が整数の係数の式のとき。偶奇の組すべてを、実際に試したか
        let mut general = plain && self.items.iter().all(|x| integral(self.r, &x.1));
        let mut seen = std::collections::BTreeSet::new();
        for w in &values {
            // 次元の決まっていない空間では、大きい次元を取れる
            let Some(left) = self.left(&all, &names, w, size)? else { continue };
            seen.insert(w.iter().map(|k| k % 2).collect::<Vec<_>>());
            if let Some((word, q)) = left.iter().next() {
                let mut place: Vec<String> = list.iter().zip(w).map(|(n, k)| format!("{n} = {k}")).collect();
                if size.is_none() {
                    let degrees: usize = word.iter().map(|k| self.at(&self.items[*k].1, &names, w).and_then(|q| num::as_int(&q)).and_then(|n| usize::try_from(n).ok()).unwrap_or(0)).sum();
                    if let [n] = s.named(&[&space.n]).as_slice() {
                        place.push(format!("{} ≧ {degrees}", screen_name(n)));
                    }
                }
                let word = word.iter().map(|k| screen_name(&self.items[*k].0)).collect::<Vec<_>>().join("∧");
                let gap = if *q == Rat::ONE { word } else if word.is_empty() { super::say::Style::Plain.rat(q) } else { format!("{} {word}", super::say::Style::Plain.rat(q)) };
                return Ok(Shown { kind: format!("成り立たない（偽）。{} のとき、差（左 − 右）が {gap} になり、0 でない元がある", place.join(", ")), ..Shown::default() });
            }
            // 次元が足りずに 0 になった語があるなら、偶奇だけの証明ではない
            general &= size.is_none() || self.left(&all, &names, w, None)?.is_some_and(|x| x.is_empty());
        }
        let items = self.items.iter().map(|x| screen_name(&x.0)).collect::<Vec<_>>().join(", ");
        let degrees = if list.is_empty() { String::new() } else { format!("どの 0 以上の整数 {} でも、", list.join(", ")) };
        let text = format!("成り立つ（真）。{degrees}どの {items} でも");
        let sliders: Vec<String> = s.named(&refs).into_iter().filter(|n| self.r.sheet.params.contains_key(n)).collect();
        let now = |mut notes: Vec<String>| {
            if !sliders.is_empty() {
                notes.push(format!("{} は、スライダーの今の値で調べた", sliders.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ")));
            }
            Shown { kind: text.clone(), notes, uses: sliders.clone(), ..Shown::default() }
        };
        if general && seen.len() == 1 << names.len() {
            let note = "並べ替えの符号は、奇数次の元どうしを入れ替えるときだけ −。次数の偶奇の組をすべて調べた".to_string();
            return Ok(now(vec![note]));
        }
        if every {
            return Ok(now(vec![format!("{0} 次元なので、次数 0〜{0} をすべて調べた（それより上の次数の元は 0 だけ）", size.unwrap_or(0))]));
        }
        say("真か偽か、この方法では決められません（小さい次数では合っていますが、どの次数でもとは示せません）")
    }
}

/// 整数の係数の多項式か（(−1) のべきの指数）。$pq$・$p+q$・$\frac{p(p-1)}2$ のうち、分数の係数のものは断る
fn integral(r: &Reader, c: &C) -> bool {
    !r.s.opaque(c) && c.terms.values().all(|q| num::as_int(q).is_some())
}
