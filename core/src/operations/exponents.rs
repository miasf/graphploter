//! 文字の回数の冪の法則 $a^{\star(m+n)}=a^{\star m}\star a^{\star n}$・$(a^{\star m})^{\star n}=a^{\star mn}$・$(a\star b)^{\star n}=a^{\star n}\star b^{\star n}$
//! （文書 43 の OP6 の残り）。$m,n$ は $\forall m,n\in\mathbb N$ で動く文字（$1$ 回から）、$a,b$ は数か、台を動く文字。
//!
//! - 演算が結合（・交換）と示せたら、両辺を「どの元を何回、どの順に掛けるか」にそろえる。同じ形になれば、どの回数でも真
//! - ならなければ（結合でないときも）、回数を 1〜3 にした文を 1 つずつ調べ、成り立たないものがあれば反例つきで偽
//! - どちらでもなければ、決められないと言う

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::{close, name, paged, sign_at, Key};
use crate::eval::Params;
use crate::scene::Scene;
use crate::structure::laws::{asked, Outcome};
use crate::views::Row;

/// 回数の式: 文字の積（並べ替え済み）→ 係数
type Count = BTreeMap<Vec<String>, u64>;

/// 演算の式
#[derive(Debug, Clone, PartialEq)]
enum Word {
    /// 文字か数の文
    One(String),
    Op(Box<Word>, Box<Word>),
    Pow(Box<Word>, Count),
}

/// 読めた行
#[derive(Debug, Clone)]
struct Law {
    /// 演算の、見せ方と画面での名前
    shown: String,
    page: String,
    /// 回数の文字
    counts: Vec<String>,
    /// 動く元の文字と台
    letters: Vec<(String, String)>,
    left: Word,
    right: Word,
}

thread_local! {
    static SHOWN: RefCell<Vec<Law>> = const { RefCell::new(Vec::new()) };
}

const ROW: &str = "@operationexponent(";

fn times(a: &Count, b: &Count) -> Count {
    let mut out = Count::new();
    for (x, c) in a {
        for (y, d) in b {
            let mut k = [x.clone(), y.clone()].concat();
            k.sort();
            *out.entry(k).or_insert(0) += c * d;
        }
    }
    out
}

fn plus(a: &Count, b: &Count) -> Count {
    let mut out = a.clone();
    b.iter().for_each(|(k, v)| *out.entry(k.clone()).or_insert(0) += v);
    out
}

struct Reader<'a> {
    cs: Vec<char>,
    at: usize,
    key: &'a Key,
    counts: &'a [String],
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.cs.get(self.at) == Some(&' ') {
            self.at += 1;
        }
    }

    fn sign(&mut self) -> bool {
        self.skip();
        let hit = sign_at(&self.cs, self.at).filter(|s| s.0 == *self.key);
        self.at = hit.as_ref().map_or(self.at, |s| s.1);
        hit.is_some()
    }

    /// 回数の式 m+n・mn・2n+1
    fn count(text: &str, counts: &[String]) -> Option<Count> {
        let mut out = Count::new();
        let bare = crate::algebra::read::parens(text.trim()).unwrap_or(text);
        for part in crate::views::split_outside(bare, '+')? {
            let mut one = Count::from([(Vec::new(), 1)]);
            let toks = crate::parser::tokenize(&part.text).ok()?;
            for t in &toks {
                let f = match &t.tok {
                    crate::parser::Tok::Num(v) if v.fract() == 0.0 && *v >= 1.0 && *v < 1000.0 => Count::from([(Vec::new(), *v as u64)]),
                    crate::parser::Tok::Var(v) if counts.contains(v) => Count::from([(vec![v.clone()], 1)]),
                    crate::parser::Tok::Star | crate::parser::Tok::Eof => continue,
                    _ => return None,
                };
                one = times(&one, &f);
            }
            out = plus(&out, &one);
        }
        (!out.is_empty()).then_some(out)
    }

    fn factor(&mut self) -> Option<Word> {
        self.skip();
        let mut w = if self.cs.get(self.at) == Some(&'(') {
            let end = close(&self.cs, self.at)?;
            let inner: String = self.cs[self.at + 1..end].iter().collect();
            self.at = end + 1;
            let mut r = Reader { cs: inner.chars().collect(), at: 0, key: self.key, counts: self.counts };
            match r.whole() {
                Some(w) => w,
                None if inner.trim().trim_start_matches(['-', '−']).parse::<f64>().is_ok() => Word::One(inner.trim().replace('−', "-")),
                None => return None,
            }
        } else {
            let from = self.at;
            while self.cs.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                self.at += 1;
            }
            if self.at == from {
                if !self.cs.get(from).is_some_and(|c| c.is_ascii_lowercase()) {
                    return None;
                }
                self.at += 1;
                if self.cs.get(self.at) == Some(&'_') {
                    self.at += 1;
                    while self.cs.get(self.at).is_some_and(char::is_ascii_digit) {
                        self.at += 1;
                    }
                }
            }
            Word::One(self.cs[from..self.at].iter().collect())
        };
        loop {
            self.skip();
            if self.cs.get(self.at) != Some(&'^') || self.cs.get(self.at + 1) != Some(&'(') {
                return Some(w);
            }
            let end = close(&self.cs, self.at + 1)?;
            self.at += 2;
            if !self.sign() {
                return None;
            }
            let n: String = self.cs[self.at..end].iter().collect();
            w = Word::Pow(Box::new(w), Reader::count(&n, self.counts)?);
            self.at = end + 1;
        }
    }

    fn whole(&mut self) -> Option<Word> {
        let mut w = self.factor()?;
        while self.sign() {
            w = Word::Op(Box::new(w), Box::new(self.factor()?));
        }
        self.skip();
        (self.at == self.cs.len()).then_some(w)
    }
}

/// 冪の回数に、∀ m∈ℕ の文字を使った行か（使っていれば、印の行に替える中身）
fn read(line: &str, declared: &dyn Fn(&Key) -> Option<Key>) -> Option<Law> {
    let (mut counts, mut letters) = (Vec::new(), Vec::new());
    let mut rest = line.trim();
    while let Some(r) = rest.strip_prefix("@forall(") {
        let cs: Vec<char> = "(".chars().chain(r.chars()).collect();
        let end = close(&cs, 0)?;
        let one: String = cs[1..end].iter().collect();
        let (n, set) = one.split_once('∈').map_or((one.as_str(), "ℝ"), |(n, s)| (n, s));
        if !name(n) {
            return None;
        }
        if set.trim() == "ℕ" { counts.push(n.trim().to_string()) } else { letters.push((n.trim().to_string(), set.trim().to_string())) }
        rest = r[cs[1..=end].iter().map(|c| c.len_utf8()).sum()..].trim_start_matches([' ', ',']);
    }
    let cs: Vec<char> = rest.chars().collect();
    let at = (0..cs.len()).find(|&k| cs[k] == '^' && cs.get(k + 1) == Some(&'(') && sign_at(&cs, k + 2).is_some())?;
    let key = sign_at(&cs, at + 2)?.0;
    let (l, r) = rest.split_once('=')?;
    // 冪の回数に使っていない ℕ の文字は、ℕ を動く元
    let used = |n: &String| cs.windows(2).enumerate().any(|(k, w)| w == ['^', '('] && close(&cs, k + 1).is_some_and(|e| cs[k + 2..e].iter().collect::<String>().contains(n.as_str())));
    let (counts, elements): (Vec<String>, Vec<String>) = counts.into_iter().partition(used);
    letters.extend(elements.into_iter().map(|n| (n, "ℕ".to_string())));
    if counts.is_empty() {
        return None;
    }
    let side = |t: &str| Reader { cs: t.chars().collect(), at: 0, key: &key, counts: &counts }.whole();
    let (left, right) = (side(l)?, side(r)?);
    let key = declared(&key)?;
    Some(Law { shown: key.shown(), page: key.page(), counts, letters, left, right })
}

/// 文字の回数の冪の行を、印に。`declared`: 決まりの式のある演算（添字を省いた記号なら、付けたもの）
pub(super) fn take(rows: &mut [String], declared: &dyn Fn(&Key) -> Option<Key>) {
    SHOWN.with(|s| s.borrow_mut().clear());
    for r in rows.iter_mut() {
        if let Some(law) = read(r, declared) {
            *r = SHOWN.with(|s| {
                let mut s = s.borrow_mut();
                s.push(law);
                format!("{ROW}{})", s.len() - 1)
            });
        }
    }
}

/// そろえた形: 掛ける順の、元と回数。交換できれば、元の名前の順
fn normal(w: &Word, swaps: bool) -> Vec<(Word, Count)> {
    let mut out: Vec<(Word, Count)> = match w {
        Word::One(_) => vec![(w.clone(), Count::from([(Vec::new(), 1)]))],
        Word::Op(l, r) => [normal(l, swaps), normal(r, swaps)].concat(),
        Word::Pow(b, n) => {
            let inner = normal(b, swaps);
            match &inner[..] {
                _ if swaps => inner.iter().map(|(x, k)| (x.clone(), times(k, n))).collect(),
                [(x, k)] => vec![(x.clone(), times(k, n))],
                // 交換できなければ、(a⋆b)^n はひとかたまり（中はそろえた形で）
                _ => {
                    let mut parts = inner.into_iter().map(|(x, k)| Word::Pow(Box::new(x), k));
                    let first = parts.next().unwrap_or(Word::One(String::new()));
                    vec![(parts.fold(first, |a, b| Word::Op(Box::new(a), Box::new(b))), n.clone())]
                }
            }
        }
    };
    if swaps {
        out.sort_by_key(|(x, _)| format!("{x:?}"));
    }
    let mut joined: Vec<(Word, Count)> = Vec::new();
    for (x, k) in out {
        match joined.last_mut() {
            Some((y, n)) if *y == x => *n = plus(n, &k),
            _ => joined.push((x, k)),
        }
    }
    joined
}

/// 回数の値
fn number(c: &Count, at: &BTreeMap<String, u64>) -> u64 {
    c.iter().map(|(v, k)| k * v.iter().map(|n| at[n]).product::<u64>()).sum()
}

/// 回数を数にして、呼び出し `call` の式に（左から順に掛ける）
fn text(w: &Word, call: &str, at: &BTreeMap<String, u64>) -> String {
    match w {
        Word::One(t) => t.clone(),
        Word::Op(l, r) => format!("{call}({},{})", text(l, call, at), text(r, call, at)),
        Word::Pow(b, n) => {
            let b = text(b, call, at);
            (1..number(n, at)).fold(b.clone(), |out, _| format!("{call}({out},{b})"))
        }
    }
}

/// 印の行の答え（印の行でなければ None）
pub(crate) fn row(row: &Row) -> Option<Scene> {
    let k: usize = row.source.trim().strip_prefix(ROW)?.strip_suffix(')')?.parse().ok()?;
    let law = SHOWN.with(|s| s.borrow().get(k).cloned())?;
    crate::expand::note_used(&law.page);
    let s = answer(&law, row.params);
    crate::expand::set_kind(s.kind.clone());
    Some(s)
}

fn answer(law: &Law, params: &Params) -> Scene {
    let s = &law.shown;
    let open = |why: String| {
        let mut out = Scene::new("真か偽か、この方法では決められません");
        out.note(why);
        out
    };
    let Some(own) = paged(&law.page).filter(|t| !t.general) else {
        return open(format!("回数が文字の冪の法則は、数の演算 {s} だけで調べられます"));
    };
    let call = own.call.clone();
    // 結合・交換は、宣言した台か、文字の動く台（1 つだけのとき）で
    let typed = own.on.clone().and_then(|on| (on[0] == on[2] && on[1] == on[2]).then(|| on[0].clone())).filter(|g| !name(g) || crate::expand::current_defs().get(g).is_some() || crate::expand::set_def(g).is_some());
    let mut sets: Vec<&String> = law.letters.iter().map(|l| &l.1).collect();
    sets.dedup();
    let set = typed.unwrap_or_else(|| if let [one] = sets[..] { one.clone() } else { "ℝ".into() });
    let all = |v: &str| v.chars().map(|c| format!("@forall({c}∈{set}) ")).collect::<String>();
    let shut = || asked(&format!("{}{call}(p,q)∈{set}", all("pq")), params).holds();
    let joins = asked(&format!("{}{call}({call}(p,q),r)={call}(p,{call}(q,r))", all("pqr")), params).holds() && (set == "ℝ" || shut());
    if joins {
        let swaps = asked(&format!("{}{call}(p,q)={call}(q,p)", all("pq")), params).holds();
        for by in [false, true] {
            if (!by || swaps) && normal(&law.left, by) == normal(&law.right, by) {
                let mut out = Scene::new("成り立つ（真）");
                out.note(format!("{s} は{}（式の計算で確かめた）なので、括弧{}を気にせず数えられます。どちらも、同じ元を同じ回数だけ掛けたもの（{} は 1 以上のどの整数でも）", if by { "結合・交換" } else { "結合" }, if by { "と順番" } else { "の付け方" }, law.counts.join("・")));
                return out;
            }
        }
    }
    // 回数を小さい数にして
    let quantified: String = law.letters.iter().map(|(n, set)| format!("@forall({n}∈{set}) ")).collect();
    let n = law.counts.len();
    let mut settled = true;
    for code in 0..3usize.pow(n as u32) {
        let at: BTreeMap<String, u64> = law.counts.iter().enumerate().map(|(k, c)| (c.clone(), (code / 3usize.pow(k as u32) % 3 + 1) as u64)).collect_tree();
        let told = |more: &str| at.iter().map(|(n, v)| format!("{n} = {v}")).chain((!more.is_empty()).then(|| more.to_string())).collect::<Vec<_>>().join(", ");
        match asked(&format!("{quantified}{}={}", text(&law.left, &call, &at), text(&law.right, &call, &at)), params) {
            Outcome::Fails(why) => {
                let mut out = Scene::new(format!("成り立たない（偽）。反例: {}", told(&why)));
                out.note(format!("冪 a^({s} n) は、左から順に掛けた値{}", if joins { "" } else { "。結合でない演算では、掛ける順で値が変わります" }));
                return out;
            }
            o => settled &= o.holds(),
        }
    }
    open(if settled { format!("{} が 1〜3 のときは、どれも成り立ちます。どの回数でも成り立つとは、示せていません", law.counts.join("・")) } else { "回数を小さい数にした文も、決められませんでした".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law(line: &str) -> Law {
        read(line, &|k| Some(k.clone())).unwrap_or_else(|| panic!("{line}"))
    }

    #[test]
    fn the_same_elements_the_same_number_of_times() {
        let same = |line: &str, swaps: bool| {
            let l = law(line);
            normal(&l.left, swaps) == normal(&l.right, swaps)
        };
        let mn = "@forall(m∈ℕ) @forall(n∈ℕ) ";
        assert!(same(&format!("{mn}a^(⋆(m+n))=a^(⋆m)⋆a^(⋆n)"), false));
        assert!(same(&format!("{mn}(a^(⋆m))^(⋆n)=a^(⋆mn)"), false));
        assert!(!same(&format!("{mn}(a^(⋆m))^(⋆n)=a^(⋆(m+n))"), false));
        assert!(!same("@forall(n∈ℕ) (a⋆b)^(⋆n)=a^(⋆n)⋆b^(⋆n)", false));
        assert!(same("@forall(n∈ℕ) (a⋆b)^(⋆n)=a^(⋆n)⋆b^(⋆n)", true));
        assert!(same("@forall(n∈ℕ) a^(⋆(n+1))=a⋆a^(⋆n)", false));
        assert!(!same("@forall(n∈ℕ) a^(⋆(n+1))=a⋆b^(⋆n)", true));
        assert!(same("@forall(n∈ℕ) (a⋆b)^(⋆(2n))=((a⋆b)^(⋆n))^(⋆2)", false));
    }

    #[test]
    fn counts_become_numbers() {
        let l = law("@forall(a∈ℝ) @forall(n∈ℕ) (a⋆2)^(⋆n)=a^(⋆(2n+1))");
        let at = BTreeMap::from([("n".to_string(), 2)]);
        assert_eq!(text(&l.left, "f", &at), "f(f(a,2),f(a,2))");
        assert_eq!(text(&l.right, "f", &at), "f(f(f(f(a,a),a),a),a)");
        // 回数が数だけの行は、今までの道
        assert!(read("@forall(a∈ℝ) a^(⋆2)=a", &|k| Some(k.clone())).is_none());
    }
}
