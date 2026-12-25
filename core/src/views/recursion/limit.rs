//! 段の終わりの無い共通部分 $C=\bigcap_nC_n$・合併 $\bigcup_nC_n$（文書 42 の ST9）を、段の式から厳密に。
//!
//! 段の行が、縮める 1 次の写像 $f_i(x)=a_ix+b_i$（$|a_i|<1$。係数は有理数）の有限個の合併 $C_{n+1}=\bigcup_if_i(C_n)$ のとき（[`system`]）:
//!
//! - **有理数の所属**（[`decide`]）: $x\in C_n$ は「$x$ から逆の写像 $f_i^{-1}$ を $n$ 回たどって、初めの段に着ける」こと。どの $f_i$ も
//!   区間 $[-R,R]$ をその中へ写すように $R$ を取ると、外へ出た点は戻らない。$n$ 回でたどり着く点の集まり $S_n$ を順に作り、同じ集まりが
//!   もう一度出れば、その先はくり返しなので、全部の段について決まる。割る数だけの係数なら分母は増えないので、必ず有限個で終わる
//! - 途中までの段を調べただけの答えは出さない。集まりが多くなりすぎれば None（今までの道が「決められません」と言う）
//! - **極限の集合**（[`Attractor`]）: 初めの段が閉じた有界な集合で、段が縮んでいけば、$\bigcap_nC_n$ は $A=\bigcup_if_i(A)$ となるただ 1 つの
//!   空でないコンパクト集合。両端・長さ・区間になるか・1 次式の和 $\alpha A+\beta A+\gamma$（$f_i$ の縮める比が 1 つのとき）が、写像だけから決まる
//!
//! 行の読み方は `views/unbounded/stages.rs`、名前 $C$ を段の式に開くのは `textbook/unbounded.rs`

use std::collections::{BTreeMap, BTreeSet};

use super::{index, is_letter, level, spans, starts, tokens, Num, Pieces, Recursion, Seg};
use crate::exact::num::Rat;
use dashu::base::BitTest;
use crate::parser::{BinOp, Expr, SetE, Tok};
use crate::views::set_of_sets::{bare, braced, split};
use crate::views::setmath::shape;

/// 段を写像に直すときの、前の段の代わりの文字（利用者は打てない）
const HOLE: &str = "limǀhole";
/// たどる点の数・回数の限り（超えたら、決められない）
const POINTS: usize = 4_000;
const ROUNDS: usize = 20_000;

/// 1 次の写像 $ax+b$
pub(crate) type Map = (Rat, Rat);

fn at(m: &Map, x: &Rat) -> Rat {
    &m.0 * x + &m.1
}

fn back(m: &Map, x: &Rat) -> Rat {
    (x - &m.1) / &m.0
}

fn size(q: &Rat) -> Rat {
    if *q < Rat::ZERO { -q.clone() } else { q.clone() }
}

/// 分数の文（説明用）
pub(crate) fn shown(q: &Rat) -> String {
    let t = if q.denominator().is_one() { q.numerator().to_string() } else { format!("{}/{}", q.numerator(), q.denominator()) };
    t.replace('-', "−")
}

/// 計算エンジンの数に
pub(crate) fn num(q: &Rat) -> Num {
    let ratio = |a: f64, b: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Num(a)), Box::new(Expr::Num(b)));
    let (a, b) = (q.numerator().to_f64().value(), q.denominator().to_f64().value());
    Num::new(ratio(a, b), q.to_f64().value(), Some(crate::groebner::Rat(q.clone())))
}

/// 数の、丸める前の有理数の値
pub(crate) fn exact(n: &Num) -> Option<Rat> {
    n.q.as_ref().map(|q| q.0.clone())
}

/// 段の行を分けたもの
pub(crate) struct System {
    maps: Vec<Map>,
    /// 前の段によらない部分 $K$
    fixed: Vec<Seg>,
    start: Vec<Seg>,
    first: i64,
}

/// 文の中の前の段 `C_(n)` を [`HOLE`] に。返すのは、書き換えた文と、あった数（ほかの段・番号の文字だけの所があれば None）
fn holed(text: &str, r: &Recursion) -> Option<(String, usize)> {
    let toks = tokens(text)?;
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut from, mut found) = (String::new(), 0, 0);
    let mut k = 0;
    while k < toks.len() {
        if toks[k].tok == Tok::Var(r.name.clone()) && toks.get(k + 1).is_some_and(|t| t.tok == Tok::Sub) {
            let (l, s, end) = index(&toks, k + 2)?;
            if l != r.letter || s != r.shift - 1 {
                return None;
            }
            out.extend(&chars[from..toks[k].pos]);
            out.push_str(&format!("{{{HOLE}}}"));
            from = toks[end - 1].pos + 1;
            found += 1;
            k = end;
            continue;
        }
        if is_letter(&toks[k].tok, &r.letter) {
            return None;
        }
        k += 1;
    }
    out.extend(&chars[from.min(chars.len())..]);
    Some((out, found))
}

/// 1 次式 `e` の、文字ごとの係数と定数（どれも有理数のとき）
fn linear(e: &Expr, vars: &[String]) -> Option<(Vec<Rat>, Rat)> {
    if !vars.iter().any(|v| e.uses_var(v)) {
        return Some((vec![Rat::ZERO; vars.len()], exact(&crate::views::setmath::number(e)?)?));
    }
    let scaled = |(v, c): (Vec<Rat>, Rat), k: &Rat| (v.iter().map(|x| x * k).collect::<Vec<_>>(), c * k);
    let constant = |(v, c): (Vec<Rat>, Rat)| v.iter().all(|x| *x == Rat::ZERO).then_some(c);
    match e {
        Expr::Var(v) => {
            let k = vars.iter().position(|w| w == v)?;
            Some(((0..vars.len()).map(|j| if j == k { Rat::ONE } else { Rat::ZERO }).collect(), Rat::ZERO))
        }
        Expr::Neg(a) => Some(scaled(linear(a, vars)?, &Rat::from(-1))),
        Expr::Bin(op, a, b) => {
            let (p, q) = (linear(a, vars)?, linear(b, vars)?);
            match op {
                BinOp::Add | BinOp::Sub => {
                    let q = if *op == BinOp::Sub { scaled(q, &Rat::from(-1)) } else { q };
                    Some((p.0.iter().zip(&q.0).map(|(x, y)| x + y).collect(), p.1 + q.1))
                }
                BinOp::Mul => match constant(p.clone()) {
                    Some(c) => Some(scaled(q, &c)),
                    None => constant(q).map(|c| scaled(p, &c)),
                },
                BinOp::Div => constant(q).filter(|c| *c != Rat::ZERO).map(|c| scaled(p, &(Rat::ONE / c))),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 文字 `vars` の 1 次式の文の、係数と定数
fn linear_text(text: &str, vars: &[String]) -> Option<(Vec<Rat>, Rat)> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    linear(&crate::expand::expand(&e, &crate::expand::sliders()).ok()?, vars)
}

/// 前の段が 1 つだけ入った部分の、写像
fn map_of(text: &str) -> Option<Map> {
    let t = bare(text);
    let (value, var) = match braced(t) {
        // {f(x) ∣ x ∈ C_n}
        Some(inner) => {
            let [head, cond] = split(inner, |c| c == '∣')[..] else { return None };
            let (v, from) = bare(cond).split_once('∈')?;
            let v = v.trim();
            if bare(from) != format!("{{{HOLE}}}") || v.chars().count() != 1 {
                return None;
            }
            (head.to_string(), v.to_string())
        }
        None => (t.to_string(), HOLE.to_string()),
    };
    let (a, b) = linear_text(&value, &[var])?;
    let a = a.into_iter().next()?;
    (a != Rat::ZERO && size(&a) < Rat::ONE).then_some((a, b))
}

/// 有理数の、有界な区間の並びか
fn bounded(v: &[Seg]) -> bool {
    v.iter().all(|s| [&s.lo, &s.hi].iter().all(|e| e.as_ref().is_some_and(|e| e.0.q.is_some())))
}

fn moved(v: &[Seg], m: &Map) -> Vec<Seg> {
    v.iter().map(|s| s.moved(&num(&m.0), &num(&m.1))).collect()
}

fn same(a: &[Seg], b: &[Seg]) -> bool {
    shape::within(a, b) && shape::within(b, a)
}

/// 段の行を、縮める 1 次の写像の合併と読む（読めなければ None）
pub(crate) fn system(r: &Recursion) -> Option<System> {
    let defs = crate::expand::current_defs();
    let first = starts(&r.name, &defs.views.lines());
    if first.len() != 1 {
        return None;
    }
    let first = *first.keys().next()?;
    let (mut maps, mut fixed) = (Vec::new(), Vec::new());
    for piece in split(bare(&r.right), |c| c == '∪') {
        match holed(piece, r)? {
            (t, 0) => fixed.extend(spans(&crate::views::setmath::read(&t).ok()?, 0)?),
            (t, 1) => {
                let m = map_of(&t)?;
                if !maps.contains(&m) {
                    maps.push(m);
                }
            }
            _ => return None,
        }
    }
    let stage = |k: i64| match &level(r, k).ok()?.pieces {
        Pieces::Line(v) => Some(v.to_vec()),
        _ => None,
    };
    let start = stage(first)?;
    if maps.is_empty() || !bounded(&start) || !bounded(&fixed) {
        return None;
    }
    // 読み違えていないか: 次の段が、今までの道の計算と同じ
    let next: Vec<Seg> = maps.iter().flat_map(|m| moved(&start, m)).chain(fixed.iter().cloned()).collect();
    same(&shape::merged(next), &stage(first + 1)?).then_some(System { maps, fixed, start, first })
}

/// 区間の並びに、有理数が入るか
fn holds(v: &[Seg], x: &Rat) -> bool {
    let end = |e: &Option<(Num, bool)>| e.as_ref().and_then(|(n, open)| Some((exact(n)?, *open)));
    v.iter().any(|s| {
        let (Some((lo, lo_open)), Some((hi, hi_open))) = (end(&s.lo), end(&s.hi)) else { return false };
        (if lo_open { lo < *x } else { lo <= *x }) && (if hi_open { *x < hi } else { *x <= hi })
    })
}

/// 所属の答えと、その理由（決まった段か、くり返しの道）
pub(crate) struct Verdict {
    pub inside: bool,
    pub stage: Option<i64>,
    pub why: String,
}

impl System {
    /// どの写像も中へ写す区間 $[-R,R]$ の $R$（初めの段と $K$ も入る）
    fn reach(&self) -> Option<Rat> {
        let ends = self.start.iter().chain(&self.fixed).flat_map(|s| [&s.lo, &s.hi]).flatten().filter_map(|e| exact(&e.0)).map(|q| size(&q));
        let own = self.maps.iter().map(|(a, b)| size(b) / (Rat::ONE - size(a)));
        ends.chain(own).max()
    }

    /// `from` 番から `step` ずつの段の ⋂（`or` なら ⋃）に、`x` が入るか
    pub(crate) fn member(&self, x: &Rat, or: bool, from: i64, step: i64) -> Option<Verdict> {
        let r = self.reach()?;
        let mut now: BTreeSet<Rat> = BTreeSet::from([x.clone()]);
        now.retain(|y| size(y) <= r);
        // たどる途中で K に入ったか（その後の段には、いつも入る）
        let mut caught = false;
        let mut seen: BTreeMap<(BTreeSet<Rat>, bool, i64), i64> = BTreeMap::new();
        let mut total = 0;
        for k in 0..ROUNDS as i64 {
            let stage = self.first + k;
            let asked = stage >= from && (stage - from) % step == 0;
            if stage >= from {
                let key = (now.clone(), caught, (stage - from) % step);
                if seen.contains_key(&key) {
                    let why = match (or, self.cycle(x)) {
                        (false, Some(path)) if !caught => format!("逆の写像でたどると {path} とくり返すので、どの段にも入ります"),
                        (false, _) => "逆の写像でたどった点がくり返しになり、どの段にも入ることが分かります".into(),
                        (true, _) => "逆の写像でたどった点がくり返しになり、どの段にも入らないことが分かります".to_string(),
                    };
                    return Some(Verdict { inside: !or, stage: None, why });
                }
                seen.insert(key, k);
            }
            let inside = caught || now.iter().any(|y| holds(&self.start, y));
            if asked && inside == or {
                return Some(Verdict { inside: or, stage: Some(stage), why: String::new() });
            }
            caught |= now.iter().any(|y| holds(&self.fixed, y));
            now = now.iter().flat_map(|y| self.maps.iter().map(move |m| back(m, y))).filter(|y| size(y) <= r).collect();
            total += now.len().max(1);
            if now.len() > POINTS || total > 50 * POINTS || now.iter().any(|y| y.denominator().bit_len() > 512) {
                return None;
            }
        }
        None
    }

    /// 初めの段の中だけを逆にたどって、くり返しになる道の文 `1/4 → 3/4 → 1/4`
    fn cycle(&self, x: &Rat) -> Option<String> {
        fn walk(s: &System, path: &mut Vec<Rat>, dead: &mut BTreeSet<Rat>) -> bool {
            let y = path.last().cloned().unwrap_or(Rat::ZERO);
            if path[..path.len() - 1].contains(&y) {
                return true;
            }
            if path.len() > 200 || dead.contains(&y) || !holds(&s.start, &y) {
                return false;
            }
            for m in &s.maps {
                path.push(back(m, &y));
                if walk(s, path, dead) {
                    return true;
                }
                path.pop();
            }
            dead.insert(y);
            false
        }
        let mut path = vec![x.clone()];
        if !walk(self, &mut path, &mut BTreeSet::new()) {
            return None;
        }
        const SHOWN: usize = 7;
        let list: Vec<String> = path.iter().take(SHOWN).map(shown).collect();
        Some(format!("{}{}", list.join(" → "), if path.len() > SHOWN { " → …" } else { "" }))
    }

    /// 極限の集合（初めの段が閉じた有界な集合で、段が縮んでいくとき）
    pub(crate) fn attractor(&self) -> Option<Attractor> {
        let closed = self.start.iter().all(|s| [&s.lo, &s.hi].iter().all(|e| e.as_ref().is_some_and(|e| !e.1)));
        let next: Vec<Seg> = self.maps.iter().flat_map(|m| moved(&self.start, m)).collect();
        (self.fixed.is_empty() && closed && !self.start.is_empty() && shape::within(&next, &self.start)).then(|| Attractor::new(self.maps.clone()))
    }

    /// 段の長さの、1 段ごとの比（写した区間が重ならないとき）
    pub(crate) fn rate(&self) -> Option<Rat> {
        let parts: Vec<Vec<Seg>> = self.maps.iter().map(|m| moved(&self.start, m)).collect();
        let thin = |v: Vec<Seg>| v.iter().all(|s| s.as_point().is_some());
        let apart = (0..parts.len()).all(|j| (0..j).all(|i| thin(shape::common(&parts[i], &parts[j]))));
        apart.then(|| self.maps.iter().fold(Rat::ZERO, |s, m| s + size(&m.0)))
    }

    /// 初めの段の長さ
    pub(crate) fn length(&self) -> Option<Rat> {
        self.start.iter().try_fold(Rat::ZERO, |sum, s| Some(sum + exact(&s.hi.as_ref()?.0)? - exact(&s.lo.as_ref()?.0)?))
    }
}

/// 段の ⋂・⋃ の、番号の段の集合（`limits::stages` の返すもの）
pub(crate) struct Stages {
    pub or: bool,
    pub from: i64,
    pub step: i64,
    pub recursion: std::rc::Rc<Recursion>,
}

/// 番号 `n` で並べた集合 `set` が、漸化式の段 $C_n$ そのものなら、その漸化式
pub(crate) fn stage_of(n: &str, set: &SetE) -> Option<std::rc::Rc<Recursion>> {
    let SetE::Class(index, name) = set else { return None };
    (super::carrier(name) && **index == Expr::Var(n.into())).then(|| super::held(name)).flatten()
}

/// 点 `p` が、終わりの無い ⋂・⋃ に入るか（有理数で、段の行が読めるとき。理由は注に）
pub(crate) fn decide(p: &Expr, s: &Stages) -> Option<bool> {
    let x = exact(&crate::views::setmath::number(p)?)?;
    let v = system(&s.recursion)?.member(&x, s.or, s.from, s.step)?;
    crate::expand::add_note(&match v.stage {
        Some(k) => format!("{} は {} に入{}", shown(&x), s.recursion.shown(k), if v.inside { "ります" } else { "りません" }),
        None => format!("{}: {}", shown(&x), v.why),
    });
    Some(v.inside)
}

/// 段の ⋂ の長さ（決まるときだけ）
pub(crate) fn size_of(s: &SetE) -> Option<Num> {
    let s = crate::views::limits::stages(s).filter(|s| !s.or)?;
    let sys = system(&s.recursion)?;
    let len = sys.attractor()?.length()?;
    if let Some(q) = sys.rate().filter(|q| len == Rat::ZERO && *q < Rat::ONE) {
        crate::expand::add_note(&format!("段の長さは 1 段ごとに {} 倍で、0 に近づきます", shown(&q)));
    }
    Some(num(&len))
}

// ---------------------------------------------------------------------------
// 極限の集合
// ---------------------------------------------------------------------------

/// $A=\bigcup_if_i(A)$ となる、ただ 1 つの空でないコンパクト集合
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Attractor {
    maps: Vec<Map>,
}

impl Attractor {
    fn new(mut maps: Vec<Map>) -> Attractor {
        maps.sort();
        maps.dedup();
        Attractor { maps }
    }

    /// 両端
    pub(crate) fn hull(&self) -> Option<(Rat, Rat)> {
        // 端を写す写像の組を選び直して、変わらなくなるまで（端の式は 1 次の連立方程式）
        let (mut lo, mut hi) = (Rat::ZERO, Rat::ZERO);
        let low = |lo: &Rat, hi: &Rat| self.maps.iter().min_by_key(|m| at(m, if m.0 > Rat::ZERO { lo } else { hi })).cloned();
        let high = |lo: &Rat, hi: &Rat| self.maps.iter().max_by_key(|m| at(m, if m.0 > Rat::ZERO { hi } else { lo })).cloned();
        for _ in 0..200 {
            let (p, q) = (low(&lo, &hi)?, high(&lo, &hi)?);
            // lo = a·(lo か hi) + b、hi = c·(hi か lo) + d
            let (l, h) = match (p.0 > Rat::ZERO, q.0 > Rat::ZERO) {
                (true, true) => (&p.1 / (Rat::ONE - &p.0), &q.1 / (Rat::ONE - &q.0)),
                (true, false) => {
                    let l = &p.1 / (Rat::ONE - &p.0);
                    (l.clone(), at(&q, &l))
                }
                (false, true) => {
                    let h = &q.1 / (Rat::ONE - &q.0);
                    (at(&p, &h), h)
                }
                (false, false) => {
                    let l = (&p.0 * &q.1 + &p.1) / (Rat::ONE - &p.0 * &q.0);
                    (l.clone(), at(&q, &l))
                }
            };
            if l == lo && h == hi {
                return Some((lo, hi));
            }
            (lo, hi) = (l, h);
        }
        None
    }

    fn whole_hull(&self) -> Option<Vec<Seg>> {
        let (lo, hi) = self.hull()?;
        Some(vec![Seg { lo: Some((num(&lo), false)), hi: Some((num(&hi), false)) }])
    }

    /// 区間か 1 点なら、その区間（$[\min,\max]$ を写した区間の合併が、すき間なく $[\min,\max]$ になるとき、そのときだけ）
    pub(crate) fn interval(&self) -> Option<Vec<Seg>> {
        let h = self.whole_hull()?;
        let next: Vec<Seg> = self.maps.iter().flat_map(|m| moved(&h, m)).collect();
        shape::within(&h, &next).then_some(h)
    }

    /// 長さ（区間なら両端の差。縮める比の和が 1 より小さければ 0。ほかは分からない）
    pub(crate) fn length(&self) -> Option<Rat> {
        if self.interval().is_some() {
            return self.hull().map(|(lo, hi)| hi - lo);
        }
        (self.maps.iter().fold(Rat::ZERO, |s, m| s + size(&m.0)) < Rat::ONE).then_some(Rat::ZERO)
    }

    /// 有理数が入るか
    pub(crate) fn has(&self, x: &Rat) -> Option<bool> {
        let start = self.whole_hull()?;
        System { maps: self.maps.clone(), fixed: Vec::new(), start, first: 0 }.member(x, false, 0, 1).map(|v| v.inside)
    }

    /// $\alpha A+\beta$（$\alpha\ne0$）
    fn placed(&self, alpha: &Rat, beta: &Rat) -> Attractor {
        // g∘f∘g⁻¹: x ↦ a x + αb + β(1 − a)
        Attractor::new(self.maps.iter().map(|(a, b)| (a.clone(), alpha * b + beta * (Rat::ONE - a))).collect())
    }

    /// $\sum_k\alpha_kA_k+\gamma$。2 つ以上の和は、全部の写像の縮める比が同じときだけ（和もまた、写像の合併で決まる）
    fn sum(parts: &[(Rat, Attractor)], gamma: &Rat) -> Option<Attractor> {
        let parts: Vec<Attractor> = parts.iter().filter(|p| p.0 != Rat::ZERO).map(|(c, a)| a.placed(c, &Rat::ZERO)).collect();
        let [first, rest @ ..] = parts.as_slice() else { return None };
        let a = first.maps[0].0.clone();
        if !rest.is_empty() && parts.iter().any(|p| p.maps.iter().any(|m| m.0 != a)) {
            return None;
        }
        let mut maps = first.maps.clone();
        for p in rest {
            maps = maps.iter().flat_map(|m| p.maps.iter().map(move |n| (m.0.clone(), &m.1 + &n.1))).collect::<BTreeSet<_>>().into_iter().collect();
            if maps.len() > 2_000 {
                return None;
            }
        }
        Some(Attractor::new(maps).placed(&Rat::ONE, gamma))
    }

    /// 写した部分 $f_i(A)$ の全部
    fn parts(&self) -> Vec<Attractor> {
        self.maps.iter().map(|(a, b)| self.placed(a, b)).collect()
    }

    /// $k$ 段まで写した区間の合併（$A$ を含む）
    fn cover(&self, k: usize) -> Option<Vec<Seg>> {
        const MOST: usize = 5_000;
        let mut v = self.whole_hull()?;
        for _ in 0..k {
            if v.len() * self.maps.len() > MOST {
                return None;
            }
            v = shape::merged(self.maps.iter().flat_map(|m| moved(&v, m)).collect());
        }
        Some(v)
    }

    /// $A$ の点をいくつか（両端と、それを写した点）
    fn samples(&self) -> Vec<Rat> {
        let Some((lo, hi)) = self.hull() else { return Vec::new() };
        let mut v = BTreeSet::from([lo, hi]);
        while v.len() < 60 {
            let next: BTreeSet<Rat> = v.iter().flat_map(|x| self.maps.iter().map(move |m| at(m, x))).chain(v.iter().cloned()).collect();
            if next.len() == v.len() {
                break;
            }
            v = next;
        }
        v.into_iter().collect()
    }
}

/// 比べる集合の片側
#[derive(Debug, Clone)]
pub(crate) enum Side {
    /// 極限の集合の合併（区間でも有限個の点でもないもの）
    Limits(Vec<Attractor>),
    /// 区間と点の並び（空なら ∅）
    Pieces(Vec<Seg>),
}

impl Side {
    fn of(a: Attractor) -> Side {
        a.interval().map_or(Side::Limits(vec![a]), Side::Pieces)
    }

    pub(crate) fn length(&self) -> Option<Rat> {
        match self {
            Side::Limits(v) => match v.as_slice() {
                [a] => a.length(),
                v => v.iter().all(|a| a.length() == Some(Rat::ZERO)).then_some(Rat::ZERO),
            },
            Side::Pieces(v) => v.iter().try_fold(Rat::ZERO, |sum, s| Some(sum + exact(&s.hi.as_ref()?.0)? - exact(&s.lo.as_ref()?.0)?)),
        }
    }

    /// 内部（長さ 0 の閉集合は、内部が空）
    pub(crate) fn interior(&self) -> Option<Side> {
        match self {
            Side::Limits(_) => (self.length()? == Rat::ZERO).then(|| Side::Pieces(Vec::new())),
            Side::Pieces(v) => {
                let open = |e: &Option<(Num, bool)>| e.as_ref().map(|e| (e.0.clone(), true));
                Some(Side::Pieces(v.iter().filter(|s| s.as_point().is_none()).map(|s| Seg { lo: open(&s.lo), hi: open(&s.hi) }).collect()))
            }
        }
    }

    fn has(&self, x: &Rat) -> Option<bool> {
        match self {
            Side::Pieces(v) => Some(holds(v, x)),
            Side::Limits(v) => {
                let each: Vec<Option<bool>> = v.iter().map(|a| a.has(x)).collect();
                if each.contains(&Some(true)) { Some(true) } else if each.contains(&None) { None } else { Some(false) }
            }
        }
    }

    /// $S\subseteq T$ か（理由つき。決まらなければ None）
    pub(crate) fn within(&self, o: &Side) -> Option<(bool, String)> {
        let outsider = |points: Vec<Rat>| points.into_iter().find(|x| o.has(x) == Some(false)).map(|x| (false, format!("{} は左の集合に入り、右の集合に入りません", shown(&x))));
        match (self, o) {
            (Side::Pieces(a), Side::Pieces(b)) => Some((shape::within(a, b), String::new())),
            (Side::Pieces(a), Side::Limits(_)) => {
                if self.length()? > Rat::ZERO && o.length() == Some(Rat::ZERO) {
                    return Some((false, "右の集合は長さ 0 なので、区間を含みません".into()));
                }
                let ends: Vec<Rat> = a.iter().flat_map(|s| [&s.lo, &s.hi]).flatten().filter(|e| !e.1).filter_map(|e| exact(&e.0)).collect();
                let points = a.iter().all(|s| s.as_point().is_some_and(|p| p.q.is_some()));
                if points && ends.iter().all(|x| o.has(x) == Some(true)) {
                    return Some((true, String::new()));
                }
                outsider(ends)
            }
            (Side::Limits(v), _) => {
                // 写像ごとの同じ集合・自分を写した部分の全部
                if let Side::Limits(w) = o {
                    let parts = |a: &Attractor| a.parts().iter().all(|p| w.contains(p));
                    if v.iter().all(|a| w.contains(a) || parts(a)) {
                        return Some((true, "同じ写像で決まる、同じ集合です".into()));
                    }
                    if let [b] = w.as_slice() {
                        if v.iter().all(|a| b.parts().contains(a)) {
                            return Some((true, "段の写像で写した部分です".into()));
                        }
                    }
                }
                if let Some(out) = outsider(v.iter().flat_map(Attractor::samples).collect()) {
                    return Some(out);
                }
                let Side::Pieces(b) = o else { return None };
                (0..12).map_while(|k| v.iter().map(|a| a.cover(k)).collect::<Option<Vec<_>>>()).find(|c| c.iter().all(|c| shape::within(c, b))).map(|_| (true, String::new()))
            }
        }
    }

    /// 同じ集合か
    pub(crate) fn equals(&self, o: &Side) -> Option<(bool, String)> {
        let (a, b) = (self.within(o), o.within(self));
        match (a, b) {
            (Some((false, why)), _) => Some((false, why)),
            (_, Some((false, why))) => Some((false, why.replace("左の", "◇").replace("右の", "左の").replace('◇', "右の"))),
            (Some((_, why)), Some((_, other))) => Some((true, if why.is_empty() { other } else { why })),
            _ => None,
        }
    }
}

/// 段の ⋂ `big`（文の中では文字 [`limit_letter`] の `k` 番）の 1 次式 `text` を、極限の集合に
pub(crate) fn combined(text: &str, limits: &[Attractor]) -> Option<Side> {
    let letters: Vec<String> = (0..limits.len()).map(limit_letter).collect();
    let (coefs, gamma) = linear_text(text, &letters)?;
    let parts: Vec<(Rat, Attractor)> = coefs.into_iter().zip(limits.iter().cloned()).collect();
    Attractor::sum(&parts, &gamma).map(Side::of)
}

/// 合併の片側
pub(crate) fn joined(sides: Vec<Side>) -> Option<Side> {
    let mut limits = Vec::new();
    let mut pieces = Vec::new();
    for s in sides {
        match s {
            Side::Limits(v) => limits.extend(v),
            Side::Pieces(v) => pieces.extend(v),
        }
    }
    match (limits.is_empty(), pieces.is_empty()) {
        (true, _) => Some(Side::Pieces(shape::merged(pieces))),
        (_, true) => Some(Side::Limits(limits)),
        _ => None,
    }
}

/// `k` 番目の ⋂ の代わりの文字
pub(crate) fn limit_letter(k: usize) -> String {
    format!("limǀset{}", ["a", "b", "c", "d", "e", "f"].get(k).unwrap_or(&"g"))
}

/// 段・区間・有限集合の文を、区間の並びに
pub(crate) fn pieces(text: &str) -> Option<Side> {
    let v = spans(&crate::views::setmath::read(text).ok()?, 0)?;
    bounded(&v).then_some(Side::Pieces(shape::merged(v)))
}
