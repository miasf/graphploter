//! 剰余の集合 $G=\mathbb Z/n\mathbb Z$ を、集合の式・∀∃・部分集合の台に（文書 42 の ST4・D3）。
//!
//! 類は代表元 $0,\dots,n-1$ で持ち、$G$ を動く文字の入った等号は $G$ の中の等号 `mod((左)-(右),n)=0` に、所属は `mod(式,n)∈集合` に直す。
//! ∀・∃・部分集合・個数・図は、整数の有限集合の道がそのまま答える。
//!
//! - 類になるのは、$G$（と、$G$ から選んだ集合・角括弧で並べた $\{[0],[2]\}$）を動く文字と、角括弧 $[k]$ だけ。**束縛も角括弧も無い
//!   $2\cdot3=0$ は、ふつうの整数の文のまま**（書き方を変えずに意味を変えない）
//! - 類の計算は、和・差・積・整数のべきだけ。大小・割り算・文字の指数は、代表元の選び方で変わるので断る
//! - 2 つの法の類が混ざった式は断る

use super::{Read, Sheet};
use crate::generic::uses;
use crate::views::set_of_sets::{bare, braced, matching, outside, split};

/// 論理のつなぎ
const LOGIC: [char; 4] = ['∧', '∨', '⇒', '⇔'];
/// 等号・所属・包含・大小
const RELATIONS: [char; 15] = ['=', '≠', '∈', '∉', '⊆', '⊂', '⊊', '⊈', '⊄', '⊇', '⊃', '<', '>', '≤', '≥'];
/// 集合の演算
const SETS: [char; 4] = ['∪', '∩', '∖', '△'];

/// 類を集めた集合: 法と、代表元の集合の文
#[derive(Clone)]
struct Classes {
    n: String,
    text: String,
}

/// `ℤ/6ℤ`・`ℤ/(n)ℤ` の法の文
fn quotient(text: &str) -> Option<&str> {
    let t = text.trim().strip_prefix("ℤ/")?.strip_suffix('ℤ')?.trim();
    let t = if t.starts_with('(') && matching(t) == Some(t.len() - 1) { &t[1..t.len() - 1] } else { t };
    let name = t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase());
    (name || !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())).then_some(t)
}

/// 法が、1 以上の整数に決まっているか
fn settled(n: &str, sheet: &Sheet) -> Option<u64> {
    let v = n.parse::<f64>().ok().or_else(|| sheet.params.get(n).filter(|v| v.im == 0.0).map(|v| v.re))?;
    (v.fract() == 0.0 && (1.0..=1e4).contains(&v)).then_some(v as u64)
}

/// 代表元の全部
fn whole(n: &str) -> String {
    match n.parse::<u64>() {
        Ok(k) if k <= 64 => format!("⦃{}⦄", (0..k).map(|v| v.to_string()).collect::<Vec<_>>().join(",")),
        Ok(k) => format!("(ℤ∩[0,{}])", k - 1),
        Err(_) => format!("(ℤ∩[0,{n}-1])"),
    }
}

/// 文 `ℤ/6ℤ`、または行 $R=\mathbb Z/6\mathbb Z$ で決めた名前の、代表元の個数
pub(crate) fn residues(text: &str) -> Option<usize> {
    let count = |t: &str| quotient(t)?.parse::<usize>().ok().filter(|n| (1..=60).contains(n));
    if let Some(n) = count(text) {
        return Some(n);
    }
    let name = crate::views::set_of_sets::name_of(text)?;
    let defs = crate::expand::current_defs();
    let line = defs.views.get(&name)?.line.clone();
    count(line.split_once('=')?.1).inspect(|_| crate::expand::note_used(&name))
}

struct World<'a> {
    sheet: &'a Sheet<'a>,
    /// 類の集合の名前（書いてある行の順）
    names: Vec<(String, Classes)>,
    /// 角括弧の法（$\mathbb Z/n\mathbb Z$ の行が 1 つだけのとき）
    ring: Option<String>,
    used: Vec<String>,
}

/// 類を動く文字
type Env = Vec<(String, String)>;

/// 定義の行 `名前=右辺`
fn definition(line: &str) -> Option<(&str, &str)> {
    let (a, b) = line.split_once('=')?;
    let a = a.trim();
    let one = a.chars().next().is_some_and(char::is_alphabetic) && a.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_');
    (one && !b.trim().is_empty()).then(|| (a, b.trim()))
}

impl<'a> World<'a> {
    fn read(sheet: &'a Sheet<'a>) -> Option<World<'a>> {
        let mut w = World { sheet, names: Vec::new(), ring: None, used: Vec::new() };
        let mut rings: Vec<String> = Vec::new();
        for l in &sheet.lines {
            let of = definition(l).map_or(l.as_str(), |d| d.1);
            if let Some(n) = quotient(of).filter(|n| settled(n, sheet).is_some()) {
                if !rings.iter().any(|r| r == n) {
                    rings.push(n.into());
                }
            }
        }
        // 数の関係 x∼y⇔… があれば、角括弧はその関係の類（`class_sums`）
        if let ([n], false) = (rings.as_slice(), sheet.lines.iter().any(|l| crate::parser::relation_head(l).is_some())) {
            w.ring = Some(n.clone());
        }
        // 名前は、ほかの名前を使ってよいので、増えなくなるまで
        for _ in 0..8 {
            let before = w.names.len();
            for l in &sheet.lines {
                let Some((name, right)) = definition(l) else { continue };
                if w.names.iter().any(|x| x.0 == name) || sheet.params.contains_key(name) {
                    continue;
                }
                let found = match quotient(right) {
                    Some(n) => settled(n, sheet).map(|_| Classes { n: n.into(), text: whole(n) }),
                    None => w.set(right, &Vec::new()).ok().flatten().map(|c| Classes { n: c.n, text: name.into() }),
                };
                if let Some(c) = found {
                    w.names.push((name.into(), c));
                }
            }
            if w.names.len() == before {
                break;
            }
        }
        w.used.clear();
        (!w.names.is_empty() || !rings.is_empty() || sheet.lines.iter().any(|l| l.contains("ℤ/"))).then_some(w)
    }

    /// 類の集合なら、その法と代表元の集合。ふつうの集合なら None
    fn set(&mut self, text: &str, env: &Env) -> Result<Option<Classes>, String> {
        let t = bare(text);
        if let Some(n) = quotient(t) {
            if settled(n, self.sheet).is_none() {
                return Ok(None);
            }
            return Ok(Some(Classes { n: n.into(), text: whole(n) }));
        }
        if let Some((name, c)) = self.names.iter().find(|x| x.0 == t).cloned() {
            self.used.push(name);
            return Ok(Some(c));
        }
        // 単元の全部 G^×: 掛けて 1 になる相手のある類
        if let Some(base) = t.strip_suffix("^(×)") {
            return Ok(self.set(base, env)?.map(|c| Classes { text: format!("⦃u∣(u∈{0})∧(@exists(v∈{0}) mod(u*v-1,{1})=0)⦄", c.text, c.n), n: c.n }));
        }
        let ops = outside(t, |c| SETS.contains(&c));
        if !ops.is_empty() {
            let parts: Vec<Option<Classes>> = split(t, |c| SETS.contains(&c)).iter().map(|p| self.set(p, env)).collect::<Result<_, _>>()?;
            let Some(n) = parts.iter().flatten().next().map(|c| c.n.clone()) else { return Ok(None) };
            let mut out = String::new();
            for (k, p) in split(t, |c| SETS.contains(&c)).iter().enumerate() {
                if k > 0 {
                    out.push(ops[k - 1].1);
                }
                match &parts[k] {
                    Some(c) if c.n == n => out.push_str(&valued(c.clone()).text),
                    Some(c) => return Err(two(&n, &c.n)),
                    // G∖{0} の {0} は、類 [0]
                    None => out.push_str(&self.listed(p, &n)?),
                }
            }
            return Ok(Some(Classes { n, text: format!("({out})") }));
        }
        let Some(inner) = braced(t) else { return Ok(None) };
        let sides = split(inner, |c| c == '∣');
        match sides.as_slice() {
            [list] if list.contains("@gauss(") => {
                let Some(n) = self.ring.clone() else { return Ok(None) };
                Ok(Some(Classes { text: self.listed(t, &n)?, n }))
            }
            [head, cond] => {
                let cond = &*spelled(cond);
                // 条件の中の a∈G で、動く文字の法を決める
                let mut inside = env.clone();
                for p in pieces(cond) {
                    if let [(k, '∈')] = outside(p, |c| RELATIONS.contains(&c)).as_slice() {
                        let v = p[..*k].trim();
                        if v.chars().count() == 1 {
                            if let Some(c) = self.set(&p[k + '∈'.len_utf8()..], env)? {
                                inside.push((v.into(), c.n));
                            }
                        }
                    }
                }
                if inside.len() == env.len() {
                    return Ok(None);
                }
                let n = inside[env.len()].1.clone();
                let head = if inside.iter().any(|v| v.0 == *head) { head.to_string() } else { format!("mod({},{n})", self.value(head, &n, &inside)?) };
                Ok(Some(Classes { text: format!("⦃{head}∣{}⦄", self.statement(cond, &inside)?), n }))
            }
            _ => Ok(None),
        }
    }

    /// 部分集合の集合 $\{H\subseteq G\mid0\in H,\dots\}$ と、集合を並べた $\{\varnothing,\{0\},G\}$
    fn family(&mut self, text: &str) -> Result<Option<String>, String> {
        let Some(inner) = braced(bare(text)) else { return Ok(None) };
        if let [head, cond] = split(inner, |c| c == '∣').as_slice() {
            let at = outside(head, |c| RELATIONS.contains(&c));
            let [(k, sign @ ('⊆' | '⊂' | '⊊'))] = at.as_slice() else { return Ok(None) };
            let (h, over) = (head[..*k].trim(), &head[k + sign.len_utf8()..]);
            let Some(c) = self.set(over, &Vec::new())?.filter(|_| h.chars().count() == 1) else { return Ok(None) };
            // 条件の中の H は、類の集合
            self.names.insert(0, (h.into(), Classes { n: c.n, text: h.into() }));
            let cond = self.statement(cond, &Vec::new());
            self.names.remove(0);
            self.used.retain(|u| u != h);
            return Ok(Some(format!("⦃{h}{sign}{}∣{}⦄", c.text, cond?)));
        }
        let items = split(inner, |c| c == ',');
        if inner.contains('∣') || !items.iter().any(|i| self.names.iter().any(|n| n.0 == i.trim())) {
            return Ok(None);
        }
        let texts = items.iter().map(|i| Ok(self.set(i, &Vec::new())?.map_or_else(|| i.trim().to_string(), |c| c.text)));
        Ok(Some(format!("⦃{}⦄", texts.collect::<Result<Vec<_>, String>>()?.join(","))))
    }

    /// 剰余の群の写像 `f(x)=x%%3` の核 `@ker f`（群の行が 1 つだけのとき）
    fn kernel(&mut self, text: &str) -> Option<String> {
        let f = text.trim().strip_prefix("@ker")?.trim();
        let map = self.sheet.lines.iter().find_map(|l| {
            let (name, args) = crate::parser::definition_head(l)?;
            let (_, right) = l.split_once('=')?;
            (name == f && args.len() == 1 && (right.contains("%%") || right.contains("mod("))).then_some(())
        });
        let groups: Vec<&str> = self.sheet.lines.iter().filter_map(|l| definition(l)).filter(|d| quotient(d.1).is_some()).map(|d| d.0).collect();
        let (Some(()), [g]) = (map, groups.as_slice()) else { return None };
        let c = self.set(g, &Vec::new()).ok()??;
        Some(format!("⦃x∣(x∈{})∧({f}(x)=0)⦄", c.text))
    }

    /// 類の集合と比べる相手: 番号で動く整数の集合 `⦃3^(k)∣k∈ℕ⦄` は、その類（余りの周期 1 つ分で全部）
    fn turned(&mut self, text: &str, n: &str) -> Result<String, String> {
        let sides = braced(bare(text)).map(|i| split(i, |c| c == '∣')).unwrap_or_default();
        if let ([head, cond], Ok(_)) = (sides.as_slice(), n.parse::<u64>()) {
            // 法と互いに素な数のべき 2^k は、k が負でも、正のときと同じ類
            let unit = |v: &str| head.replace(' ', "").strip_suffix(&format!("^({v})")).is_some_and(|b| {
                matches!((b.parse::<i128>(), n.parse::<i128>()), (Ok(b), Ok(n)) if crate::rings::numbers::gcd(b, n) == 1)
            });
            let runs = match bare(cond).split_once('∈') {
                Some((v, over)) if over.trim() == "ℤ" && unit(v.trim()) => format!("{}∈ℕ", v.trim()),
                _ => cond.to_string(),
            };
            if let Some((list, _, used)) = super::number_theory::periodic(&format!("mod({head},{n})"), &runs, self.sheet.params) {
                self.used.extend(used);
                return Ok(format!("⦃{}⦄", list.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")));
            }
        }
        self.listed(text, n)
    }

    /// 並べた集合 `⦃[0],2⦄` の元を、代表元に
    fn listed(&mut self, text: &str, n: &str) -> Result<String, String> {
        let Some(inner) = braced(bare(text)).filter(|i| !i.contains('∣')) else { return Ok(text.trim().into()) };
        let parts = split(inner, |c| c == ',');
        let items = parts.iter().map(|e| {
            let v = self.value(e, n, &Vec::new())?;
            Ok(match (v.trim_matches(|c| c == '(' || c == ')').parse::<i64>(), n.parse::<i64>()) {
                (Ok(v), Ok(n)) => v.rem_euclid(n).to_string(),
                _ => format!("mod({v},{n})"),
            })
        });
        Ok(format!("⦃{}⦄", items.collect::<Result<Vec<_>, String>>()?.join(",")))
    }

    /// 式が類なら、その法
    fn modulus(&self, text: &str, env: &Env) -> Result<Option<String>, String> {
        let mut found: Option<String> = None;
        let own = env.iter().filter(|v| uses(text, &v.0)).map(|v| v.1.clone());
        for n in own.chain(self.ring.clone().filter(|_| text.contains("@gauss("))) {
            match &found {
                Some(f) if *f != n => return Err(two(f, &n)),
                _ => found = Some(n),
            }
        }
        Ok(found)
    }

    /// 類の式の、代表元での計算。和・差・積・整数のべきのほかは断る
    fn value(&self, text: &str, n: &str, env: &Env) -> Result<String, String> {
        let t = text.trim().replace("@gauss(", "(");
        let bad = |what: &str| Err(format!("ℤ/{n}ℤ の類の計算に{what}は使えません（代表元の選び方で値が変わります。使えるのは、和・差・積と、整数のべきです）"));
        if t.contains('/') {
            return bad("割り算");
        }
        if t.contains('@') || t.contains('{') || t.contains("mod") {
            return bad("この関数");
        }
        for e in t.split('^').skip(1) {
            let e = e.trim_start();
            let end = matching(e).filter(|_| e.starts_with('('));
            let power = end.map_or("", |k| e[1..k].trim());
            if power.starts_with('-') {
                return Err(format!("ℤ/{n}ℤ の逆元 a⁻¹ は、まだ読めません。∃b∈ℤ/{n}ℤ, ab=1 の形で書いてください"));
            }
            if power.is_empty() || env.iter().any(|v| uses(power, &v.0)) {
                return bad("類の指数");
            }
        }
        if t.split(|c: char| !(c.is_ascii_digit() || c == '.')).any(|w| w.contains('.')) {
            return bad("小数");
        }
        Ok(format!("({t})"))
    }

    /// 文を、代表元の文に
    fn statement(&mut self, text: &str, env: &Env) -> Result<String, String> {
        let t = text.trim();
        // ∀(a∈G) の後ろの全部が、届く所
        for q in ["@forall(", "@exists(", "@unique("] {
            let Some(rest) = t.strip_prefix(q) else { continue };
            let open = q.len() - 1;
            let end = matching(&t[open..]).ok_or("括弧が閉じていません")? + open;
            let head = &rest[..end - q.len()];
            let after = &t[end + 1..];
            // 範囲を略した $\exists b\ b^2=a$ の b は、a と同じ ℤ/nℤ の元（剰余類の文字がどれも同じ法のとき）
            let same = env.first().map(|e| e.1.clone()).filter(|n| env.iter().all(|e| e.1 == *n) && !head.contains(','));
            let whole = same.map(|n| format!("{}∈ℤ/{n}ℤ", head.trim()));
            let Some((v, over)) = head.split_once('∈').or_else(|| whole.as_deref().and_then(|w| w.split_once('∈'))) else { return Ok(format!("{}{}", &t[..end + 1], prefixed(&self.statement(after, env)?))) };
            let mut inside: Env = env.iter().filter(|x| x.0 != v.trim()).cloned().collect();
            // 指数だけに出る番号 $\exists k\in\mathbb Z\ a=g^k$ は、くり返しの 1 周分
            let around = exponent_range(v.trim(), over.trim(), after, &inside, self.sheet);
            let over = around.as_deref().unwrap_or(over);
            let over = match self.set(over, env)? {
                Some(c) => {
                    inside.extend(split(v, |c| c == ',').iter().map(|v| (v.to_string(), c.n.clone())));
                    c.text
                }
                None => over.to_string(),
            };
            return Ok(format!("{q}{v}∈{over}){}", prefixed(&self.statement(after, &inside)?)));
        }
        if let Some(rest) = t.strip_prefix('¬') {
            // ¬∃a∈R … の ∃ は、後ろの全部に届く
            let quantified = ["@forall(", "@exists(", "@unique("].iter().any(|q| rest.trim_start().starts_with(q));
            if quantified || outside(rest, |c| LOGIC.contains(&c)).is_empty() {
                return Ok(format!("¬({})", self.statement(rest, env)?));
            }
        }
        if let Some((k, c)) = outside(t, |c| LOGIC.contains(&c)).first() {
            return Ok(format!("{}{c}{}", self.statement(&t[..*k], env)?, self.statement(&t[k + c.len_utf8()..], env)?));
        }
        if t.starts_with('(') && matching(t) == Some(t.len() - 1) && t.contains(|c| RELATIONS.contains(&c) || LOGIC.contains(&c)) {
            return Ok(format!("({})", self.statement(&t[1..t.len() - 1], env)?));
        }
        self.atom(t, env)
    }

    /// 関係 1 つ（つながった等式も）
    fn atom(&mut self, t: &str, env: &Env) -> Result<String, String> {
        let at = outside(t, |c| RELATIONS.contains(&c));
        if at.is_empty() {
            return self.sized(t, env);
        }
        let sides = split(t, |c| RELATIONS.contains(&c));
        let mut out = Vec::new();
        for (k, (_, c)) in at.iter().enumerate() {
            let (a, b) = (sides[k], sides[k + 1]);
            let one = match c {
                '∈' | '∉' => {
                    let to = self.set(b, env)?;
                    let from = self.modulus(a, env)?;
                    match (from, to) {
                        (Some(n), Some(s)) if n != s.n => return Err(two(&n, &s.n)),
                        (Some(n), s) => {
                            let to = match s {
                                Some(s) => s.text,
                                None => self.listed(b, &n)?,
                            };
                            let lone = env.iter().any(|v| v.0 == a);
                            if lone { format!("{a}{c}{to}") } else { format!("mod({},{n}){c}{to}", self.value(a, &n, env)?) }
                        }
                        // 整数 7 ∈ ℤ/6ℤ は、7 の類
                        (None, Some(s)) if a.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit()) => format!("mod({a},{}){c}{}", s.n, s.text),
                        (None, Some(s)) => format!("{a}{c}{}", s.text),
                        (None, None) => format!("{a}{c}{b}"),
                    }
                }
                '=' | '≠' if self.modulus(&format!("{a} {b}"), env)?.is_some() => {
                    let n = self.modulus(&format!("{a} {b}"), env)?.unwrap_or_default();
                    format!("mod({}-{},{n}){c}0", self.value(a, &n, env)?, self.value(b, &n, env)?)
                }
                '<' | '>' | '≤' | '≥' if self.modulus(&format!("{a} {b}"), env)?.is_some() => {
                    let n = self.modulus(&format!("{a} {b}"), env)?.unwrap_or_default();
                    return Err(format!("ℤ/{n}ℤ の類に大小はありません（代表元の選び方で変わります）"));
                }
                '<' | '>' | '≤' | '≥' => format!("{}{c}{}", self.sized(a, env)?, self.sized(b, env)?),
                _ => match (self.set(a, env)?.map(valued), self.set(b, env)?.map(valued)) {
                    (Some(p), Some(q)) if p.n != q.n => return Err(two(&p.n, &q.n)),
                    (Some(p), Some(q)) => format!("{}{c}{}", p.text, q.text),
                    (Some(p), None) => format!("{}{c}{}", p.text, self.turned(b, &p.n)?),
                    (None, Some(q)) => format!("{}{c}{}", self.turned(a, &q.n)?, q.text),
                    (None, None) => format!("{}{c}{}", self.sized(a, env)?, self.sized(b, env)?),
                },
            };
            out.push(one);
        }
        Ok(if out.len() == 1 { out.remove(0) } else { format!("({})", out.join("∧")) })
    }

    /// 式の中の個数 `abs(G)`・`{count}(U)` を、代表元の集合の個数に
    fn sized(&mut self, t: &str, env: &Env) -> Result<String, String> {
        let mut out = String::new();
        let mut rest = t;
        while let Some((at, h)) = ["abs(", "{count}("].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
            let open = at + h.len() - 1;
            let Some(end) = matching(&rest[open..]).map(|e| e + open) else { break };
            match self.set(&rest[open + 1..end], env)? {
                Some(c) => out.push_str(&format!("{}abs({})", &rest[..at], c.text)),
                None => out.push_str(&rest[..end + 1]),
            }
            rest = &rest[end + 1..];
        }
        Ok(out + rest)
    }
}

/// 並べた番号を動かした式の集合 `⦃mod(14x+4y,24)∣x∈⦃0,…,23⦄∧y∈…⦄` を、値を並べた集合に（ほかの条件があれば、そのまま）
fn valued(c: Classes) -> Classes {
    /// 入れてみる組の数の目安
    const PAIRS: usize = 100_000;
    let list = || -> Option<String> {
        let n: i128 = c.n.parse().ok().filter(|n| *n >= 1)?;
        let sides = split(braced(bare(&c.text))?, |c| c == '∣');
        let [head, cond] = sides.as_slice() else { return None };
        let mut runs: Vec<(String, Vec<i128>)> = Vec::new();
        for p in pieces(cond) {
            let (v, over) = p.split_once('∈')?;
            let items = braced(bare(over))?.split(',').map(|t| t.trim().parse::<i128>().ok()).collect::<Option<Vec<_>>>()?;
            runs.push((v.trim().to_string(), items));
        }
        runs.iter().try_fold(1usize, |s, r| s.checked_mul(r.1.len())).filter(|k| (1..=PAIRS).contains(k))?;
        let e = crate::parser::parse(head.trim().strip_prefix("mod(")?.strip_suffix(&format!(",{n})"))?).ok()?;
        let mut found = std::collections::BTreeSet::new();
        let mut pick = vec![0; runs.len()];
        loop {
            let at = e.substitute(&|m: &str| runs.iter().zip(&pick).find(|(r, _)| r.0 == m).map(|(r, k)| crate::parser::Expr::Num(r.1[*k] as f64)));
            found.insert(super::number_theory::whole(&at)?.rem_euclid(n));
            let Some(k) = (0..pick.len()).rev().find(|k| pick[*k] + 1 < runs[*k].1.len()) else { break };
            pick[k] += 1;
            pick[k + 1..].iter_mut().for_each(|p| *p = 0);
        }
        Some(format!("⦃{}⦄", found.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")))
    };
    match list() {
        Some(text) => Classes { n: c.n, text },
        None => c,
    }
}

/// 法 n の類の指数だけに出る番号 `v` の、調べればよい範囲。$g^1,\dots,g^n$ に $g$ の（1 乗からの）べきが全部現れる。
/// 負の番号もある ℤ は、類の文字がどれも単元 $(\mathbb Z/n\mathbb Z)^\times$ の元のときだけ（$g^0,\dots,g^{n-1}$）
fn exponent_range(v: &str, over: &str, after: &str, env: &Env, sheet: &Sheet) -> Option<String> {
    const MOST: u64 = 400;
    let whole = match over {
        "ℤ" => true,
        "ℕ" => false,
        _ => return None,
    };
    let n = &env.first()?.1;
    let size = settled(n, sheet).filter(|k| (2..=MOST).contains(k) && env.iter().all(|x| x.1 == *n))?;
    // どの使い方も、類の文字か、法と互いに素な数の `^(v)`
    let power = format!("^({v})");
    let unit = |t: &str| {
        let digits: String = t.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
        let before = t[..t.len() - digits.len()].chars().last();
        digits.parse::<u64>().is_ok_and(|b| crate::arith::gcd(b, size) == 1) && before != Some('.')
    };
    let bases = after.match_indices(&power).all(|(at, _)| {
        let before = after[..at].trim_end();
        unit(before) || before.chars().last().is_some_and(|c| env.iter().any(|x| x.0 == c.to_string()))
    });
    if !bases || !after.contains(&power) || uses(&after.replace(&power, ""), v) {
        return None;
    }
    if whole {
        let line = sheet.lines.iter().find(|l| l.contains(after.trim()))?;
        let units = env.iter().all(|x| line.split(&format!("({}∈", x.0)).nth(1).is_some_and(|r| r.split(") ").next().is_some_and(|s| s.trim_end_matches(')').ends_with("^(×"))));
        return units.then(|| format!("⦃{}⦄", (0..size).map(|k| k.to_string()).collect::<Vec<_>>().join(",")));
    }
    Some(format!("⦃{}⦄", (1..=size).map(|k| k.to_string()).collect::<Vec<_>>().join(",")))
}

/// 量化の後ろの文（続けて書いた文と 1 字あける）
fn prefixed(t: &str) -> String {
    format!(" {}", t.trim_start())
}

/// カンマで並べた条件 `x,y∈S, x≠y` を、∧ で並べた文 `x∈S∧y∈S∧x≠y` に
fn spelled(cond: &str) -> String {
    let parts = split(bare(cond), |c| c == ',');
    if parts.len() < 2 {
        return cond.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    let mut waiting: Vec<&str> = Vec::new();
    for p in parts {
        let lone = p.chars().count() == 1 && p.chars().all(char::is_alphabetic);
        if lone {
            waiting.push(p);
            continue;
        }
        if let Some((_, over)) = p.split_once('∈').filter(|_| !waiting.is_empty()) {
            out.extend(waiting.drain(..).map(|v| format!("{v}∈{over}")));
        }
        out.push(p.to_string());
    }
    out.extend(waiting.into_iter().map(String::from));
    out.join("∧")
}

/// 条件の「かつ」の 1 つ 1 つ（外側の括弧を外す）
fn pieces(cond: &str) -> Vec<&str> {
    split(bare(cond), |c| c == '∧').into_iter().map(bare).collect()
}

fn two(a: &str, b: &str) -> String {
    format!("ℤ/{a}ℤ の類と ℤ/{b}ℤ の類は、1 つの式の中で計算できません")
}

/// 剰余の集合として読んだ行の注
pub(crate) const NOTE: &str = "類は代表元 0〜n−1 で書き、等号は n を法として読みました";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !sheet.lines.iter().any(|l| l.contains("ℤ/")) || line.starts_with("@arrow") || line.contains("⇔") && crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let (name, body) = match definition(line) {
        Some((n, b)) => (Some(n), b),
        None => (None, line.trim()),
    };
    // ℤ/6ℤ だけの行は、円周の図
    if quotient(body).is_some() {
        return Ok(None);
    }
    let Some(mut w) = World::read(sheet) else { return Ok(None) };
    let env = Vec::new();
    // 集合を返す関数 P(a,U)=⦃x∣x∈G,…⦄
    let maker = line.split_once('=').filter(|(h, b)| b.trim_start().starts_with('⦃') && braced(b.trim()).is_some_and(|i| i.contains('∣')) && crate::parser::definition_head(&format!("{h}=0")).is_some_and(|d| !d.1.is_empty()));
    let (name, body) = match (name, maker) {
        (None, Some((h, b))) => (Some(h.trim()), b.trim()),
        _ => (name, body),
    };
    let new = if let Some(t) = w.family(body)? {
        t
    } else if let Some(t) = w.kernel(body) {
        t
    } else if outside(body, |c| RELATIONS.contains(&c) || LOGIC.contains(&c)).is_empty() && !body.starts_with("@forall") && !body.starts_with("@exists") && !body.starts_with("@unique") {
        match w.set(body, &env)? {
            Some(c) => c.text,
            None => w.sized(body, &env)?,
        }
    } else {
        w.statement(body, &env)?
    };
    let plain = |t: &str| t.split_whitespace().collect::<String>();
    if plain(&new) == plain(body) {
        return Ok(None);
    }
    let out = match name {
        Some(n) => format!("{n}=({})", bare(&new)),
        None => new,
    };
    super::depends(&out, std::mem::take(&mut w.used));
    notes.push(NOTE.into());
    Ok(Some(out))
}
