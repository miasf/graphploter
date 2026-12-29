//! 可算個の直積 $X=\prod_{n=1}^\infty F$ の部分集合 $\{x\in X\mid\dots\}$ が、$X$ の中で開か・閉か・コンパクトか。
//!
//! 条件は、座標 1 つずつの条件 $x_1=1$・$\forall n,\ x_n=0$・$\exists n,\ x_n\ne0$ を「かつ・または・でない」でつないだもの。
//!
//! - **箱** $\prod S_n$（座標ごとの条件の「かつ」）: どちらの位相でも、閉 ⇔ どの $S_n$ も閉。箱の位相で開 ⇔ どの $S_n$ も開。
//!   直積の位相で開 ⇔ そのうえで、有限個を除いて $S_n=F$。どこかが空なら、全体が空集合
//! - **箱の補集合**（「または」・$\exists$）は、開と閉が入れ替わる
//! - **有限個の座標だけの条件**は、その座標の直積の部分集合が開か・閉か（座標を切り目で分けたマスで、となりどうしを比べる）と同じ
//! - ほかの組み合わせは、開どうしの「かつ・または」は開、のように言えることだけを言う
//! - コンパクトは、直積の位相なら $F$ がコンパクトのとき閉と同じ（チコノフ）。箱の位相では、2 点以上の座標が限りなくあればコンパクトでない

use super::words::{Place, Said, Trait};
use super::{lines, named, told, unknown};
use crate::parser::Expr;
use crate::scene::Scene;
use crate::textbook::padic::parsed;
use crate::views::set_of_sets::{bare, braced, matching, outside, split};
use crate::views::setmath::shape::{common, complement, merged, Seg};
use crate::views::unbounded::products::{factor, product, Product};
use crate::views::unbounded::truth;
use crate::views::{Row, Shaped};

/// 因数 1 つの空間 $F$（$\mathbb R$ の部分空間）
#[derive(Clone)]
struct Fiber {
    segs: Vec<Seg>,
    /// $\mathbb Z$・$\mathbb N$ のような、離れた点の無限個の集まり（下の端）
    whole: Option<Option<i64>>,
}

/// 直積の空間
struct Space {
    fiber: Fiber,
    text: String,
    from: i64,
}

/// 座標 1 つの条件の集合 $S\cap F$
#[derive(Clone)]
struct Part(Vec<Seg>);

/// 条件
#[derive(Clone)]
enum Cond {
    /// 座標 k の条件
    At(i64, Part),
    /// どの座標（k ≥ 初め）でも
    All(i64, Part),
    /// 隣り合う座標などの、等号・不等号だけの関係: （開と言える・閉と言える）
    Tied(bool, bool),
    Not(Box<Cond>),
    And(Vec<Cond>),
    Or(Vec<Cond>),
}

/// 開か・閉か（決められなければ None）
type Pair = (Option<bool>, Option<bool>);

fn closure(v: &[Seg]) -> Vec<Seg> {
    merged(v.iter().map(|s| Seg { lo: s.lo.as_ref().map(|e| (e.0.clone(), false)), hi: s.hi.as_ref().map(|e| (e.0.clone(), false)) }).collect())
}

impl Fiber {
    fn read(text: &str) -> Option<Fiber> {
        let t = bare(text);
        let text = match named(t) {
            Some(n) => lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| named(h).as_ref() == Some(&n)).map(|p| p.1.trim().to_string()))?,
            None => t.to_string(),
        };
        let start = match bare(&text) {
            "ℤ" => Some(None),
            "ℕ" => Some(Some(1)),
            _ => None,
        };
        if start.is_some() {
            return Some(Fiber { segs: vec![Seg { lo: None, hi: None }], whole: start });
        }
        Some(Fiber { segs: factor(&text)?.segs, whole: None })
    }

    /// 集合 S∩F に点が無いか
    fn empty(&self, s: &[Seg]) -> bool {
        let v = common(s, &self.segs);
        match self.whole {
            None => v.is_empty(),
            // 整数が入るか
            Some(from) => !v.iter().any(|g| {
                let low = g.lo.as_ref().map(|(e, open)| if e.v.fract() == 0.0 && *open { e.v + 1.0 } else { e.v.ceil() });
                let high = g.hi.as_ref().map(|(e, open)| if e.v.fract() == 0.0 && *open { e.v - 1.0 } else { e.v.floor() });
                let low = match (low, from) {
                    (Some(a), Some(b)) => Some(a.max(b as f64)),
                    (a, b) => a.or(b.map(|b| b as f64)),
                };
                low.zip(high).is_none_or(|(a, b)| a <= b)
            }),
        }
    }

    /// 離れた点だけか（どの部分集合も開かつ閉）
    fn discrete(&self) -> bool {
        self.whole.is_some() || self.segs.iter().all(|s| s.as_point().is_some())
    }

    fn full(&self, s: &[Seg]) -> bool {
        self.empty(&complement(s.to_vec()))
    }

    /// F の中で閉か
    fn closed(&self, s: &[Seg]) -> bool {
        self.whole.is_some() || self.empty(&common(&closure(&common(s, &self.segs)), &complement(s.to_vec())))
    }

    fn open(&self, s: &[Seg]) -> bool {
        self.closed(&complement(s.to_vec()))
    }

    /// ℝ の中でコンパクトか
    fn compact(&self, s: &[Seg]) -> bool {
        let v = common(s, &self.segs);
        match self.whole {
            None => v.iter().all(|g| g.lo.as_ref().is_some_and(|e| !e.1) && g.hi.as_ref().is_some_and(|e| !e.1)),
            Some(from) => v.iter().all(|g| (g.lo.is_some() || from.is_some()) && g.hi.is_some()),
        }
    }

    /// 2 点以上あるか
    fn many(&self, s: &[Seg]) -> bool {
        let v = common(s, &self.segs);
        match self.whole {
            None => v.len() > 1 || v.iter().any(|g| g.as_point().is_none()),
            Some(_) => {
                let one = v.iter().filter(|g| !self.empty(std::slice::from_ref(g))).collect::<Vec<_>>();
                one.len() > 1 || one.iter().any(|g| g.as_point().is_none())
            }
        }
    }
}

/// 箱 $\prod S_n$: 別に条件のある座標と、残りの座標の条件
struct Boxed {
    at: Vec<(i64, Vec<Seg>)>,
    rest: Vec<Seg>,
}

fn everything() -> Vec<Seg> {
    vec![Seg { lo: None, hi: None }]
}

impl Cond {
    /// 否定を中へ
    fn negated(&self) -> Cond {
        match self {
            Cond::At(k, p) => Cond::At(*k, Part(complement(p.0.clone()))),
            Cond::All(..) => Cond::Not(Box::new(self.clone())),
            Cond::Tied(o, c) => Cond::Tied(*c, *o),
            Cond::Not(c) => (**c).clone(),
            Cond::And(v) => Cond::Or(v.iter().map(Cond::negated).collect()),
            Cond::Or(v) => Cond::And(v.iter().map(Cond::negated).collect()),
        }
    }

    /// 座標ごとの条件の「かつ」だけなら、箱
    fn boxed(&self, from: i64) -> Option<Boxed> {
        fn gather(c: &Cond, out: &mut Vec<Cond>) -> bool {
            match c {
                Cond::And(v) => v.iter().all(|c| gather(c, out)),
                Cond::At(..) | Cond::All(..) => {
                    out.push(c.clone());
                    true
                }
                Cond::Or(v) if v.len() == 1 => gather(&v[0], out),
                _ => false,
            }
        }
        let mut all = Vec::new();
        gather(self, &mut all).then_some(())?;
        // 途中から先の全部 ∀n≥5 があるときは、その手前の座標も別に
        let mut ks: Vec<i64> = all.iter().flat_map(|c| match c {
            Cond::At(k, _) => vec![*k],
            Cond::All(k, _) => (from..*k).collect(),
            _ => Vec::new(),
        }).collect();
        ks.sort_unstable();
        ks.dedup();
        let of = |k: Option<i64>| all.iter().fold(everything(), |s, c| match c {
            Cond::At(j, p) if Some(*j) == k => common(&s, &p.0),
            Cond::All(j, p) if k.is_none_or(|k| k >= *j) => common(&s, &p.0),
            _ => s,
        });
        Some(Boxed { at: ks.iter().map(|k| (*k, of(Some(*k)))).collect(), rest: of(None) })
    }

    fn coordinates(&self, out: &mut Vec<i64>) -> bool {
        match self {
            Cond::At(k, _) => {
                out.push(*k);
                true
            }
            Cond::And(v) | Cond::Or(v) => v.iter().all(|c| c.coordinates(out)),
            Cond::Not(c) => c.coordinates(out),
            _ => false,
        }
    }

    fn holds(&self, at: &dyn Fn(i64, &[Seg]) -> bool) -> bool {
        match self {
            Cond::At(k, p) => at(*k, &p.0),
            Cond::And(v) => v.iter().all(|c| c.holds(at)),
            Cond::Or(v) => v.iter().any(|c| c.holds(at)),
            Cond::Not(c) => !c.holds(at),
            _ => false,
        }
    }
}

/// 分かったこと
#[derive(Clone, Default)]
struct Found {
    empty: bool,
    /// 直積の位相・箱の位相での（開・閉）
    product: Pair,
    boxed: Pair,
    /// 直積の位相・箱の位相でコンパクトか
    compact: Option<bool>,
    compact_box: Option<bool>,
    why: Vec<String>,
}

fn both(v: bool) -> Pair {
    (Some(v), Some(v))
}

/// 箱
fn of_box(b: &Boxed, x: &Space) -> Found {
    let f = &x.fiber;
    let parts = || b.at.iter().map(|p| &p.1).chain(std::iter::once(&b.rest));
    if parts().any(|s| f.empty(s)) {
        return Found { empty: true, product: both(true), boxed: both(true), compact: Some(true), compact_box: Some(true), why: vec!["どこかの座標の条件を満たす値が無いので、空集合です".into(), "空集合は、どの位相でも開かつ閉です".into()] };
    }
    let closed = parts().all(|s| f.closed(s));
    let open = parts().all(|s| f.open(s));
    let free = f.full(&b.rest);
    let compact = parts().all(|s| f.compact(s));
    let limited: Vec<String> = b.at.iter().filter(|p| !f.full(&p.1)).map(|p| p.0.to_string()).collect();
    let mut why = vec![if free {
        if limited.is_empty() { "どの座標にも制限が無いので、空間の全体です".to_string() } else { format!("制限のある座標は {} だけ（有限個）で、残りは因数の全体です", limited.join("・")) }
    } else {
        "限りなく多くの座標に制限があるので、直積の位相では開きません（直積の位相の開集合は、有限個の座標しか制限できません）".into()
    }];
    why.push(format!("座標ごとの条件の集合は、因数の中でどれも{}", match (open, closed) {
        (true, true) => "開かつ閉です",
        (true, false) => "開です（閉でないものがあります）",
        (false, true) => "閉です（開でないものがあります）",
        _ => "開、でも、どれも閉、でもありません",
    }));
    Found { empty: false, product: (Some(open && free), Some(closed)), boxed: (Some(open), Some(closed)), compact: Some(compact), compact_box: Some(compact && !f.many(&b.rest)), why }
}

/// 有限個の座標の条件: 座標ごとに、条件の端で切ったマス（点と間を交互に）で比べる
fn of_cells(c: &Cond, x: &Space) -> Option<Found> {
    let mut ks = Vec::new();
    c.coordinates(&mut ks).then_some(())?;
    ks.sort_unstable();
    ks.dedup();
    let f = &x.fiber;
    // 座標ごとのマス: 点 1 つか、開いた間
    let mut parts: Vec<(i64, Vec<Seg>)> = Vec::new();
    for k in &ks {
        let mut ends: Vec<crate::views::setmath::convex::Num> = Vec::new();
        fn gather(c: &Cond, k: i64, out: &mut Vec<Seg>) {
            match c {
                Cond::At(j, p) if *j == k => out.extend(p.0.iter().cloned()),
                Cond::And(v) | Cond::Or(v) => v.iter().for_each(|c| gather(c, k, out)),
                Cond::Not(c) => gather(c, k, out),
                _ => {}
            }
        }
        let mut segs = f.segs.clone();
        gather(c, *k, &mut segs);
        for e in segs.iter().flat_map(|s| [&s.lo, &s.hi]).flatten() {
            if !ends.iter().any(|v| v.cmp(&e.0).is_eq()) {
                ends.push(e.0.clone());
            }
        }
        ends.sort_by(|a, b| a.cmp(b));
        let mut cells = vec![Seg { lo: None, hi: ends.first().map(|e| (e.clone(), true)) }];
        for (i, e) in ends.iter().enumerate() {
            cells.push(Seg::point(e.clone()));
            cells.push(Seg { lo: Some((e.clone(), true)), hi: ends.get(i + 1).map(|e| (e.clone(), true)) });
        }
        parts.push((*k, cells));
    }
    let total = parts.iter().map(|p| p.1.len()).try_fold(1usize, |a, b| a.checked_mul(b)).filter(|n| *n <= 200_000)?;
    let sizes: Vec<usize> = parts.iter().map(|p| p.1.len()).collect();
    let index = |mut m: usize| -> Vec<usize> { sizes.iter().map(|n| { let i = m % n; m /= n; i }).collect() };
    let code = |v: &[usize]| v.iter().zip(&sizes).rev().fold(0, |a, (i, n)| a * n + i);
    // F の中にあるマスか・条件に入るマスか
    let within = |m: usize| index(m).iter().zip(&parts).all(|(i, p)| !f.empty(std::slice::from_ref(&p.1[*i])));
    let inside = |m: usize| {
        let at = index(m);
        c.holds(&|k, s| {
            let i = ks.iter().position(|j| *j == k).unwrap_or(0);
            !common(s, std::slice::from_ref(&parts[i].1[at[i]])).is_empty()
        })
    };
    let state: Vec<Option<bool>> = (0..total).map(|m| within(m).then(|| inside(m))).collect();
    let empty = !state.contains(&Some(true));
    let (mut open, mut closed) = (true, true);
    if f.whole.is_none() {
        // 点のマスに、となりの間のマスから近づける: 入る・入らないが食い違えば、どちらかの理由
        for m in 0..total {
            let Some(here) = state[m] else { continue };
            let at = index(m);
            let spots: Vec<usize> = (0..at.len()).filter(|d| at[*d] % 2 == 1).collect();
            for way in 1..3usize.pow(spots.len() as u32) {
                let (mut near, mut w) = (at.clone(), way);
                for d in &spots {
                    match w % 3 {
                        1 => near[*d] -= 1,
                        2 => near[*d] += 1,
                        _ => {}
                    }
                    w /= 3;
                }
                match state[code(&near)] {
                    Some(there) if there != here => if here { open = false } else { closed = false },
                    _ => {}
                }
            }
        }
    }
    if empty {
        return Some(Found { empty, product: both(true), boxed: both(true), compact: Some(true), compact_box: Some(true), why: vec!["条件を満たす点が無いので、空集合です".into()] });
    }
    let pair = (Some(open), Some(closed));
    let names: Vec<String> = ks.iter().map(i64::to_string).collect();
    let solid = f.compact(&everything());
    Some(Found {
        empty,
        product: pair,
        boxed: pair,
        // 条件の無い座標が限りなくあり、そこへの射影は因数の全体
        compact: Some(solid && closed),
        compact_box: Some(solid && closed && !f.many(&everything())),
        why: vec![format!("条件は座標 {} だけ（有限個）なので、その座標の条件の集合が開か・閉かと同じです", names.join("・"))],
    })
}

/// 言えることだけ: 開どうしの「かつ・または」は開、閉も同じ
fn of_rules(c: &Cond, x: &Space) -> (Pair, Pair) {
    let only = |p: Pair| (p.0.filter(|v| *v), p.1.filter(|v| *v));
    match c {
        Cond::Tied(o, c) => {
            let p = (o.then_some(true), c.then_some(true));
            (p, p)
        }
        Cond::And(v) | Cond::Or(v) => {
            let all: Vec<(Pair, Pair)> = v.iter().map(|c| judged(c, x)).map(|f| (f.product, f.boxed)).collect();
            let fold = |f: fn(&(Pair, Pair)) -> Option<bool>| all.iter().all(|p| f(p) == Some(true)).then_some(true);
            ((fold(|p| p.0 .0), fold(|p| p.0 .1)), (fold(|p| p.1 .0), fold(|p| p.1 .1)))
        }
        Cond::Not(c) => {
            let f = judged(c, x);
            (only((f.product.1, f.product.0)), only((f.boxed.1, f.boxed.0)))
        }
        _ => Default::default(),
    }
}

fn judged(c: &Cond, x: &Space) -> Found {
    if let Some(f) = of_cells(c, x) {
        // 1 つずつの条件なら、箱の説明の方が分かりやすい
        return c.boxed(x.from).map_or(f.clone(), |b| Found { why: of_box(&b, x).why, ..f });
    }
    if let Some(b) = c.boxed(x.from) {
        return of_box(&b, x);
    }
    let turned = c.negated();
    if let Some(b) = turned.boxed(x.from) {
        let f = of_box(&b, x);
        let swap = |p: Pair| (p.1, p.0);
        let mut why = vec!["補集合は、座標ごとの条件の「かつ」で決まる集合です。開と閉は、補集合と入れ替わります".to_string()];
        why.extend(f.why.iter().map(|w| format!("補集合: {w}")));
        // 補集合が全体なら空、補集合が空なら全体
        let empty = b.at.iter().map(|p| &p.1).chain(std::iter::once(&b.rest)).all(|s| x.fiber.full(s));
        let solid = x.fiber.compact(&everything());
        let closed = f.product.0;
        // F がコンパクトなら、閉と同じ。でなければ、制限の無い座標への射影を見ていないので決めない
        let compact = if empty { Some(true) } else if closed == Some(false) { Some(false) } else if solid { closed } else { None };
        return Found { empty, product: swap(f.product), boxed: swap(f.boxed), compact, compact_box: if empty { Some(true) } else if f.boxed.0 == Some(false) { Some(false) } else { None }, why };
    }
    let (product, boxed) = of_rules(c, x);
    let solid = x.fiber.compact(&everything());
    Found { empty: false, product, boxed, compact: (solid && product.1 == Some(true)).then_some(true), compact_box: None, why: vec!["開どうし・閉どうしの「かつ」「または」は、開・閉のままです".into()] }
}

// ---------------------------------------------------------------------------
// 条件を読む
// ---------------------------------------------------------------------------

/// 関係の文の中の、点の文字の座標（`x_1`・`x_(n)`・`x_(n+1)`）を、変数 `x` 1 つの文に。使った座標の番号の文を集める
fn coordinates(text: &str, x: &str) -> (String, Vec<String>) {
    let (mut out, mut from, mut used) = (String::new(), 0, Vec::new());
    for (k, _) in text.match_indices(&format!("{x}_")) {
        if k < from || text[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let rest = &text[k + x.len() + 1..];
        let (index, len) = if rest.starts_with('(') {
            let Some(e) = matching(rest) else { continue };
            (rest[1..e].trim().to_string(), e + 1)
        } else {
            let n = rest.chars().take_while(char::is_ascii_digit).count();
            if n == 0 {
                continue;
            }
            (rest[..n].to_string(), n)
        };
        out.push_str(&text[from..k]);
        let at = used.iter().position(|u| *u == index).unwrap_or_else(|| {
            used.push(index.clone());
            used.len() - 1
        });
        out.push_str(["x", "y", "z", "w"].get(at).copied().unwrap_or("?"));
        from = k + x.len() + 1 + len;
    }
    out.push_str(&text[from..]);
    (out, used)
}

/// 量化の番号
struct Index {
    letter: String,
    /// 動く範囲の初め（None なら、書いていない = 初めの座標から）
    from: Option<i64>,
    /// 終わり（None なら限りなく）
    to: Option<i64>,
}

fn whole(text: &str) -> Option<i64> {
    bare(text).parse().ok()
}

/// 頭の `@forall(n∈ℕ)`・`@exists(1<=n<=3)`・`@forall(n∈ℤ∩[2,∞))` と、中身
fn quantified(text: &str) -> Option<(bool, Index, &str)> {
    let t = text.trim();
    let (all, rest) = t.strip_prefix("@forall").map(|r| (true, r)).or_else(|| t.strip_prefix("@exists").map(|r| (false, r)))?;
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let (head, body) = (rest[1..end].trim(), rest[end + 1..].trim_start_matches([' ', ',', ':']).trim());
    let index = |letter: &str, from, to| Some(Index { letter: letter.trim().into(), from, to });
    let head = head.split_once(';').map_or(head, |p| p.1).trim();
    let i = if let Some((n, set)) = head.split_once('∈') {
        let set: String = bare(set).chars().filter(|c| !c.is_whitespace()).collect();
        match set.as_str() {
            // 範囲を書かない ∀n は、画面が整数全体にする。座標の番号の全部
            "ℤ" | "ℕ" => index(n, None, None),
            s => {
                let range = s.strip_prefix("ℤ∩").or_else(|| s.strip_prefix("ℕ∩"))?;
                let inner = &range[1..range.len() - 1];
                let (a, b) = inner.split_once(',')?;
                let a = whole(a)? + i64::from(range.starts_with('('));
                let b = if b == "∞" { None } else { Some(whole(b)? - i64::from(range.ends_with(')'))) };
                index(n, Some(a), b)
            }
        }
    } else {
        let parts: Vec<&str> = head.split("<=").collect();
        match parts[..] {
            [a, n, b] if whole(a).is_some() => index(n, whole(a), if b.trim() == "∞" { None } else { Some(whole(b)?) }),
            [a, n] if whole(a).is_some() => index(n, whole(a), None),
            _ => {
                let (n, a) = head.split_once(">=")?;
                index(n, Some(whole(a)?), None)
            }
        }
    }?;
    Some((all, i, body))
}

/// 条件の文
fn condition(text: &str, x: &str, s: &Space, depth: usize) -> Option<Cond> {
    let t = bare(text);
    if depth > 24 || t.is_empty() {
        return None;
    }
    // 量化は、行の終わりまで届く
    if let Some((all, i, body)) = quantified(t) {
        let from = i.from.map_or(s.from, |a| a.max(s.from));
        // 有限個の番号は、書き並べる
        if let Some(to) = i.to {
            if to - from > 60 {
                return None;
            }
            let v = (from..=to).map(|k| condition(&crate::textbook::index_sets::put(body, &i.letter, &k.to_string())?, x, s, depth + 1)).collect::<Option<Vec<_>>>()?;
            return Some(if all { Cond::And(v) } else { Cond::Or(v) });
        }
        // ∀ は「かつ」へ、∃ は「または」へ分ける
        let parts = split(bare(body), |c| c == if all { '∧' } else { '∨' });
        if parts.len() > 1 {
            let head = &t[..t.len() - body.len()];
            let v = parts.iter().map(|p| condition(&format!("{head}{p}"), x, s, depth + 1)).collect::<Option<Vec<_>>>()?;
            return Some(if all { Cond::And(v) } else { Cond::Or(v) });
        }
        let (flat, used) = coordinates(body, x);
        let set = match used.as_slice() {
            // 番号の入った条件 x_n ≤ 1/n は、座標ごとに違う集合
            [one] if one.trim() == i.letter && !names(&flat).contains(&i.letter) => part(&flat)?,
            [_, _, ..] if !names(&flat).contains(&i.letter) => {
                // ∀n x_{n+1}=x_n: 閉な条件のどれだけの「かつ」も閉、開な条件のどれだけの「または」も開
                let (o, c) = tied(&flat, used.len(), &s.fiber)?;
                return Some(Cond::Tied(!all && o, all && c));
            }
            _ => return None,
        };
        return Some(if all { Cond::All(from, set) } else { Cond::Not(Box::new(Cond::All(from, Part(complement(set.0))))) });
    }
    for (sign, and) in [('∨', false), ('∧', true), (',', true)] {
        let parts = split(t, |c| c == sign);
        if parts.len() > 1 {
            // 量化の中身は、終わりまで: 初めの量化から後ろは 1 つにまとめる
            let first = parts.iter().position(|p| p.trim_start().starts_with("@forall") || p.trim_start().starts_with("@exists"));
            if let Some(k) = first.filter(|k| k + 1 < parts.len()) {
                let at = parts[k].as_ptr() as usize - t.as_ptr() as usize;
                let mut v = parts[..k].iter().map(|p| condition(p, x, s, depth + 1)).collect::<Option<Vec<_>>>()?;
                let rest = condition(&t[at..], x, s, depth + 1)?;
                v.push(rest);
                return Some(if and { Cond::And(v) } else { Cond::Or(v) });
            }
            let v = parts.iter().map(|p| condition(p, x, s, depth + 1)).collect::<Option<Vec<_>>>()?;
            return Some(if and { Cond::And(v) } else { Cond::Or(v) });
        }
    }
    if let Some(r) = t.strip_prefix('¬') {
        return Some(condition(r, x, s, depth + 1)?.negated());
    }
    let (flat, used) = coordinates(t, x);
    match used.as_slice() {
        [k] => {
            let k = whole(k).filter(|k| *k >= s.from)?;
            Some(Cond::At(k, part(&flat)?))
        }
        [_, _, ..] => {
            used.iter().all(|k| whole(k).is_some_and(|k| k >= s.from)).then_some(())?;
            let (o, c) = tied(&flat, used.len(), &s.fiber)?;
            Some(Cond::Tied(o, c))
        }
        _ => None,
    }
}

fn names(text: &str) -> Vec<String> {
    crate::parser::tokenize(text).map(|v| v.into_iter().filter_map(|t| if let crate::parser::Tok::Var(n) = t.tok { Some(n) } else { None }).collect()).unwrap_or_default()
}

/// 1 つの座標の条件の集合
fn part(text: &str) -> Option<Part> {
    let own = names(text);
    // ほかの文字は、スライダーか、決めた集合の名前
    for n in own.iter().filter(|n| *n != "x") {
        if crate::expand::is_slider(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        }
    }
    let s = crate::views::setmath::read(&format!("⦃x∣{text}⦄")).ok()?;
    // 1 次でない条件 |x|<1・x²<2 は、数直線の集合を正確に区間へ直してから
    let segments = crate::views::setmath::shape::segments;
    segments(&s).or_else(|| crate::views::topology::flat(&s).and_then(|t| segments(&t))).map(merged).map(Part)
}

/// 2 つ以上の座標の関係（どこでも連続な式の、等号・不等号）: 開と言えるか・閉と言えるか
fn tied(text: &str, n: usize, on: &Fiber) -> Option<(bool, bool)> {
    let marks = outside(text, |c| "=≠<>".contains(c));
    let [(k, c)] = marks[..] else { return None };
    let strict = c != '=' && !text[k + c.len_utf8()..].starts_with('=');
    let (l, r) = (&text[..k], text[k + c.len_utf8()..].trim_start_matches('='));
    fn polynomial(e: &Expr) -> bool {
        use crate::parser::BinOp;
        match e {
            Expr::Num(v) => v.is_finite(),
            Expr::Var(v) => ["x", "y", "z", "w"].contains(&v.as_str()),
            Expr::Neg(a) => polynomial(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a) && polynomial(b),
            Expr::Bin(BinOp::Pow, a, k) => polynomial(a) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0),
            _ => false,
        }
    }
    (n <= 4 && polynomial(&parsed(l)?) && polynomial(&parsed(r)?)).then_some((strict || on.discrete(), !strict || on.discrete()))
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 直積の空間を読む（因数がどれも同じもの）。名前 `X` なら、決めた行の右辺で
fn space(text: &str) -> Option<Result<Space, String>> {
    let t = bare(text);
    let (t, name) = match named(t) {
        Some(n) => {
            let r = lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| named(h).as_ref() == Some(&n)).map(|p| p.1.trim().to_string()))?;
            (r, Some(n))
        }
        None => (t.to_string(), None),
    };
    let p: Product = product(&t)?;
    if let Some(n) = &name {
        crate::expand::note_used(n);
    }
    if !p.first.is_empty() || !p.constant() {
        return Some(Err("部分集合の開・閉を決めるのは、因数がどれも同じ直積 ∏F のときだけです".into()));
    }
    Some(Fiber::read(&p.body).filter(|f| !f.segs.is_empty()).map(|fiber| Space { fiber, text: p.text(), from: p.from }).ok_or_else(|| "因数が、区間・有限個の点・ℝ・ℤ・ℕ ではありません".into()))
}

/// 一覧にある、ただ 1 つの直積の空間（`{x ∣ x_1=1}` とだけ書いた行のため）
fn only_space() -> Option<Space> {
    let mut found: Vec<(String, Space)> = Vec::new();
    for l in lines() {
        let right = l.split_once('=').filter(|(h, _)| named(h).is_some()).map_or(l.as_str(), |p| p.1).trim();
        if !right.contains("@prod") && !right.contains("^(ℕ)") || right.contains('∣') {
            continue;
        }
        if let Some(Ok(s)) = space(right) {
            if !found.iter().any(|f| f.0 == s.text) {
                found.push((s.text.clone(), s));
            }
        }
    }
    let [_] = found.as_slice() else { return None };
    found.pop().map(|f| f.1)
}

/// 部分集合 `⦃x∣(x∈X)∧(…)⦄`
struct Subset {
    space: Space,
    cond: Option<Cond>,
    /// 点の空間を、一覧の直積から補ったか
    guessed: bool,
}

/// 部分集合を読む。直積の点の集合でなければ None
fn subset(text: &str) -> Option<Result<Subset, String>> {
    let t = bare(text);
    let (t, name) = match named(t) {
        Some(n) => (lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| named(h).as_ref() == Some(&n)).map(|p| p.1.trim().to_string()))?, Some(n)),
        None => (t.to_string(), None),
    };
    let inner = braced(bare(&t))?;
    let (k, bar) = outside(inner, |c| c == '∣').first().copied()?;
    let (x, cond) = (inner[..k].trim(), inner[k + bar.len_utf8()..].trim());
    // 点の文字は x・(x_(n))
    let x = x.strip_prefix('(').and_then(|r| r.strip_suffix(')')).and_then(|r| r.split_once("_(")).map_or(x, |p| p.0.trim());
    (x.chars().count() == 1 && x.starts_with(char::is_alphabetic)).then_some(())?;
    let mut parts = split(cond, |c| c == '∧');
    let head = bare(parts[0]);
    let own = head.split_once('∈').filter(|(l, _)| l.trim() == x || l.trim().starts_with(&format!("({x}_("))).and_then(|(_, r)| space(r));
    let (space, guessed) = match own {
        Some(s) => {
            parts.remove(0);
            (s, false)
        }
        None => {
            // 座標の条件だけの {x ∣ x_1=1}: 一覧に直積が 1 つだけあるとき
            let (_, used) = coordinates(cond, x);
            if used.is_empty() || head.starts_with(&format!("{x}∈")) {
                return None;
            }
            (Ok(only_space()?), true)
        }
    };
    if let Some(n) = &name {
        crate::expand::note_used(n);
    }
    let rest = if guessed { cond.to_string() } else { cond.split_once('∧').map_or(String::new(), |_| cond[parts_start(cond)..].to_string()) };
    Some(space.map(|space| {
        let cond = if rest.trim().is_empty() { Some(Cond::And(Vec::new())) } else { condition(&rest, x, &space, 0) };
        Subset { space, cond, guessed }
    }))
}

/// 初めの「かつ」の後の位置
fn parts_start(cond: &str) -> usize {
    outside(cond, |c| c == '∧').first().map_or(cond.len(), |(k, c)| k + c.len_utf8())
}

const FORMS: &str = "読める条件は、座標 1 つずつの条件（x₁=1・∀n xₙ=0・∃n xₙ≠0）を「かつ・または・でない」でつないだものです";

/// 開・閉の言葉
fn worded(p: Pair) -> &'static str {
    match p {
        (Some(true), Some(true)) => "開かつ閉",
        (Some(true), Some(false)) => "開（閉でない）",
        (Some(false), Some(true)) => "閉（開でない）",
        (Some(false), Some(false)) => "開でも閉でもない",
        (Some(true), None) => "開（閉かは決められない）",
        (None, Some(true)) => "閉（開かは決められない）",
        (Some(false), None) => "開でない（閉かは決められない）",
        (None, Some(false)) => "閉でない（開かは決められない）",
        _ => "開か閉か決められない",
    }
}

fn explain(s: &mut Scene, x: &Subset, f: &Found) {
    f.why.iter().for_each(|w| s.note(w.clone()));
    s.note(format!("空間 {} の中の開・閉です{}", x.space.text, if x.guessed { "（一覧にある直積の点と読みました）" } else { "" }));
}

fn answer(f: &Found, place: Place, what: Trait) -> Option<bool> {
    let p = if place == Place::Box { f.boxed } else { f.product };
    match what {
        Trait::Open => p.0,
        Trait::Closed => p.1,
        Trait::Clopen => match p {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        },
        Trait::Compact => if place == Place::Box { f.compact_box } else { f.compact },
        _ => None,
    }
}

/// 「A は（箱の位相で）開」。直積とその部分集合でなければ No
pub(super) fn said(_: &Row, s: &Said) -> Result<Shaped, String> {
    if let Some(x) = space(&s.subject) {
        let whole = match x {
            Ok(x) => x,
            Err(why) => return Ok(unknown(&why)),
        };
        return Ok(of_whole(&whole, s));
    }
    let Some(x) = subset(&s.subject) else {
        // 位相の言葉があるのに、直積の集合でない
        return Ok(if s.place == Place::Usual { Shaped::No } else { unknown("箱の位相・直積の位相の話ができるのは、可算個の直積の部分集合だけです") });
    };
    let x = match x {
        Ok(x) => x,
        Err(why) => return Ok(unknown(&why)),
    };
    let Some(c) = &x.cond else { return Ok(unknown(FORMS)) };
    let f = judged(c, &x.space);
    let v = answer(&f, s.place, s.trait_);
    let why = match (s.trait_, v) {
        (_, None) => return Ok(unknown(&format!("分かるのは、{}で{}まで。{FORMS}", s.place.word(), worded(if s.place == Place::Box { f.boxed } else { f.product })))),
        (Trait::Compact, Some(true)) if f.empty => "空集合はコンパクトです".to_string(),
        (Trait::Compact, Some(true)) => "コンパクトな因数の直積（チコノフの定理）の中の、閉集合です".into(),
        (Trait::Compact, Some(false)) if s.place == Place::Box && f.compact != Some(false) => "箱の位相では、2 点以上を選べる座標が限りなくあると、離れた点が限りなく並びます".into(),
        (Trait::Compact, _) => "閉でないか、座標の値が 1 つの点に近づかずに逃げる列があります".into(),
        _ => format!("{}で{}", s.place.word(), worded(if s.place == Place::Box { f.boxed } else { f.product })),
    };
    let mut out = truth(v != Some(s.not), &why);
    if s.place == Place::Usual {
        out.note("位相を書いていないので、直積の位相で読みました。箱の位相なら「は箱の位相で…」と書きます");
    }
    explain(&mut out, &x, &f);
    Ok(Shaped::Scene(out))
}

/// 直積の空間の全体について
fn of_whole(x: &Space, s: &Said) -> Shaped {
    let f = &x.fiber;
    let all = everything();
    match s.trait_ {
        Trait::Compact => {
            let v = f.compact(&all) && (s.place != Place::Box || !f.many(&all));
            let why = if !f.compact(&all) {
                "因数がコンパクトでないので、1 つの座標だけを見てもコンパクトになりません"
            } else if v {
                "コンパクトな集合の直積は、直積の位相でコンパクトです（チコノフの定理）"
            } else {
                "箱の位相では、因数ごとに 2 点を選んだ列の全体が、無限個の孤立した点の集まりになります"
            };
            let mut out = truth(v != s.not, why);
            out.note(format!("{}で読みました", s.place.word()));
            Shaped::Scene(out)
        }
        Trait::Open | Trait::Closed | Trait::Clopen => unknown(&format!("どの空間の中で見るかで変わります。{} を全体の空間と見れば開かつ閉です。ℝ^ℕ の中で開いているかは、∏… ∈ 𝒯_prod・𝒯_box と書くと決まります", x.text)),
        _ => told(None, "直積の有界・連結は、まだ決めません"),
    }
}

/// 直積の空間だけの文 `∏F`・`F^ℕ` の答えと図（直積でなければ None）
fn whole_row(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    let Some(p) = product(text) else { return Ok(None) };
    let t = if p.first.is_empty() { format!("@prodsets({};{}) {}", p.letter, p.from, p.body) } else { text.to_string() };
    let next = Row { source: &t, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    Ok(match crate::views::unbounded::products::row(&next)? {
        Shaped::Scene(s) => Some(s),
        _ => None,
    })
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    // 部分集合に決めた名前だけの行
    if let Some(n) = named(text) {
        if !n.starts_with(char::is_uppercase) || !lines().iter().any(|l| l.contains("@prod") || l.contains("^(ℕ)")) {
            return Ok(Shaped::No);
        }
        // 直積の空間に決めた名前だけの行は、その直積の行と同じ
        let right = lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| named(h).as_ref() == Some(&n)).map(|p| p.1.trim().to_string()));
        if let Some(s) = right.as_ref().map(|t| whole_row(row, t)).transpose()?.flatten() {
            crate::expand::note_used(&n);
            return Ok(Shaped::Scene(s));
        }
        return match subset(text) {
            Some(x) => alone(x, None),
            None => Ok(Shaped::No),
        };
    }
    // 空間の定義の行 X=∏{0,1}・X={0,1}^ℕ（ℝ^ℕ などの数列の集まりは、前からある道）
    if let Some((n, right)) = text.split_once('=').and_then(|(h, r)| Some((named(h)?, bare(r)))) {
        if right.contains("@prod") || right.ends_with("^(ℕ)") && right.contains(['⦃', '[']) {
            if let Some(s) = whole_row(row, right)? {
                crate::expand::mark_def_line(&n, Some(s.kind.clone()));
                return Ok(Shaped::Scene(s));
            }
        }
    }
    // 名前の所属 A∈𝒯_prod も
    if let Some((l, sign, boxed)) = in_topology(text) {
        let place = if boxed { Place::Box } else { Place::Product };
        return if subset(l).is_some() { said(row, &Said { subject: l.into(), place, trait_: Trait::Open, not: sign == '∉', to: None }) } else { Ok(Shaped::No) };
    }
    if !text.contains('∣') || !text.contains('_') {
        return Ok(Shaped::No);
    }
    let marks = outside(text, |c| "=≠∈∉⊆⊇⊂⊃∧∨⇒⇔<>≤≥".contains(c));
    match marks[..] {
        // {x∈X ∣ …} だけの行
        [] => match subset(text) {
            Some(x) => alone(x, None),
            None => Ok(Shaped::No),
        },
        // A={x∈X ∣ …}
        [(k, '=')] if named(&text[..k]).is_some() => match subset(&text[k + 1..]) {
            Some(x) => alone(x, named(&text[..k])),
            None => Ok(Shaped::No),
        },
        [(k, sign @ ('∈' | '∉'))] => member(text[..k].trim(), sign, text[k + sign.len_utf8()..].trim()),
        _ => Ok(Shaped::No),
    }
}

/// `A∈𝒯_box`・`A∉𝒯_prod` の、左辺と記号と、箱の位相か
fn in_topology(text: &str) -> Option<(&str, char, bool)> {
    text.contains("{cal_T}").then_some(())?;
    let [(k, sign @ ('∈' | '∉'))] = outside(text, |c| "=≠∈∉⊆⊇⊂⊃∧∨⇒⇔<>≤≥".contains(c))[..] else { return None };
    crate::views::unbounded::products::topology(text[k + sign.len_utf8()..].trim()).map(|b| (text[..k].trim(), sign, b))
}

/// 名前の集合への所属 `(1,0,0,…)∈A`
pub(super) fn member_row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains('…') {
        return Ok(Shaped::No);
    }
    match outside(text, |c| "=≠∈∉⊆⊇⊂⊃∧∨⇒⇔<>≤≥".contains(c))[..] {
        [(k, sign @ ('∈' | '∉'))] => member(text[..k].trim(), sign, text[k + sign.len_utf8()..].trim()),
        _ => Ok(Shaped::No),
    }
}

/// 書き並べた列が部分集合に入るか
fn member(l: &str, sign: char, r: &str) -> Result<Shaped, String> {
    if !l.contains('…') {
        return Ok(Shaped::No);
    }
    let x = match subset(r) {
        None => return Ok(Shaped::No),
        Some(Err(why)) => return Ok(unknown(&why)),
        Some(Ok(x)) => x,
    };
    let Some(c) = &x.cond else { return Ok(unknown(FORMS)) };
    let Some((first, rest)) = super::terms::settled(l) else {
        return Ok(unknown("「…」の先が、書いてある終わりの項の繰り返し（(1, 0, 0, …)）と読める列だけを調べます"));
    };
    let value = |e: &Expr| super::terms::exact(e).and_then(|_| crate::views::setmath::number(e));
    let (Some(first), Some(rest)) = (first.iter().map(value).collect::<Option<Vec<_>>>(), value(&rest)) else { return Ok(unknown("列の項は、分数で書いてください")) };
    let at = |k: i64| usize::try_from(k - x.space.from).ok().and_then(|k| first.get(k)).unwrap_or(&rest).clone();
    let has = |k: i64, s: &[Seg]| !common(s, &[Seg::point(at(k))]).is_empty();
    let last = x.space.from + first.len() as i64;
    let fits = |k: i64| !x.space.fiber.empty(&[Seg::point(at(k))]);
    if let Some(k) = (x.space.from..=last).find(|k| !fits(*k)) {
        return Ok(Shaped::Scene(truth(sign == '∉', &format!("{k} 番の座標が、空間 {} の因数に入りません", x.space.text))));
    }
    fn holds(c: &Cond, has: &dyn Fn(i64, &[Seg]) -> bool, last: i64) -> Option<bool> {
        Some(match c {
            Cond::At(k, p) => has(*k, &p.0),
            Cond::All(k, p) => (*k..=last.max(*k)).all(|j| has(j, &p.0)),
            Cond::Tied(..) => return None,
            Cond::Not(c) => !holds(c, has, last)?,
            Cond::And(v) => v.iter().map(|c| holds(c, has, last)).collect::<Option<Vec<_>>>()?.into_iter().all(|v| v),
            Cond::Or(v) => v.iter().map(|c| holds(c, has, last)).collect::<Option<Vec<_>>>()?.into_iter().any(|v| v),
        })
    }
    let Some(v) = holds(c, &has, last) else { return Ok(unknown("2 つ以上の座標の関係は、列を代入して調べていません")) };
    let mut out = truth(v == (sign == '∈'), &format!("条件を{}", if v { "満たします" } else { "満たしません" }));
    out.note(format!("{} 番から先の座標は、どれも {} と読みました", last - 1, crate::views::set_of_sets::number_text(&rest)));
    Ok(Shaped::Scene(out))
}

/// 部分集合だけの行・定義の行
fn alone(x: Result<Subset, String>, name: Option<String>) -> Result<Shaped, String> {
    let marked = |s: Scene| {
        if let Some(n) = &name {
            crate::expand::mark_def_line(n, Some(s.kind.clone()));
        }
        Ok(Shaped::Scene(s))
    };
    let x = match x {
        Ok(x) => x,
        Err(why) => return Ok(unknown(&why)),
    };
    let Some(c) = &x.cond else {
        let mut s = Scene::new(format!("{} の部分集合（開か閉かは、まだ決められません）", x.space.text));
        s.note(FORMS);
        return marked(s);
    };
    let f = judged(c, &x.space);
    let kind = if f.empty {
        "空集合（開かつ閉）".to_string()
    } else if f.product == f.boxed {
        format!("直積の位相でも箱の位相でも{}", worded(f.product))
    } else {
        format!("直積の位相で{}・箱の位相で{}", worded(f.product), worded(f.boxed))
    };
    let mut s = Scene::new(format!("{} の部分集合。{kind}", x.space.text));
    explain(&mut s, &x, &f);
    marked(s)
}
