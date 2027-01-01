//! 決めていない有限群の、部分群・位数・指数・準同型の文: $H\le G$ の下の $\lvert H\rvert\mid\lvert G\rvert$・$\lvert G\rvert=\lvert H\rvert[G:H]$、
//! $f:G\to K$ の下の $\lvert G\rvert=\lvert\ker f\rvert\lvert\operatorname{im}f\rvert$・$G/\ker f\cong\operatorname{im}f$。
//!
//! # 個数の文
//!
//! 群・部分群の位数を自然数の文字に置き、定理を条件にして、整数の文として判定する:
//!
//! | 行 | 条件 |
//! |---|---|
//! | $H\le G$（ラグランジュの定理） | $\lvert G\rvert=\lvert H\rvert\cdot i$。$[G:H]$ と $\lvert G/H\rvert$ は $\lvert G\rvert/\lvert H\rvert$ |
//! | $f:G\to K$（準同型定理） | $\lvert G\rvert=\lvert\ker f\rvert\lvert\operatorname{im}f\rvert$、$\lvert\operatorname{im}f\rvert\mid\lvert K\rvert$ |
//! | $a\in G$ | $\operatorname{ord}(a)\mid\lvert G\rvert$。$a^m=e$ は $\operatorname{ord}(a)\mid m$ |
//! | $H,K\le G$ | $\lvert H\cap K\rvert$ は $\lvert H\rvert$・$\lvert K\rvert$ の約数、$\lvert HK\rvert=\lvert H\rvert\lvert K\rvert/\lvert H\cap K\rvert$ |
//!
//! 割り切る条件だけの反例は、巡回群で本当に作れる（位数 $n$ の巡回群には、どの約数の位数の部分群・元もある）ので、偽と言える。
//! $\lvert H\cap K\rvert$ の入った文は、作れるとは限らないので、偽とは言わない。
//!
//! # 正規・部分群・同型の文
//!
//! 核・中心・交換子群・正規部分群どうしの共通部分と積・指数 2 の部分群は正規、という決まりと、3 つの同型定理から示す（[`Known`]）。
//! 示せないものは、$S_3$・$A_4$ の部分群を全部入れて、反例を探す（[`refuted`]）

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::groups::read::{Line, E};
use crate::groups::table::Group;
use crate::parser::parse_formula;

const NAMES: &[&str] = &["G", "H", "K", "L", "M", "N"];

/// 群の言葉の行を読む。最大公約数・最小公倍数は、1 つの言葉として
pub(super) fn read_line(l: &str) -> Option<Line> {
    let worded = ["gcd", "lcm"].iter().fold(l.to_string(), |t, w| if t.contains(&format!("{{{w}}}")) { t } else { t.replace(w, &format!("{{{w}}}")) });
    crate::groups::read::line(&worded)
}

fn group_name(e: &E) -> Option<&str> {
    match e {
        E::Name(n) if NAMES.contains(&n.as_str()) => Some(n),
        _ => None,
    }
}

/// 位数の式を整数の文字に
struct Sizes {
    /// 群の名前（`H`・`ker f`）と、位数の式
    of: Vec<(String, String)>,
    /// 使った文字と、その意味（反例の書き方）
    letters: Vec<(char, String)>,
    /// 文字の条件
    given: Vec<String>,
    /// 利用者の書いた数の文字
    numbers: Vec<char>,
    elements: Vec<(String, String)>,
    maps: Vec<(String, E, E)>,
    /// 共通部分の位数を使ったか
    meets: bool,
}

impl Sizes {
    fn fresh(&mut self, what: &str) -> char {
        let c = "ghkcdjlmnopqrstuvab".chars().find(|c| !self.numbers.contains(c) && self.letters.iter().all(|l| l.0 != *c)).unwrap_or('f');
        self.letters.push((c, what.to_string()));
        c
    }

    fn look(&self, key: &str) -> Option<String> {
        self.of.iter().find(|x| x.0 == key).map(|x| x.1.clone())
    }

    /// 名前の付いた群の位数（はじめてなら、新しい文字）
    fn named(&mut self, n: &str) -> String {
        if let Some(t) = self.look(n) {
            return t;
        }
        let c = self.fresh(&format!("|{n}|")).to_string();
        self.of.push((n.to_string(), c.clone()));
        c
    }

    /// 部分群 `small` ≤ `big`: 初めの 1 つは |big| = |small|·i と置き、ほかは割り切る条件に
    fn below(&mut self, small: &str, big: &str) {
        let s = self.named(small);
        match self.look(big) {
            None => {
                let i = self.fresh(&format!("[{big}:{small}]"));
                self.of.push((big.to_string(), format!("({s})*{i}")));
            }
            Some(b) => self.given.push(format!("({s})∣({b})")),
        }
    }

    fn map(&mut self, f: &str) -> Option<(String, String)> {
        let (_, from, to) = self.maps.iter().find(|m| m.0 == f)?.clone();
        let (kernel, image) = (format!("ker {f}"), format!("im {f}"));
        if let (Some(k), Some(m)) = (self.look(&kernel), self.look(&image)) {
            return Some((k, m));
        }
        let (k, m) = (self.named(&kernel), self.named(&image));
        let from = group_name(&from)?.to_string();
        match self.look(&from) {
            None => self.of.push((from, format!("({k})*({m})"))),
            Some(g) => self.given.push(format!("({g})=({k})*({m})")),
        }
        if let Some(to) = group_name(&to) {
            let to = self.named(to);
            self.given.push(format!("({m})∣({to})"));
        }
        Some((k, m))
    }

    fn size(&mut self, e: &E) -> Option<String> {
        if let Some(n) = group_name(e) {
            return Some(self.named(n));
        }
        Some(match e {
            E::Bin('/', a, b) => format!("(({})/({}))", self.size(a)?, self.size(b)?),
            E::Bin('×', a, b) => format!("({})*({})", self.size(a)?, self.size(b)?),
            E::Bin('∩', a, b) => self.meet(a, b)?,
            E::Bin('*' | '∘' | '·', a, b) if group_name(a).is_some() && group_name(b).is_some() => {
                let c = self.meet(a, b)?;
                format!("((({})*({}))/({c}))", self.size(a)?, self.size(b)?)
            }
            E::Word("ker", _, v) => match v.as_slice() {
                [E::Name(f)] => self.map(f)?.0,
                _ => return None,
            },
            E::Word("im", _, v) => match v.as_slice() {
                [E::Name(f)] => self.map(f)?.1,
                _ => return None,
            },
            E::Gen(v, _) => match v.as_slice() {
                [E::Name(a)] => self.order(a)?,
                _ => return None,
            },
            _ => return None,
        })
    }

    fn meet(&mut self, a: &E, b: &E) -> Option<String> {
        let (x, y) = (group_name(a)?.to_string(), group_name(b)?.to_string());
        self.meets = true;
        for key in [format!("{x}∩{y}"), format!("{y}∩{x}")] {
            if let Some(t) = self.look(&key) {
                return Some(t);
            }
        }
        let (p, q) = (self.named(&x), self.named(&y));
        let c = self.named(&format!("{x}∩{y}"));
        self.given.extend([format!("({c})∣({p})"), format!("({c})∣({q})")]);
        Some(c)
    }

    /// 元の位数
    fn order(&mut self, a: &str) -> Option<String> {
        let g = self.elements.iter().find(|x| x.0 == a)?.1.clone();
        let key = format!("ord({a})");
        if let Some(t) = self.look(&key) {
            return Some(t);
        }
        let g = self.named(&g);
        let c = self.fresh(&key).to_string();
        self.of.push((key, c.clone()));
        self.given.push(format!("({c})∣({g})"));
        Some(c)
    }

    fn number(&mut self, e: &E) -> Option<String> {
        Some(match e {
            E::Num(n) => format!("({n})"),
            E::Name(n) if n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "e" && self.elements.iter().all(|x| x.0 != *n) => {
                let c = n.chars().next()?;
                // 新しい文字と重ならないように、先に覚えてある
                self.numbers.contains(&c).then(|| n.clone())?
            }
            E::Word("abs", _, v) => match v.as_slice() {
                [x] => self.size(x)?,
                _ => return None,
            },
            E::Word("ord", _, v) => match v.as_slice() {
                [E::Name(a)] => self.order(a)?,
                [x] => self.size(x)?,
                _ => return None,
            },
            E::Word(w @ ("gcd" | "lcm"), _, v) if v.len() == 2 => format!("{w} ({},{})", self.number(&v[0])?, self.number(&v[1])?),
            E::Index(a, b) => {
                let (g, h) = (self.size(a)?, self.size(b)?);
                // |G| = |H|·i と置いてあれば、i
                g.strip_prefix(&format!("({h})*")).filter(|i| i.len() == 1).map_or_else(|| format!("(({g})/({h}))"), ToString::to_string)
            }
            E::Bin(op @ ('+' | '-' | '/'), a, b) => format!("(({}){op}({}))", self.number(a)?, self.number(b)?),
            E::Bin('*' | '·', a, b) => format!("(({})*({}))", self.number(a)?, self.number(b)?),
            E::Bin('^', a, b) => format!("(({})^({}))", self.number(a)?, self.number(b)?),
            E::Neg(a) => format!("(-({}))", self.number(a)?),
            _ => return None,
        })
    }

    fn statement(&mut self, e: &E) -> Option<String> {
        let list = |s: &mut Sizes, v: &[E], by: &str| -> Option<String> { Some(v.iter().map(|e| s.statement(e).map(|t| format!("({t})"))).collect::<Option<Vec<_>>>()?.join(by)) };
        Some(match e {
            E::And(v) => list(self, v, "∧")?,
            E::Or(v) => list(self, v, "∨")?,
            E::Not(a) => format!("¬({})", self.statement(a)?),
            E::Imp(a, b) => format!("({})⇒({})", self.statement(a)?, self.statement(b)?),
            E::Iff(a, b) => format!("({})⇔({})", self.statement(a)?, self.statement(b)?),
            // a^m = e
            E::Rel('=', a, b) if matches!(&**b, E::Num(1)) || matches!(&**b, E::Name(n) if n == "e") => match &**a {
                E::Bin('^', x, m) if matches!(&**x, E::Name(n) if self.elements.iter().any(|y| y.0 == *n)) => {
                    let E::Name(x) = &**x else { return None };
                    let o = self.order(x)?;
                    format!("({o})∣({})", self.number(m)?)
                }
                a => format!("{}={}", self.number(a)?, self.number(b)?),
            },
            // H ∩ K = {e}
            E::Rel('=', a, b) if matches!(&**b, E::List(v) if v.len() == 1) && matches!(&**a, E::Bin('∩', ..)) => format!("{}=1", self.size(a)?),
            E::Rel(op @ ('=' | '∣' | '<' | '>' | '≤' | '≥' | '≠'), a, b) => format!("{}{}{}", self.number(a)?, match op { '≤' => "<=".to_string(), '≥' => ">=".to_string(), c => c.to_string() }, self.number(b)?),
            _ => return None,
        })
    }
}

/// 小文字 1 つの名前
fn letters_of(e: &E, out: &mut Vec<char>) {
    let text = format!("{e:?}");
    for part in text.split("Name(\"").skip(1) {
        let n = part.split('"').next().unwrap_or("");
        let mut c = n.chars();
        if let (Some(a), None) = (c.next(), c.next()) {
            if a.is_ascii_lowercase() {
                out.push(a);
            }
        }
    }
}

/// 上の行から分かる、部分群・正規・可換
#[derive(Default)]
struct Known {
    /// (H, G): H ≤ G
    under: Vec<(E, E)>,
    normal: Vec<(E, E)>,
    abelian: Vec<E>,
    half: Vec<(E, E)>,
    maps: Vec<(String, E, E)>,
}

impl Known {
    fn assume(&mut self, e: &E) -> bool {
        match e {
            E::And(v) => v.iter().fold(true, |ok, e| self.assume(e) && ok),
            E::Rel('≤' | '⊆', a, b) => {
                self.under.push(((**a).clone(), (**b).clone()));
                true
            }
            E::Rel('⊴', a, b) => {
                self.normal.push(((**a).clone(), (**b).clone()));
                true
            }
            E::Rel('=', a, b) => match (&**a, &**b) {
                (E::Index(g, h), E::Num(2)) | (E::Num(2), E::Index(g, h)) => {
                    self.half.push(((**h).clone(), (**g).clone()));
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn is_normal(&self, x: &E, g: &E, depth: usize) -> bool {
        if depth == 0 {
            return false;
        }
        let same = |v: &[(E, E)]| v.iter().any(|(a, b)| a == x && b == g);
        x == g
            || same(&self.normal)
            || same(&self.half)
            || self.abelian.contains(g) && self.is_under(x, g, depth - 1)
            || match x {
                E::Word("ker", _, v) => matches!(v.as_slice(), [E::Name(f)] if self.maps.iter().any(|m| m.0 == *f && m.1 == *g)),
                E::Word("Z", _, v) => v.as_slice() == [g.clone()],
                E::Call(z, v) => matches!(&**z, E::Name(n) if n == "Z") && v.as_slice() == [g.clone()],
                E::Bracket(a, b) => self.is_normal(a, g, depth - 1) && self.is_normal(b, g, depth - 1),
                E::Bin('∩' | '*' | '·', a, b) => self.is_normal(a, g, depth - 1) && self.is_normal(b, g, depth - 1),
                E::List(v) => matches!(v.as_slice(), [E::Name(e)] if e == "e") || v.as_slice() == [E::Num(1)],
                _ => false,
            }
    }

    fn is_under(&self, x: &E, g: &E, depth: usize) -> bool {
        if depth == 0 {
            return false;
        }
        self.is_normal(x, g, depth - 1)
            || self.under.iter().chain(&self.normal).chain(&self.half).any(|(a, b)| a == x && (b == g || b != x && self.is_under(b, g, depth - 1)))
            || match x {
                E::Word("im", _, v) => matches!(v.as_slice(), [E::Name(f)] if self.maps.iter().any(|m| m.0 == *f && m.2 == *g)),
                E::Bin('∩', a, b) => self.is_under(a, g, depth - 1) && self.is_under(b, g, depth - 1),
                E::Bin('*' | '·', a, b) => self.is_under(a, g, depth - 1) && self.is_normal(b, g, depth - 1) || self.is_normal(a, g, depth - 1) && self.is_under(b, g, depth - 1),
                _ => false,
            }
    }

    /// 3 つの同型定理
    fn same_shape(&self, a: &E, b: &E) -> bool {
        let E::Bin('/', top, down) = a else { return false };
        // G/ker f ≅ im f
        if let (E::Word("ker", _, v), E::Word("im", _, w)) = (&**down, b) {
            return v == w && matches!(v.as_slice(), [E::Name(f)] if self.maps.iter().any(|m| m.0 == *f && m.1 == **top));
        }
        let E::Bin('/', p, q) = b else { return false };
        // HN/N ≅ H/(H∩N)
        if let (E::Bin('*' | '·', x, y), E::Bin('∩', u, v)) = (&**top, &**q) {
            let pair = |h: &E, n: &E| *n == **down && *h == **p && (**u == *h && **v == *n || **u == *n && **v == *h);
            let over = |n: &E| self.normal.iter().any(|(a, _)| a == n);
            return (pair(x, y) || pair(y, x)) && over(down);
        }
        // (G/N)/(M/N) ≅ G/M
        if let (E::Bin('/', g, n), E::Bin('/', m, l)) = (&**top, &**down) {
            return n == l && g == p && m == q && self.is_normal(n, g, 4) && self.is_normal(m, g, 4);
        }
        false
    }

    fn shown(&self, e: &E) -> bool {
        match e {
            E::And(v) => v.iter().all(|e| self.shown(e)),
            E::Rel('⊴', a, b) => self.is_normal(a, b, 5),
            E::Rel('≤' | '⊆', a, b) => self.is_under(a, b, 5),
            E::Rel('≅', a, b) => a == b || self.same_shape(a, b) || self.same_shape(b, a),
            _ => false,
        }
    }
}

/// $S_3$・$A_4$ の部分群を全部入れて、条件の行が全部成り立ち、この行だけが成り立たないもの
fn refuted(own: &str, given: &[String], names: &[String], sheet: &Sheet) -> Option<String> {
    let others: Vec<&String> = names.iter().filter(|n| *n != "G").collect();
    if others.is_empty() || others.len() > 2 || !names.iter().any(|n| n == "G") {
        return None;
    }
    let holds = |src: &str, row: &str| -> Option<bool> {
        let mut rows = [row.to_string()];
        crate::groups::open(src, &mut rows, sheet.params).ok()?;
        let kind = crate::groups::shown(&rows[0])?.kind;
        if kind.starts_with("成り立つ") { Some(true) } else { kind.starts_with("成り立たない").then_some(false) }
    };
    let s = Group::symmetric(3).ok()?;
    let all = s.subgroups(&s.whole()).ok()?;
    let text = |h: &Vec<usize>| -> String {
        let gens = s.generators(h);
        if gens.is_empty() { "⦃e⦄".into() } else { format!("@gen({})", gens.iter().map(|k| s.labels[*k].clone()).collect::<Vec<_>>().join(",")) }
    };
    let size = all.len();
    for code in 0..size.pow(others.len() as u32) {
        let picks: Vec<String> = (0..others.len()).map(|k| text(&all[code / size.pow(k as u32) % size])).collect();
        let src = std::iter::once("G=S_3".to_string()).chain(others.iter().zip(&picks).map(|(n, t)| format!("{n}={t}"))).collect::<Vec<_>>().join("\n");
        if given.iter().all(|g| holds(&src, g) == Some(true)) && holds(&src, own) == Some(false) {
            return Some(std::iter::once("G = S_3".to_string()).chain(others.iter().zip(&picks).map(|(n, t)| format!("{n} = {}", t.replace("@gen(", "⟨").replace("))", ")⟩").replace("⦃e⦄", "{e}")))).collect::<Vec<_>>().join("、"));
        }
    }
    None
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let out = told(line.trim(), sheet, notes);
    Ok(crate::derivatives::elsewhere::settled(out, &[super::element_orders::read], line, sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && !l.is_empty()).collect();
    let about = |l: &str| l.contains(['⊴', ':', '→']) || l.contains("<=") || l.contains("abs(") || l.contains("{ord}") || l.contains('≅') || l.contains("群");
    if !about(t) && !above.iter().any(|l| about(l)) || t.contains(['⟦', ';']) {
        return None;
    }
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| matches!(read_line(l.trim()), Some(Line::Def(m, ..)) if m == n) || l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with('=')));
    let Some(Line::Row(own)) = read_line(t) else { return None };
    let (mut facts, mut sizes) = (Known::default(), Sizes { of: Vec::new(), letters: Vec::new(), given: Vec::new(), numbers: Vec::new(), elements: Vec::new(), maps: Vec::new(), meets: false });
    let mut names: Vec<String> = Vec::new();
    let mut given: Vec<(String, E)> = Vec::new();
    let mut unread = false;
    let mut grouped = false;
    let mut primes: Vec<String> = Vec::new();
    for l in &above {
        if let Some((n, w)) = l.split_once('は').map(|(n, w)| (n.trim(), w.trim())).filter(|(n, _)| NAMES.contains(n)) {
            if ["アーベル群", "可換群", "有限アーベル群", "巡回群", "有限巡回群"].contains(&w) {
                facts.abelian.push(E::Name(n.into()));
            } else if !["群", "有限群"].contains(&w) {
                unread = true;
            }
            grouped = true;
            continue;
        }
        if let Some((names, ..)) = super::whole_claims::ranged(l).filter(|r| r.1 == super::whole_claims::PRIMES) {
            primes.extend(names);
            continue;
        }
        match read_line(l) {
            Some(Line::Map(f, a, b, None)) if group_name(&a).is_some() => {
                facts.maps.push((f.clone(), a.clone(), b.clone()));
                sizes.maps.push((f, a, b));
                grouped = true;
            }
            Some(Line::Row(E::Rel('∈', a, g))) if group_name(&g).is_some() => match *a {
                E::Name(a) => {
                    grouped = true;
                    sizes.elements.push((a, group_name(&g)?.to_string()));
                }
                E::Tuple(v) => v.iter().for_each(|x| if let E::Name(a) = x { sizes.elements.push((a.clone(), group_name(&g).unwrap_or("G").to_string())) }),
                _ => unread = true,
            },
            Some(Line::Row(e)) => {
                grouped |= matches!(&e, E::Rel('≤' | '⊴', _, b) if group_name(b).is_some()) || matches!(&e, E::And(v) if v.iter().any(|e| matches!(e, E::Rel('≤' | '⊴', _, b) if group_name(b).is_some())));
                given.push((l.to_string(), e));
            }
            _ => unread |= NAMES.iter().any(|n| crate::generic::uses(l, n)),
        }
    }
    let own_group = matches!(&own, E::Rel('≤' | '⊴', _, b) if group_name(b).is_some()) || matches!(&own, E::Imp(a, _) if matches!(&**a, E::Rel('≤' | '⊴', _, b) if group_name(b).is_some())) || matches!(&own, E::Imp(a, _) if matches!(&**a, E::And(v) if v.iter().any(|e| matches!(e, E::Rel('≤' | '⊴', _, b) if group_name(b).is_some()))));
    if !grouped && !own_group {
        // [G:H] を使った行だけは、宣言が無くても H ≤ G
        let text = format!("{own:?}");
        if !text.contains("Index(") {
            return None;
        }
    }
    let all: String = format!("{own:?}{given:?}{:?}", sizes.maps);
    names.extend(NAMES.iter().filter(|n| all.contains(&format!("Name(\"{n}\")"))).map(|n| n.to_string()));
    if names.is_empty() || names.iter().any(|n| decided(n)) {
        return None;
    }
    let say = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    let whole = "決めていない群は、どの有限群でもと読みました";

    // 宣言の行 H ≤ G・H ⊴ G
    if let E::Rel(op @ ('≤' | '⊴'), a, b) = &own {
        if let (Some(h), Some(g)) = (group_name(a), group_name(b)) {
            given.iter().for_each(|(_, e)| {
                facts.assume(e);
            });
            if facts.shown(&own) && !(given.iter().any(|(_, e)| *e == own)) {
                notes.push(whole.into());
                return say("成り立つ（真）".into());
            }
            return say(format!("{h} が群 {g} の{}という条件です（下の行で使います）", if *op == '≤' { "部分群" } else { "正規部分群" }));
        }
    }
    // 「ならば」の左は条件に
    let mut claim = own.clone();
    let mut conditions: Vec<E> = given.iter().map(|g| g.1.clone()).collect();
    while let E::Imp(a, b) = claim {
        conditions.push(*a);
        claim = *b;
    }
    let mut shape: Vec<E> = Vec::new();
    for c in &conditions {
        let parts: Vec<E> = if let E::And(v) = c { v.clone() } else { vec![c.clone()] };
        for p in parts {
            if !facts.assume(&p) || matches!(p, E::Rel('=', ..)) {
                shape.push(p);
            }
        }
    }
    if facts.shown(&claim) {
        notes.push(whole.into());
        return say("成り立つ（真）。核・共通部分などが（正規）部分群になることと、準同型定理・同型定理から出ます".into());
    }
    if matches!(claim, E::Rel('⊴' | '≤' | '≅', ..)) {
        if !unread && facts.maps.is_empty() && facts.abelian.is_empty() {
            let rows: Vec<String> = given.iter().map(|g| g.0.clone()).collect();
            if let Some(at) = refuted(t, &rows, &names, sheet) {
                notes.push(whole.into());
                return say(format!("成り立たない（偽）。反例: {at}"));
            }
        }
        notes.push(whole.into());
        return say("真か偽か、この方法では決められません".into());
    }

    // 個数の文
    let mut used = Vec::new();
    conditions.iter().chain([&claim]).for_each(|e| letters_of(e, &mut used));
    used.retain(|c| *c != 'e' && sizes.elements.iter().all(|x| !x.0.starts_with(*c)) && sizes.maps.iter().all(|m| !m.0.starts_with(*c)));
    used.sort_unstable();
    used.dedup();
    sizes.numbers = used;
    // |G| = 12 のような行は、先に値を入れる
    for c in &shape {
        if let E::Rel('=', a, b) = c {
            let size = match &**b {
                E::Num(n) if *n >= 1 => Some(n.to_string()),
                E::Name(p) if primes.contains(p) => Some(p.clone()),
                _ => None,
            };
            if let (E::Word("abs", _, v), Some(n)) = (&**a, size) {
                if let [g] = v.as_slice() {
                    if let Some(g) = group_name(g).filter(|g| sizes.look(g).is_none()) {
                        sizes.of.push((g.to_string(), format!("({n})")));
                    }
                }
            }
        }
    }
    for (a, b) in facts.under.iter().chain(&facts.normal).chain(&facts.half) {
        if let (Some(a), Some(b)) = (group_name(a), group_name(b)) {
            if a != b {
                sizes.below(a, b);
            }
        }
    }
    // 宣言の無い [G:H]
    let text = format!("{claim:?}{conditions:?}");
    for (g, h) in NAMES.iter().flat_map(|g| NAMES.iter().map(move |h| (g, h))) {
        if text.contains(&format!("Index(Name(\"{g}\"), Name(\"{h}\"))")) && !facts.under.iter().chain(&facts.normal).chain(&facts.half).any(|(a, _)| group_name(a) == Some(h)) {
            sizes.below(h, g);
        }
    }
    let mut own_conditions: Vec<String> = Vec::new();
    for c in &shape {
        match sizes.statement(c) {
            Some(s) => own_conditions.push(format!("({s})")),
            None => unread = true,
        }
    }
    let goal = sizes.statement(&claim)?;
    let mut all: Vec<String> = sizes.given.iter().map(|g| format!("({g})")).collect();
    all.extend(own_conditions);
    let heads: String = sizes.letters.iter().map(|l| l.0).chain(sizes.numbers.iter().copied()).map(|c| if primes.contains(&c.to_string()) { format!("@forall({c}∈{}) ", super::whole_claims::PRIMES) } else { format!("@forall({c}∈ℕ) ") }).collect();
    let text = if all.is_empty() { format!("{heads}({goal})") } else { format!("{heads}(({})⇒({goal}))", all.join("∧")) };
    let f = parse_formula(&text, &[]).ok()?;
    notes.push(whole.into());
    match crate::expand::isolated(|| crate::judge::known(&f, sheet.params)) {
        Some((true, _)) => say("成り立つ（真）。部分群・元の位数が群の位数を割り切ること（ラグランジュの定理）などから、位数を自然数の文字にして確かめました".into()),
        Some((false, at)) if !unread && !sizes.meets => {
            let at: Vec<String> = at.iter().map(|(n, v)| match sizes.letters.iter().find(|l| n.len() == 1 && n.starts_with(l.0)) {
                Some(l) => format!("{} {v}", l.1),
                None => format!("{n} {v}"),
            }).collect();
            let constant = shape.is_empty() && matches!(&claim, E::Rel('=', _, b) if matches!(**b, E::Num(_)));
            if constant {
                return say("群の位数・指数についての条件です（下の行で使います）".into());
            }
            say(format!("成り立たない（偽）{}", if at.is_empty() { String::new() } else { format!("。反例（巡回群で作れます）: {}", at.join("、")) }))
        }
        _ => say("真か偽か、この方法では決められません".into()),
    }
}
