//! 確率だけを与えた事象 $P(A)=0.02,\ P(B\mid A)=0.8,\ P(B\mid A^c)=0.01$ から決まる確率 $P(B)$・$P(A\mid B)$・$P(A\cup B)$。
//!
//! 事象 $A$・$B$ は集合の行でなく、名前だけ。事象 $n$ 個で分かれる所は多くて $2^n$ 個で、与えた行はどれも、その所の確率
//! $p_m\ge0$ についての 1 次の等式になる（$P(B\mid A)=v$ は $P(A\cap B)-vP(A)=0$）。聞いた確率は、その等式を満たす $p$ の全部での
//! 最小と最大を、分数のままの単体法で求める（[`range`]）:
//!
//! - 最小と最大が同じ: その値（近似でなく分数）
//! - 違う: 与えた確率だけでは決まらない。間の範囲を言って断る
//! - 満たす $p$ が無い: 与えた確率どうしが合わないと言って断る
//!
//! 事象の書き方は $A^c$・$\overline A$・$\neg A$・$\cap$・$\land$・カンマ・$\cup$・$\lor$・$\setminus$。独立 $A\perp B$（「$A$ と $B$ は独立」）と、排反 $A\cap B=\varnothing$ の行も条件になる。
//! $H_1,\dots,H_k$ のように番号だけ違う事象の確率の和がちょうど 1 なら、全体を分ける排反な事象とみて、そう書く（ベイズの定理の教科書の書き方）。
//!
//! 引き受けるのは、$P$ と事象の名前をほかの行で決めていなくて、確率を与えた行が 2 つ以上（か、条件つき・積の確率）あるときだけ。
//! $P(A)=0.02$ 1 行だけなら、今までどおり関数 $P$ の定義

use std::cell::RefCell;

use super::given::region;
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::scene::Scene;
use crate::views::{matching, split_outside, Row, Shaped};

/// 自分で答える行の印
const MARK: &str = "@eventrow(";

/// 事象の式
#[derive(Debug, Clone, PartialEq)]
enum Event {
    Name(usize),
    Not(Box<Event>),
    And(Box<Event>, Box<Event>),
    Or(Box<Event>, Box<Event>),
}

impl Event {
    /// 事象ごとに起こるか `at` のとき、この式が起こるか
    fn holds(&self, at: &[bool]) -> bool {
        match self {
            Event::Name(k) => at[*k],
            Event::Not(a) => !a.holds(at),
            Event::And(a, b) => a.holds(at) && b.holds(at),
            Event::Or(a, b) => a.holds(at) || b.holds(at),
        }
    }
}

/// 文から事象の式を読む。名前は `names` に足していく
struct Reader<'a> {
    c: Vec<char>,
    k: usize,
    names: &'a mut Vec<String>,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self.c.get(self.k) == Some(&' ') {
            self.k += 1;
        }
    }

    fn next(&mut self) -> Option<char> {
        self.space();
        self.c.get(self.k).copied()
    }

    fn eats(&mut self, all: &[char]) -> Option<char> {
        let c = self.next().filter(|c| all.contains(c))?;
        self.k += 1;
        Some(c)
    }

    /// ∪・∨ がいちばん弱く、∩・∧・カンマ・∖ が次
    fn or(&mut self) -> Option<Event> {
        let mut out = self.and()?;
        while self.eats(&['∪', '∨']).is_some() {
            out = Event::Or(Box::new(out), Box::new(self.and()?));
        }
        Some(out)
    }

    fn and(&mut self) -> Option<Event> {
        let mut out = self.one()?;
        while let Some(c) = self.eats(&['∩', '∧', ',', '∖']) {
            let next = self.one()?;
            out = Event::And(Box::new(out), Box::new(if c == '∖' { Event::Not(Box::new(next)) } else { next }));
        }
        Some(out)
    }

    fn one(&mut self) -> Option<Event> {
        let mut out = match self.next()? {
            '¬' => {
                self.k += 1;
                return Some(Event::Not(Box::new(self.one()?)));
            }
            '(' => {
                self.k += 1;
                let inner = self.or()?;
                self.eats(&[')'])?;
                inner
            }
            'c' if self.c[self.k..].starts_with(&['c', 'o', 'n', 'j', '(']) => {
                self.k += 5;
                let inner = self.or()?;
                self.eats(&[')'])?;
                Event::Not(Box::new(inner))
            }
            c if c.is_uppercase() => {
                self.k += 1;
                let mut name = c.to_string();
                if self.c.get(self.k) == Some(&'_') {
                    let from = self.k + 1;
                    let (a, b) = if self.c.get(from) == Some(&'(') { (from + 1, matching(&self.c, from)?) } else { (from, from + self.c[from..].iter().take_while(|c| c.is_ascii_digit()).count()) };
                    let sub: String = self.c.get(a..b)?.iter().collect();
                    if sub.is_empty() || !sub.chars().all(|c| c.is_ascii_alphanumeric()) {
                        return None;
                    }
                    name = format!("{name}_{sub}");
                    self.k = if self.c.get(from) == Some(&'(') { b + 1 } else { b };
                } else if self.c.get(self.k).is_some_and(|c| c.is_alphanumeric()) {
                    return None;
                }
                let at = self.names.iter().position(|n| *n == name).unwrap_or_else(|| {
                    self.names.push(name);
                    self.names.len() - 1
                });
                Event::Name(at)
            }
            _ => return None,
        };
        // 後ろの補集合の印 A^(c)・A^(C)・A'・Aᶜ
        loop {
            let rest = &self.c[self.k.min(self.c.len())..];
            self.k += if rest.starts_with(&['^', '(', 'c', ')']) || rest.starts_with(&['^', '(', 'C', ')']) {
                4
            } else if rest.first().is_some_and(|c| matches!(c, '\'' | '′' | 'ᶜ')) {
                1
            } else {
                return Some(out);
            };
            out = Event::Not(Box::new(out));
        }
    }
}

/// 全部を読めた事象の式
fn event(text: &str, names: &mut Vec<String>) -> Option<Event> {
    let mut r = Reader { c: text.trim().chars().collect(), k: 0, names };
    let e = r.or()?;
    r.next().is_none().then_some(e)
}

/// `P(E)`・`P(E∣F)` の中身
type Asked = (Event, Option<Event>);

fn asked(inner: &str, names: &mut Vec<String>) -> Option<Asked> {
    let sides = split_outside(inner, '∣')?;
    match sides.as_slice() {
        [e] => Some((event(&e.text, names)?, None)),
        [e, f] => Some((event(&e.text, names)?, Some(event(&f.text, names)?))),
        _ => None,
    }
}

/// 位置 `k` の `P(…)`・`{Pr} (…)` の、中身と次の位置
fn chance_at(c: &[char], k: usize) -> Option<(String, usize)> {
    let before = k.checked_sub(1).map(|j| c[j]);
    if before.is_some_and(|b| b.is_alphanumeric() && !b.is_ascii_digit() || matches!(b, '_' | '{' | '@')) {
        return None;
    }
    let head = ["{Pr}", "{vec_P}", "P"].iter().find(|h| h.chars().enumerate().all(|(j, x)| c.get(k + j) == Some(&x)))?;
    let mut open = k + head.chars().count();
    while c.get(open) == Some(&' ') {
        open += 1;
    }
    if c.get(open) != Some(&'(') {
        return None;
    }
    let end = matching(c, open)?;
    Some((c[open + 1..end].iter().collect(), end + 1))
}

/// 行の全体が `P(…)` 1 つか
fn whole(text: &str, names: &mut Vec<String>) -> Option<Asked> {
    let c: Vec<char> = text.trim().chars().collect();
    let (inner, end) = chance_at(&c, 0)?;
    if end != c.len() { None } else { asked(&inner, names) }
}

/// 与えた条件
#[derive(Debug, Clone, PartialEq)]
enum Fact {
    /// 確率の値
    Value(Asked, Rat),
    /// 独立 $A\perp B$
    Apart(Event, Event),
}

/// 文字とスライダーの値だけの式の、分数の値
fn number(text: &str, params: &Params) -> Option<Rat> {
    let e = crate::parser::parse(text).ok()?;
    region::sum(&e, params)?.rational()
}

/// 条件の行を読む（`P(A)=P(B)=0.5` は 2 つの条件）
fn facts(line: &str, names: &mut Vec<String>, params: &Params) -> Option<Vec<Fact>> {
    let line = line.trim();
    if line.contains(['∼', '⇔', '⇒', '≠', '<', '>', '≤', '≥', '∀', '∃', '⦃']) {
        return None;
    }
    // 「A と B は独立」・「A, B は独立」
    if let Some(two) = line.strip_suffix("は独立").or_else(|| line.strip_suffix("は互いに独立")) {
        let parts: Vec<&str> = two.split(['と', ',', '、']).map(str::trim).collect();
        let [a, b] = parts.as_slice() else { return None };
        return Some(vec![Fact::Apart(event(a, names)?, event(b, names)?)]);
    }
    if let Some((a, b)) = line.split_once('⟂') {
        return Some(vec![Fact::Apart(event(a, names)?, event(b, names)?)]);
    }
    let sides: Vec<String> = split_outside(line, '=')?.into_iter().map(|a| a.text).collect();
    let (last, heads) = sides.split_last()?;
    if heads.is_empty() {
        return None;
    }
    // 排反 A∩B=∅
    if last.trim() == "∅" {
        let [h] = heads else { return None };
        return Some(vec![Fact::Value((event(h, names).filter(|e| matches!(e, Event::And(..)))?, None), Rat::ZERO)]);
    }
    let v = number(last, params)?;
    heads.iter().map(|h| Some(Fact::Value(whole(h, names)?, v.clone()))).collect()
}

/// 1 行に並べた条件 `P(A)=0.3, P(B)=0.5` を 1 つずつに
fn separate(line: &str) -> Vec<String> {
    if line.contains("独立") {
        return vec![line.to_string()];
    }
    split_outside(line, ',').map_or_else(|| vec![line.to_string()], |v| v.into_iter().map(|a| a.text).collect())
}

/// 等式の並びを満たす、0 以上の数の並びの上での 1 次式の最小と最大
enum Range {
    Between(Rat, Rat),
    /// 満たすものが無い
    Empty,
}

/// 分数のままの単体法（ブランドの規則。同じ所を回り続けない）。`rows`: 係数の並びと右辺。`goal`・x の最小を返す
fn least(rows: &[(Vec<Rat>, Rat)], goal: &[Rat]) -> Option<Rat> {
    let (m, n) = (rows.len(), goal.len());
    // 人工の変数を足した表（右の列が右辺）
    let mut t: Vec<Vec<Rat>> = Vec::with_capacity(m);
    for (i, (a, b)) in rows.iter().enumerate() {
        let minus = *b < Rat::ZERO;
        let sign = |v: &Rat| if minus { -v.clone() } else { v.clone() };
        let mut r: Vec<Rat> = a.iter().map(sign).collect();
        r.extend((0..m).map(|j| if i == j { Rat::ONE } else { Rat::ZERO }));
        r.push(sign(b));
        t.push(r);
    }
    let mut base: Vec<usize> = (n..n + m).collect();
    let run = |t: &mut Vec<Vec<Rat>>, base: &mut Vec<usize>, cost: &[Rat], usable: usize| -> Rat {
        loop {
            // 減らせる列（いちばん左）
            let price = |j: usize, t: &Vec<Vec<Rat>>, base: &Vec<usize>| base.iter().zip(t).fold(cost[j].clone(), |s, (b, r)| s - &cost[*b] * &r[j]);
            let Some(j) = (0..usable).find(|j| !base.contains(j) && price(*j, t, base) < Rat::ZERO) else {
                return base.iter().zip(t.iter()).fold(Rat::ZERO, |s, (b, r)| s + &cost[*b] * &r[n + m]);
            };
            let mut pick: Option<(Rat, usize)> = None;
            for i in 0..m {
                if t[i][j] > Rat::ZERO {
                    let q = &t[i][n + m] / &t[i][j];
                    if pick.as_ref().is_none_or(|(p, k)| q < *p || q == *p && base[i] < base[*k]) {
                        pick = Some((q, i));
                    }
                }
            }
            // 確率の問いはどれも有界なので、ここには来ない
            let Some((_, i)) = pick else { return base.iter().zip(t.iter()).fold(Rat::ZERO, |s, (b, r)| s + &cost[*b] * &r[n + m]) };
            turn(t, i, j);
            base[i] = j;
        }
    };
    let first: Vec<Rat> = (0..n + m).map(|j| if j < n { Rat::ZERO } else { Rat::ONE }).collect();
    if run(&mut t, &mut base, &first, n) > Rat::ZERO {
        return None;
    }
    // 残った人工の変数（値は 0）を、入れ替えられるなら追い出す
    for i in 0..m {
        if base[i] >= n {
            if let Some(j) = (0..n).find(|j| !t[i][*j].is_zero() && !base.contains(j)) {
                turn(&mut t, i, j);
                base[i] = j;
            }
        }
    }
    let mut cost = goal.to_vec();
    cost.extend(vec![Rat::ZERO; m]);
    Some(run(&mut t, &mut base, &cost, n))
}

/// 行 `i`・列 `j` で掃き出す
fn turn(t: &mut [Vec<Rat>], i: usize, j: usize) {
    let p = t[i][j].clone();
    t[i].iter_mut().for_each(|v| *v = &*v / &p);
    let own = t[i].clone();
    for (k, r) in t.iter_mut().enumerate() {
        if k != i && !r[j].is_zero() {
            let c = r[j].clone();
            r.iter_mut().zip(&own).for_each(|(v, o)| *v = &*v - &(&c * o));
        }
    }
}

/// 事象の分け方と、与えた条件の等式
struct World {
    names: Vec<String>,
    /// 起こりうる所（事象ごとに起こるか）
    cells: Vec<Vec<bool>>,
    rows: Vec<(Vec<Rat>, Rat)>,
    notes: Vec<String>,
}

fn unit(v: bool) -> Rat {
    if v { Rat::ONE } else { Rat::ZERO }
}

impl World {
    fn new(names: Vec<String>, facts: &[Fact]) -> World {
        // 番号だけ違う事象の確率の和が 1 なら、全体を分ける排反な事象
        let mut notes = Vec::new();
        let mut parts: Vec<Vec<usize>> = Vec::new();
        let mut heads: Vec<&str> = names.iter().filter_map(|n| n.split_once('_')).map(|p| p.0).collect();
        heads.dedup();
        for h in heads {
            let own: Vec<usize> = (0..names.len()).filter(|k| names[*k].split_once('_').is_some_and(|p| p.0 == h)).collect();
            let value = |k: usize| facts.iter().find_map(|f| match f {
                Fact::Value((Event::Name(n), None), v) if *n == k => Some(v.clone()),
                _ => None,
            });
            let all: Option<Vec<Rat>> = own.iter().map(|k| value(*k)).collect();
            if own.len() > 1 && !parts.contains(&own) && all.is_some_and(|v| v.iter().fold(Rat::ZERO, |s, v| s + v) == Rat::ONE) {
                notes.push(format!("{} の確率の和が 1 なので、全体を分ける排反な事象とみています", own.iter().map(|k| shown(&names[*k])).collect::<Vec<_>>().join(", ")));
                parts.push(own);
            }
        }
        // 確率 0 と与えた「かつ」は、起こらない所として先に外す
        let never: Vec<&Event> = facts.iter().filter_map(|f| match f {
            Fact::Value((e, None), v) if v.is_zero() => Some(e),
            _ => None,
        }).collect();
        let mut cells: Vec<Vec<bool>> = vec![Vec::new()];
        for k in 0..names.len() {
            cells = cells.into_iter().flat_map(|c| [false, true].map(|v| [c.as_slice(), &[v]].concat())).collect();
            // 分ける事象は、番号の並びの終わりまで来たら、ちょうど 1 つ起こる所だけ。途中では多くて 1 つ
            for p in &parts {
                let done = p.iter().all(|j| *j <= k);
                cells.retain(|c| {
                    let n = p.iter().filter(|j| **j <= k && c[**j]).count();
                    n <= 1 && (!done || n == 1)
                });
            }
        }
        cells.retain(|c| !never.iter().any(|e| e.holds(c)));
        let mut w = World { names, cells, rows: Vec::new(), notes };
        w.rows.push((vec![Rat::ONE; w.cells.len()], Rat::ONE));
        for f in facts {
            if let Fact::Value(q, v) = f {
                let row = w.equation(q, v);
                w.rows.push(row);
            }
        }
        // 独立: 片方の確率が決まっていれば P(A∩B)=P(A)P(B) は 1 次の等式。決まるたびに足す
        let mut left: Vec<(&Event, &Event)> = facts.iter().filter_map(|f| if let Fact::Apart(a, b) = f { Some((a, b)) } else { None }).collect();
        loop {
            let before = left.len();
            left.retain(|(a, b)| {
                for (p, q) in [(a, b), (b, a)] {
                    if let Range::Between(lo, hi) = w.range(&((*p).clone(), None)) {
                        if lo == hi {
                            let row = w.cells.iter().map(|c| unit(p.holds(c) && q.holds(c)) - &(&lo * &unit(q.holds(c)))).collect();
                            w.rows.push((row, Rat::ZERO));
                            return false;
                        }
                    }
                }
                true
            });
            if left.is_empty() {
                break;
            }
            if left.len() == before {
                w.notes.push("片方の確率が決まらない独立の行は、使っていません".into());
                break;
            }
        }
        w
    }

    /// $P(E\mid F)=v$ の等式
    fn equation(&self, (e, f): &Asked, v: &Rat) -> (Vec<Rat>, Rat) {
        match f {
            None => (self.cells.iter().map(|c| unit(e.holds(c))).collect(), v.clone()),
            Some(f) => (self.cells.iter().map(|c| if f.holds(c) { unit(e.holds(c)) - v } else { Rat::ZERO }).collect(), Rat::ZERO),
        }
    }

    /// 聞いた確率の最小と最大。条件つきなら、$P(F)=1$ にそろえた割合で（$q=p/P(F)$ と $t=1/P(F)$ を変数にすると 1 次のまま）
    fn range(&self, (e, f): &Asked) -> Range {
        let inside = |c: &Vec<bool>| f.as_ref().is_none_or(|f| f.holds(c));
        let mut rows: Vec<(Vec<Rat>, Rat)> = self.rows.iter().map(|(a, b)| ([a.as_slice(), &[-b.clone()]].concat(), Rat::ZERO)).collect();
        rows.push((self.cells.iter().map(|c| unit(inside(c))).chain([Rat::ZERO]).collect(), Rat::ONE));
        let goal: Vec<Rat> = self.cells.iter().map(|c| unit(inside(c) && e.holds(c))).chain([Rat::ZERO]).collect();
        let back: Vec<Rat> = goal.iter().map(|v| -v.clone()).collect();
        match (least(&rows, &goal), least(&rows, &back)) {
            (Some(lo), Some(hi)) => Range::Between(lo, -hi),
            _ => Range::Empty,
        }
    }

    /// 与えた条件がどれも同時に成り立つか
    fn possible(&self) -> bool {
        least(&self.rows, &vec![Rat::ZERO; self.cells.len()]).is_some()
    }

    fn answer(&self, text: &str, q: &Asked) -> Result<Rat, String> {
        if !self.possible() {
            return Err("与えた確率が、どれも同時には成り立ちません（どんな事象でも、この組み合わせの確率になりません）".into());
        }
        let show = |v: &Rat| decimal(v);
        match self.range(q) {
            Range::Between(a, b) if a == b => Ok(a),
            Range::Between(a, b) => Err(format!("P({}) は、与えた確率だけでは決まりません（{} から {} の間のどれか）。独立 A ⟂ B・条件つき確率などの行を足してください", shown(text.trim()), show(&a), show(&b))),
            Range::Empty => Err(format!("P({}) は決まりません（条件の事象の確率が 0 です）", shown(text.trim()))),
        }
    }
}

/// 画面に出す文
fn shown(t: &str) -> String {
    t.replace("^(c)", "ᶜ").replace("^(C)", "ᶜ")
}

fn decimal(v: &Rat) -> String {
    let f = v.to_f64().value();
    super::short(f)
}

/// 計算エンジンの文での分数
fn written(v: &Rat) -> String {
    let (a, b) = (v.numerator().to_string(), v.denominator().to_string());
    if b == "1" { format!("({a})") } else { format!("(({a})/({b}))") }
}

thread_local! {
    /// 自分で答える行 `@eventrow(番号)` の、種類の文か誤り
    static ROWS: RefCell<Vec<Result<(String, Vec<String>), String>>> = const { RefCell::new(Vec::new()) };
}

/// 直した行の一覧と、注
pub(super) struct Opened {
    pub src: String,
    pub notes: Vec<String>,
    /// 直した行があるか（確率の行を使った）
    pub any: bool,
}

/// 名前 `P` か事象の名前を、ほかの行が決めているか
fn settled(lines: &[&str], name: &str, params: &Params) -> bool {
    params.contains_key(&crate::views::unwritten(name)) || lines.iter().any(|l| crate::parser::assigns(l, name) || l.split_once('∼').is_some_and(|(a, _)| a.split(['(', ')', ',', ' ']).any(|a| a == name)) || l.split_once('∈').is_some_and(|(a, _)| a.split(',').any(|a| a.trim() == name)))
}

/// 上の行から順に、条件を集める。先の条件だけで決まる確率を書いた行（$P(B)=0.0258$）は、条件でなく、確かめる等式
fn gathered(lines: &[(usize, Vec<Fact>)], names: &[String]) -> (Vec<Fact>, Vec<usize>) {
    let (mut out, mut claims): (Vec<Fact>, Vec<usize>) = (Vec::new(), Vec::new());
    for (k, facts) in lines {
        let world = World::new(names.to_vec(), &out);
        let known = |f: &Fact| match f {
            Fact::Value(q, _) => matches!(world.range(q), Range::Between(a, b) if a == b),
            Fact::Apart(a, b) => [Event::And(Box::new(a.clone()), Box::new(b.clone())), a.clone(), b.clone()].into_iter().all(|e| matches!(world.range(&(e, None)), Range::Between(a, b) if a == b)),
        };
        if !out.is_empty() && facts.iter().all(known) {
            claims.push(*k);
        } else {
            out.extend(facts.iter().cloned());
        }
    }
    (out, claims)
}

/// 与えた確率の行を読み、ほかの行の $P(\dots)$ を値に。事象の確率の一覧でなければ `None`
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<Opened> {
    ROWS.with(|r| r.borrow_mut().clear());
    let about = |l: &str| (l.contains("P(") || l.contains("{Pr}") || l.contains("{vec_P}")) && !l.contains("@prob");
    if src.lines().chain(rows.iter().map(String::as_str)).filter(|l| about(l)).count() < 2 {
        return None;
    }
    // 画面は、条件の行には自分の行も含めた一覧を渡す
    let lines: Vec<&str> = src.lines().collect();
    let mut names = Vec::new();
    let mut read: Vec<(usize, Vec<Fact>)> = Vec::new();
    for (k, l) in lines.iter().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let mut own = names.clone();
        let all: Option<Vec<Vec<Fact>>> = separate(l).iter().map(|p| facts(p, &mut own, params)).collect();
        if let Some(f) = all {
            names = own;
            read.push((k, f.concat()));
        }
    }
    let kept: Vec<&str> = (0..lines.len()).filter(|k| !read.iter().any(|r| r.0 == *k)).map(|k| lines[k]).collect();
    // P(E)=|E|/|Ω| のように P をほかで決めていれば、集合の事象
    let elsewhere = |names: &[String]| names.iter().any(|n| settled(&kept, n, params));
    if settled(&kept, "P", params) || kept.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == "P")) || elsewhere(&names) {
        return None;
    }
    // 値の行が 2 つ以上か、条件つき・積の確率があるときだけ（P(A)=0.02 の 1 行だけなら、関数 P の定義）
    let several = |all: &[Fact]| {
        let values = all.iter().filter(|f| matches!(f, Fact::Value(..))).count();
        values > 1 || all.iter().any(|f| matches!(f, Fact::Value(q, _) if !simple(q)))
    };
    let flat = |r: &[(usize, Vec<Fact>)]| r.iter().flat_map(|r| r.1.clone()).collect::<Vec<Fact>>();
    let mut told = Vec::new();
    let mut any = false;
    for row in rows.iter_mut() {
        let at = lines.iter().position(|l| l.trim() == row.trim());
        let mut own = names.clone();
        let mine: Option<Vec<Fact>> = separate(row).iter().map(|p| facts(p, &mut own, params)).collect::<Option<Vec<_>>>().map(|v| v.concat());
        let mut given = read.clone();
        // ほかの行に確率の値が無ければ（$A\cap B=\emptyset$ は事象だけの条件）、どの事象でも成り立つ式（$A\subset B$ の下の $P(B\mid A)=1$）は、条件でなく主張
        let valued = read.iter().filter(|r| Some(r.0) != at && about(lines[r.0])).any(|r| r.1.iter().any(|f| matches!(f, Fact::Value(..))));
        if !valued && row.contains(['=', '<', '>', '≤', '≥']) {
            if let Some(answer) = crate::textbook::chance::always_true(row, &lines, params) {
                *row = answer;
                any = true;
                continue;
            }
        }
        // 両辺とも確率の式 $P(A\cap B)=P(A)P(B)$ は、確率の値の無い一覧では、どの確率でも成り立つかの主張（textbook/chance/events.rs）
        let formula = row.contains(['<', '>', '≤', '≥']) || row.split_once('=').is_some_and(|(a, b)| about(a) && about(b));
        if !valued && formula {
            continue;
        }
        if let Some(mine) = mine.filter(|_| !elsewhere(&own)) {
            if at.is_none() {
                given.push((usize::MAX, mine.clone()));
            }
            let here = at.unwrap_or(usize::MAX);
            if !several(&flat(&given)) {
                continue;
            }
            let (all, claims) = gathered(&given, &own);
            if !claims.contains(&here) {
                let w = World::new(own, &all);
                let events = w.names.iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ");
                *row = push(if w.possible() {
                    Ok((format!("事象 {events} の確率の条件"), w.notes.clone()))
                } else {
                    Err("この一覧で与えた確率は、どれも同時には成り立ちません（どんな事象でも、この組み合わせの確率になりません）".to_string())
                });
                any = true;
                continue;
            }
            // 上の行だけで決まる確率は、確かめる等式
            given.retain(|g| g.0 < here);
            // 独立 A⟂B は、P(A∩B)=P(A)P(B) の値で
            if let [Fact::Apart(a, b)] = mine.as_slice() {
                let world = World::new(own.clone(), &gathered(&given, &own).0);
                let both = Event::And(Box::new(a.clone()), Box::new(b.clone()));
                if let (Ok(p), Ok(q), Ok(r)) = (world.answer("", &(both, None)), world.answer("", &(a.clone(), None)), world.answer("", &(b.clone(), None))) {
                    *row = format!("{}={}*{}", written(&p), written(&q), written(&r));
                    told.push("独立（P(A∩B) = P(A)P(B)）を、与えた確率から決まる値で確かめました".to_string());
                    any = true;
                    continue;
                }
            }
        }
        // 問いの行: P(…) を値に
        let c: Vec<char> = row.chars().collect();
        let mut own = names.clone();
        let mut asks: Vec<(usize, usize, String, Asked)> = Vec::new();
        let mut k = 0;
        while k < c.len() {
            match chance_at(&c, k).and_then(|(inner, end)| Some((asked(&inner, &mut own)?, inner, end))) {
                Some((q, inner, end)) => {
                    asks.push((k, end, inner, q));
                    k = end;
                }
                None => k += 1,
            }
        }
        let all = flat(&given);
        if asks.is_empty() || all.is_empty() || elsewhere(&own) || !(several(&all) || asks.iter().any(|a| !simple(&a.3))) {
            continue;
        }
        let world = World::new(own.clone(), &gathered(&given, &own).0);
        let (mut out, mut at) = (String::new(), 0);
        let mut trouble = None;
        for (from, to, inner, q) in &asks {
            out.extend(&c[at..*from]);
            match world.answer(inner, q) {
                Ok(v) => out.push_str(&written(&v)),
                Err(e) => trouble = trouble.or(Some(e)),
            }
            at = *to;
        }
        out.extend(&c[at..]);
        *row = match trouble {
            None => {
                told.push("P は、与えた確率から連立 1 次方程式で決まる値です".to_string());
                told.extend(world.notes.iter().cloned());
                out
            }
            // 値が決まらなくても、どんな確率でも成り立つ等式 P(A∪B)=P(A)+P(B)−P(A∩B) は、所ごとの確率の 1 次式で確かめる
            Some(e) => push(match always(&c, &asks, &world) {
                Some(true) => Ok(("成り立つ（真）。与えた条件を満たす、どの事象でも等しい".to_string(), world.notes.clone())),
                _ => Err(e),
            }),
        };
        any = true;
    }
    if !any && !several(&flat(&read)) {
        return None;
    }
    let loose: Vec<&str> = read.iter().map(|r| lines[r.0]).collect();
    crate::expand::note_params(&params.keys().filter(|p| any && loose.iter().any(|l| crate::textbook::index_rows::has_letter(l, p))).cloned().collect::<Vec<_>>());
    Some(Opened { src: kept.join("\n"), notes: told, any })
}

/// 名前 1 つの、条件の無い確率 $P(A)$ か
fn simple(q: &Asked) -> bool {
    q.1.is_none() && matches!(q.0, Event::Name(_))
}

pub(super) fn push(out: Result<(String, Vec<String>), String>) -> String {
    ROWS.with(|r| {
        let mut r = r.borrow_mut();
        r.push(out);
        format!("{MARK}{})", r.len() - 1)
    })
}

/// `P(E)=P(F)+P(G)−…` の形の等式が、条件を満たすどの確率でも成り立つか（$P$ の 1 次の等式だけ。ほかは `None`）
fn always(c: &[char], asks: &[(usize, usize, String, Asked)], w: &World) -> Option<bool> {
    let mut line: Vec<Rat> = vec![Rat::ZERO; w.cells.len()];
    let (mut at, mut side, mut equals) = (0, Rat::ONE, 0);
    for (from, to, _, (e, f)) in asks {
        if f.is_some() {
            return None;
        }
        let between: String = c[at..*from].iter().filter(|c| **c != ' ').collect();
        let sign = match between.as_str() {
            "" if at == 0 => Rat::ONE,
            "+" => Rat::ONE,
            "-" => -Rat::ONE,
            "=" if equals == 0 => {
                (side, equals) = (-Rat::ONE, 1);
                Rat::ONE
            }
            _ => return None,
        };
        line.iter_mut().zip(&w.cells).for_each(|(l, c)| *l = &*l + &(&(&side * &sign) * &unit(e.holds(c))));
        at = *to;
    }
    if equals != 1 || c[at..].iter().any(|c| *c != ' ') {
        return None;
    }
    let back: Vec<Rat> = line.iter().map(|v| -v.clone()).collect();
    Some(least(&w.rows, &line)?.is_zero() && least(&w.rows, &back)?.is_zero())
}

/// 自分で答える行（`views::SHAPES`）
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(k) = row.source.trim().strip_prefix(MARK).and_then(|t| t.strip_suffix(')')).and_then(|t| t.parse::<usize>().ok()) else { return Ok(Shaped::No) };
    let found = ROWS.with(|r| r.borrow().get(k).cloned()).ok_or("内部エラー: 事象の行の番号")?;
    let (kind, notes) = found?;
    // 条件の行は、ほかの行が使う（画面は、この名前でほかの行に渡す）
    if !kind.starts_with("成り立") {
        // 平均・分散の条件の行は、その乱数の名前で
        let name = kind.split_once(" の平均・分散の条件").map_or("P", |(n, _)| n.split(',').next().unwrap_or("P"));
        crate::expand::mark_def_line(name, Some(kind.clone()));
    }
    let mut s = Scene::new(kind);
    notes.iter().for_each(|n| s.note(n.as_str()));
    Ok(Shaped::Scene(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(given: &[&str], row: &str) -> String {
        let mut rows = [row.to_string()];
        open(&given.join("\n"), &mut rows, &Params::new());
        let out = rows[0].clone();
        match out.strip_prefix(MARK).and_then(|t| t.strip_suffix(')')).and_then(|t| t.parse::<usize>().ok()) {
            Some(k) => ROWS.with(|r| r.borrow()[k].clone()).map_or_else(|e| format!("誤り: {e}"), |k| k.0),
            None => out,
        }
    }

    /// 検査の問題: P(T) = 0.02·0.9 + 0.98·0.05 = 0.067、P(D∣T) = 0.018/0.067
    #[test]
    fn a_diagnostic_test() {
        for no in ["D^(c)", " conj(D) ", "¬D"] {
            let given = ["P(D)=0.02", "P(T∣D)=0.9", &format!("P(T∣{no})=0.05")];
            assert_eq!(ask(&given, "P(T)"), "((67)/(1000))", "{no}");
            assert_eq!(ask(&given, "P(D∣T)"), "((18)/(67))");
            assert_eq!(ask(&given, "P(D∩T)=0.02"), "((9)/(500))=0.02");
        }
    }

    /// 決まらないものは範囲を言い、合わないものは断る
    #[test]
    fn open_and_clashing_values() {
        let two = ["P(A)=0.5", "P(B)=0.7"];
        // P(A∩B) は 0.2 から 0.5
        assert!(ask(&two, "P(A∩B)").contains("0.2 から 0.5"), "{}", ask(&two, "P(A∩B)"));
        assert_eq!(ask(&[two[0], two[1], "A⟂B"], "P(A∪B)"), "((17)/(20))");
        assert!(ask(&["P(A)=0.5", "P(A∩B)=0.6"], "P(B)").contains("同時には成り立ちません"));
        assert!(ask(&two, "P(A∪B)=P(A)+P(B)-P(A∩B)").starts_with("成り立つ（真）"));
        assert!(ask(&two, "P(A∪B)=P(A)+P(B)").starts_with("誤り"));
    }

    /// 上の行だけで決まる確率を書いた行は、条件でなく等式。自分の行が一覧に入っていても同じ
    #[test]
    fn rows_that_repeat_a_value() {
        let given = ["P(D)=0.02", "P(T∣D)=0.9", "P(T∣¬D)=0.05", "P(T)=0.07"];
        assert_eq!(ask(&given, "P(T)=0.07"), "((67)/(1000))=0.07");
        assert_eq!(ask(&given, "P(D∣T)"), "((18)/(67))");
        assert_eq!(ask(&given, "P(D)=0.02"), "事象 D, T の確率の条件");
        assert_eq!(ask(&given[..3], "P(T)=0.067"), "((67)/(1000))=0.067");
    }

    /// 全体を分ける事象
    #[test]
    fn a_partition() {
        let given = ["P(H_1)=1/2", "P(H_2)=1/3", "P(H_3)=1/6", "P(D∣H_1)=0.01", "P(D∣H_2)=0.02", "P(D∣H_3)=0.03"];
        // 0.005 + 0.02/3 + 0.005 = 1/60、H_1 は 0.005·60 = 3/10
        assert_eq!(ask(&given, "P(D)"), "((1)/(60))");
        assert_eq!(ask(&given, "P(H_1∣D)"), "((3)/(10))");
        assert_eq!(ask(&["P(A)=0.3"], "P(A^(c))"), "((7)/(10))");
    }

    /// 1 行だけの P(A)=0.02・集合の行のある P は、今までの読みのまま
    #[test]
    fn other_uses_stay() {
        assert_eq!(ask(&["P(A)=0.02"], "P(3)"), "P(3)");
        assert_eq!(ask(&["A=(⦃1,2⦄)", "B=(⦃2,3⦄)", "P(E)=((|E|)/(6))"], "P(A∣B)"), "P(A∣B)");
    }
}
