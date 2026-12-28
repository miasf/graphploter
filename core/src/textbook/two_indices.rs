//! 番号 2 つの関数と点: $\psi_{j,k}(x)=2^{j/2}\psi(2^jx-k)$・$B_i^n(t)=\binom nit^i(1-t)^{n-i}$・漸化式で決めた $N_{i,p}(t)$・
//! 1 つずつ書いた点 $P_{0,1}=(0,1,0)$。
//!
//! - 番号が文字だけの行は、番号も引数にした隠れた関数 `{Nǀnǀ}(j,k,x)=…` にする。使う所の $\psi_{1,k}(x)$ は `{Nǀnǀ}(1,k,x)`
//! - 番号の片方を数で決めた行（$N_{i,0}(t)=\dots$）があれば、その番号ごとに 1 つの関数にする。漸化式の右辺は、始めの行に届くまで
//!   1 段ずつ開く。使う所のその番号は、数とスライダーで決まること（決まらなければ、わけを言って断る）
//! - 番号が全部数の、点か数の行は、番号 1 つの並びにまとめる（$P_{i,j}$ の $i,j$ は Σ が動かしてよい）
//! - 決めていない名前の $j_{m,k}$ は $J_m$ の $k$ 番目の正の零点（[`zero`]）、$Y_{\ell m}(\theta,\phi)$ は $Y_\ell^m(\theta,\phi)$
//!
//! 入口は [`open`]（[`super::open`] の頭）。使った名前は [`super::depends`] で、もとの名前のまま数える。テストは `core/tests/expansions.rs`

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::generic::body::{written, Scan};
use crate::generic::MARK;
use crate::parser::{Constant, Expr, Rel, Tok};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 1 つずつ書いた点の番号をまとめる幅（2 つ目の番号は、これより小さいこと）
const STRIDE: i64 = 1000;
/// 漸化式で開く関数の数の限り（始めの行に届かない漸化式を止める）
const MADE: usize = 512;

/// 番号 1 つの書き方
#[derive(Clone, PartialEq)]
enum Slot {
    Letter(String),
    Number(i64),
}

/// 番号 2 つの名前の 1 行 `N_(i,p)(t)=右辺`
struct Clause {
    slots: [Slot; 2],
    args: Vec<String>,
    body: String,
}

/// 番号 2 つの使い方・決め方の頭（名前・上付きか・番号の文・括弧の引数・次の字句の番号）
struct Call {
    name: String,
    raised: bool,
    index: [String; 2],
    args: Option<Vec<String>>,
    next: usize,
}

/// 字句 `k` から始まる `N_(i,p)(t)`・`B_(i)^(n)(t)`・`B_2^(3)(t)`・`P_(i,j)`
fn call(s: &Scan, k: usize, names: Option<&dyn Fn(&str, bool) -> bool>) -> Option<Call> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    let known = |n: &str, raised: bool| names.is_none_or(|f| f(n, raised));
    let arguments = |at: usize| match s.tok(at) {
        Some(Tok::LParen) => s.close(at).map(|end| (s.arguments(at, end), end + 1)),
        _ => None,
    };
    let finish = |name: &str, raised: bool, index: [String; 2], next: usize| {
        let (args, next) = match arguments(next) {
            Some((a, n)) => (Some(a), n),
            None => (None, next),
        };
        Some(Call { name: name.into(), raised, index, args, next })
    };
    let raised = |at: usize| match (s.tok(at), arguments(at + 1)) {
        (Some(Tok::Caret), Some((a, n))) if a.len() == 1 => Some((a[0].clone(), n)),
        _ => None,
    };
    if s.tok(k + 1) == Some(&Tok::Sub) {
        let (index, next) = arguments(k + 2)?;
        return match index.as_slice() {
            [a, b] if known(v, false) => finish(v, false, [a.clone(), b.clone()], next),
            [a] if known(v, true) => {
                let (b, next) = raised(next)?;
                finish(v, true, [a.clone(), b], next)
            }
            _ => None,
        };
    }
    // B_2^(3)(t): 数字の添字は名前の一部になっている
    let cut = v.len() - v.bytes().rev().take_while(u8::is_ascii_digit).count();
    let (name, digits) = v.split_at(cut);
    if digits.is_empty() || name.is_empty() || !known(name, true) {
        return None;
    }
    let (b, next) = raised(k + 1)?;
    finish(name, true, [digits.into(), b], next)
}

/// 番号・引数の文字 1 つ（番号の i・e は、虚数単位・ネイピア数でなく文字）
fn letter(text: &str) -> Option<String> {
    let s = Scan::new(text).filter(|s| s.len_tokens() == 1)?;
    match s.tok(0)? {
        Tok::Var(v) => Some(v.clone()),
        Tok::Const(Constant::I) => Some("arg_i".into()),
        Tok::Const(Constant::E) => Some("arg_e".into()),
        _ => None,
    }
}

/// 行 `N_(i,p)(t)=右辺` の頭と右辺
fn clause(line: &str) -> Option<(String, bool, Clause)> {
    if !line.contains("_(") && !line.contains("^(") || !line.contains('=') {
        return None;
    }
    let s = Scan::new(line)?;
    let c = call(&s, 0, None)?;
    if s.tok(c.next) != Some(&Tok::Rel(Rel::Eq)) || (c.next + 1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_))) && s.around(k).is_empty()) {
        return None;
    }
    let slot = |t: &String| letter(t).map(Slot::Letter).or_else(|| t.trim().parse().ok().map(Slot::Number));
    let slots = [slot(&c.index[0])?, slot(&c.index[1])?];
    if let [Slot::Letter(a), Slot::Letter(b)] = &slots {
        // f_{X,Y}(x,y) の X・Y は、番号でなく乱数の名前（同時密度）
        let capital = |v: &str| v.starts_with(char::is_uppercase);
        if a == b || capital(a) && capital(b) {
            return None;
        }
    }
    let args: Vec<String> = match &c.args {
        Some(a) => a.iter().map(|t| letter(t)).collect::<Option<_>>()?,
        None => Vec::new(),
    };
    let renamed: Vec<&String> = args.iter().chain(slots.iter().filter_map(|s| if let Slot::Letter(v) = s { Some(v) } else { None })).collect();
    if args.is_empty() == c.args.is_some() {
        return None;
    }
    let (i, e) = (renamed.iter().any(|v| *v == "arg_i"), renamed.iter().any(|v| *v == "arg_e"));
    let body = Scan::new(&s.from(c.next + 1))?;
    let body = replaced(&body, |t| match t {
        Tok::Const(Constant::I) if i => Some("{arg_i}".into()),
        Tok::Const(Constant::E) if e => Some("{arg_e}".into()),
        _ => None,
    });
    // 番号の範囲を後ろに書いた族 T_{i,j}(x)=…, 1≤i≤n は、index_rows が読む
    let whole = Scan::new(&body)?.find_outside(|t| *t == Tok::Comma).is_none();
    (whole && !body.trim().is_empty()).then_some((c.name, c.raised, Clause { slots, args, body }))
}

/// 字句ごとに替えた文
pub(crate) fn replaced(s: &Scan, new: impl Fn(&Tok) -> Option<String>) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(t) = s.tok(k).and_then(&new) else { continue };
        out += &s.chars(from, s.start(k));
        // 前の名前とくっつかないように
        if out.chars().last().is_some_and(char::is_alphanumeric) {
            out.push(' ');
        }
        out += &t;
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 文字 `letters` を数にした文。括弧の中にそれだけの所は、もう 1 重の括弧を付けない（`t^((1))(1-t)` は 1 階の微分の書き方になる）
pub(super) fn numbered(s: &Scan, letters: &[(String, String)]) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some((_, n)) = letters.iter().find(|l| l.0 == *v) else { continue };
        out += &s.chars(from, s.start(k));
        let alone = k > 0 && matches!(s.tok(k - 1), Some(Tok::LParen | Tok::Comma)) && matches!(s.tok(k + 1), Some(Tok::RParen | Tok::Comma));
        out += &if alone { n.clone() } else { format!("({n})") };
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 番号 2 つの名前 1 つ
struct Family {
    clauses: Vec<Clause>,
    /// 番号のどちらかを数で決めた行があるか（番号ごと）
    split: [bool; 2],
    arity: usize,
    /// 1 つずつ書いた点の、番号の始まり
    listed: Option<[i64; 2]>,
    /// 1 つずつ書いた値が、点でなく数か（数の名前は、行ではスライダーと読むので、番号の関数にする）
    plain: bool,
}

/// 数 1 つの文か（点 `(1,2)`・行列でない）
fn scalar(body: &str) -> bool {
    Scan::new(body).is_some_and(|s| !body.contains('⟦') && !(s.tok(0) == Some(&Tok::LParen) && s.close(0).is_some_and(|e| s.arguments(0, e).len() > 1)))
}

struct Book<'a> {
    params: &'a Params,
    families: BTreeMap<(String, bool), Family>,
    /// 決まっている名前（$j$・$Y$ を特殊関数と読まない）
    defined: Vec<String>,
    /// 番号 1 つの関数 `P_(n)(x)=…` の名前
    numbered: Vec<String>,
    /// 作った隠れた定義（名前 → 行。作っている途中は空の文）
    made: BTreeMap<String, String>,
    /// これまでに使った名前とスライダー
    used: Vec<String>,
    /// 読み方の注
    told: Vec<String>,
}

/// 見せる名前
fn shown(name: &str) -> String {
    crate::expand::screen_name(name)
}

impl Book<'_> {
    fn note(&mut self, name: &str) {
        if !self.used.iter().any(|n| n == name) {
            self.used.push(name.into());
        }
    }

    /// 文の中の使い方を全部、隠れた名前の呼び出しに（変わらなければ None）
    fn rewrite(&mut self, text: &str) -> Result<Option<String>, String> {
        if !text.contains("_(") && !text.contains("^(") && !text.contains("'(") && !text.contains("Y_") {
            return Ok(None);
        }
        let Some(s) = Scan::new(text) else { return Ok(None) };
        let (mut out, mut from, mut k) = (String::new(), 0, 0);
        while k < s.len_tokens() {
            let families = &self.families;
            let own = call(&s, k, Some(&|n: &str, raised| families.contains_key(&(n.to_string(), raised))));
            let (new, next) = match own {
                Some(c) => {
                    let next = c.next;
                    (self.used_family(&c)?, next)
                }
                None => match self.special(&s, k)? {
                    Some(found) => found,
                    None => {
                        k += 1;
                        continue;
                    }
                },
            };
            let Some(new) = new else {
                k += 1;
                continue;
            };
            out += &s.chars(from, s.start(k));
            if out.chars().last().is_some_and(char::is_alphanumeric) {
                out.push(' ');
            }
            out += &new;
            from = s.end(next - 1);
            k = next;
        }
        Ok((from > 0).then(|| out + &s.chars(from, s.len())))
    }

    fn opened(&mut self, text: &str) -> Result<String, String> {
        Ok(self.rewrite(text)?.unwrap_or_else(|| text.to_string()))
    }

    /// 決めていない名前の $j_{m,k}$・$Y_{\ell m}(\theta,\phi)$
    fn special(&mut self, s: &Scan, k: usize) -> Result<Option<(Option<String>, usize)>, String> {
        let free = |n: &str, book: &Self| !book.defined.iter().any(|d| d == n) && !book.params.contains_key(n);
        let Some(Tok::Var(v)) = s.tok(k) else { return Ok(None) };
        if let Some(found) = self.primed(s, k)? {
            return Ok(Some(found));
        }
        // Y_{21}(θ,φ): 数字 2 つは ℓ と m
        if let (Some([l, m]), Some(Tok::LParen)) = (v.strip_prefix('Y').and_then(|d| <[char; 2]>::try_from(d.chars().collect::<Vec<_>>()).ok()).filter(|d| d.iter().all(char::is_ascii_digit)), s.tok(k + 1)) {
            let Some(close) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, close);
            if let ([a, b], true) = (args.as_slice(), free("Y", self) && free(v, self)) {
                self.told.push(format!("Y_{{{l}{m}}} は、球面調和関数の ℓ = {l}, m = {m} と読みました"));
                let (a, b) = (self.opened(a)?, self.opened(b)?);
                return Ok(Some((Some(format!("Y_({l})^({m})({a},{b})")), close + 1)));
            }
            return Ok(None);
        }
        if v != "j" && v != "Y" || s.tok(k + 1) != Some(&Tok::Sub) || !free(v, self) {
            return Ok(None);
        }
        let Some(end) = s.close(k + 2) else { return Ok(None) };
        let mut index = s.arguments(k + 2, end);
        let next = end + 1;
        if v == "j" {
            let [m, n] = index.as_slice() else { return Ok(None) };
            let (m, n) = (self.opened(m)?, self.opened(n)?);
            return Ok(Some((Some(format!("@jzero({m},{n})")), next)));
        }
        let Some(close) = s.close(next).filter(|_| s.tok(next) == Some(&Tok::LParen)) else { return Ok(None) };
        let args = s.arguments(next, close);
        // Y_{\ell m} は、文字か数字 1 つずつが並んだ形だけ
        if let ([one], Some(two)) = (index.as_slice(), Scan::new(&s.chars(s.end(k + 2), s.start(end))).filter(|t| t.len_tokens() == 2)) {
            if matches!((two.tok(0), two.tok(1)), (Some(Tok::Var(_) | Tok::Num(_)), Some(Tok::Var(_) | Tok::Num(_)))) && !one.contains(',') {
                index = vec![two.until(1).trim().into(), two.from(1).trim().into()];
            }
        }
        let ([l, m], [a, b]) = (index.as_slice(), args.as_slice()) else { return Ok(None) };
        let (a, b) = (self.opened(a)?, self.opened(b)?);
        Ok(Some((Some(format!("Y_({l})^({m})({a},{b})")), close + 1)))
    }

    /// 決めていない名前の $P_2'(x)$・$J_n''(x)$（番号が決まるとき）: 番号を入れた 1 変数の関数にして、そのプライムに
    fn primed(&mut self, s: &Scan, k: usize) -> Result<Option<(Option<String>, usize)>, String> {
        let Some(Tok::Var(v)) = s.tok(k) else { return Ok(None) };
        let cut = v.len() - v.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (name, next) = (&v[..cut], if s.tok(k + 1) == Some(&Tok::Sub) { s.close(k + 2).map(|e| e + 1) } else { Some(k + 1) });
        let Some(next) = next.filter(|n| s.tok(*n) == Some(&Tok::Prime)) else { return Ok(None) };
        let after = s.after_primes(next);
        let index = if s.tok(k + 1) == Some(&Tok::Sub) { s.chars(s.end(k + 2), s.start(next - 1)) } else { v[cut..].to_string() };
        let taken = |n: &str| self.defined.iter().any(|d| d == n) || self.params.contains_key(n);
        // 番号の付いた関数 P_n(x)=… を自分で決めていれば、その P_3′
        let known = self.numbered.iter().any(|d| d == name) || !taken(name) && crate::parser::special_sub(name, true, false, 1).is_some();
        if name.is_empty() || index.is_empty() || s.tok(after) != Some(&Tok::LParen) || !known || v != name && taken(v) {
            return Ok(None);
        }
        let Some(n) = self.value(&index) else { return Ok(None) };
        let hidden = format!("{name}{MARK}{}{MARK}", n.to_string().replace('-', "m"));
        self.made.entry(hidden.clone()).or_insert_with(|| format!("{}(s)={name}_({n})(s)", written(&hidden)));
        Ok(Some((Some(format!("{}{}", written(&hidden), "'".repeat(after - next))), after)))
    }

    /// 番号 `text` の値（数とスライダーだけなら）
    fn value(&mut self, text: &str) -> Option<i64> {
        let (v, used) = crate::equation::eval_constant_with(text, self.params).ok()?;
        used.iter().for_each(|n| self.note(n));
        ((v - v.round()).abs() < 1e-9 && v.abs() < 1e9).then_some(v.round() as i64)
    }

    fn used_family(&mut self, c: &Call) -> Result<Option<String>, String> {
        let key = (c.name.clone(), c.raised);
        let index = [self.opened(&c.index[0])?, self.opened(&c.index[1])?];
        let args = c.args.as_ref().map(|a| a.iter().map(|t| self.opened(t)).collect::<Result<Vec<_>, _>>()).transpose()?;
        let (arity, listed, split, plain) = {
            let f = &self.families[&key];
            (f.arity, f.listed, f.split, f.plain)
        };
        let name = shown(&c.name);
        self.note(&c.name);
        if let Some([a, b]) = listed {
            // 後ろの括弧は、掛け算
            let after = args.map_or(String::new(), |a| format!("({})", a.join(",")));
            // 数の番号は、その行があるかをここで確かめる
            if let (Some(i), Some(j)) = (self.value(&index[0]), self.value(&index[1])) {
                if !self.families[&key].clauses.iter().any(|c| c.slots == [Slot::Number(i), Slot::Number(j)]) {
                    return Err(format!("{name} の番号 ({i}, {j}) の行がありません"));
                }
                let n = (i - a) * STRIDE + j - b;
                return Ok(Some(if plain { format!("{{{}{MARK}{MARK}}}({n}){after}", c.name) } else { format!("{{{}{MARK}{n}}}{after}", c.name) }));
            }
            let hidden = written(&format!("{}{MARK}", c.name));
            let n = format!("{STRIDE}*(({})-({a}))+({})-({b})", index[0], index[1]);
            return Ok(Some(if plain { format!("{{{}{MARK}{MARK}}}({n}){after}", c.name) } else { format!("{hidden}_({n}){after}") }));
        }
        // 括弧の無い B_1^3 は、番号の決まった関数そのもの（(B_1^3)'(t)・∘ の両側）
        let Some(args) = args else {
            let fixed = [self.value(&index[0]), self.value(&index[1])];
            if fixed.contains(&None) {
                return Err(format!("{name} を括弧の引数なしで使うときは、番号を数とスライダーで決めてください"));
            }
            return Ok(Some(written(&self.member(&key, fixed)?)));
        };
        if args.len() != arity {
            return Err(format!("{name} の括弧の引数は {arity} 個です（{} 個あります）", args.len()));
        }
        let mut fixed = [None, None];
        let mut kept: Vec<&str> = Vec::new();
        for k in 0..2 {
            if split[k] {
                fixed[k] = Some(self.value(&index[k]).ok_or_else(|| {
                    format!("{name} の {} つ目の番号は、数とスライダーで決まる整数にしてください（番号ごとに別の行で決めているため）", k + 1)
                })?);
            } else {
                kept.push(&index[k]);
            }
        }
        let all: Vec<String> = kept.iter().map(|t| t.to_string()).chain(args).collect();
        let hidden = self.member(&key, fixed)?;
        Ok(Some(format!("{}({})", written(&hidden), all.join(","))))
    }

    /// 番号 `fixed` を決めた関数の、隠れた名前（まだ無ければ作る）
    fn member(&mut self, key: &(String, bool), fixed: [Option<i64>; 2]) -> Result<String, String> {
        let label = |v: Option<i64>| v.map_or("n".to_string(), |v| v.to_string().replace('-', "m"));
        let hidden = format!("{}{MARK}{}{MARK}{}{MARK}", key.0, label(fixed[0]), label(fixed[1]));
        let name = shown(&key.0);
        match self.made.get(&hidden) {
            // 自分の右辺を開いている途中でまた呼ばれた: 始めの行の無い漸化式
            Some(t) if t.is_empty() => return Err(format!("{name} の右辺に {name} が出てきますが、始めの行（番号の片方を数で決めた {name}_{{i,0}} = … など）がありません")),
            Some(_) => return Ok(hidden),
            None => {}
        }
        let place = || fixed.iter().map(|v| v.map_or("…".to_string(), |v| v.to_string())).collect::<Vec<_>>().join(", ");
        if self.made.len() >= MADE {
            return Err(format!("{name} の漸化式が、始めの行に届きません（番号 ({}) まで開きました）", place()));
        }
        let f = &self.families[key];
        let fits = |c: &&Clause| (0..2).all(|k| matches!((&c.slots[k], fixed[k]), (Slot::Letter(_), _)) || c.slots[k] == Slot::Number(fixed[k].unwrap_or(i64::MIN)));
        let numbers = |c: &&Clause| c.slots.iter().filter(|s| matches!(s, Slot::Number(_))).count();
        // 数で決めた番号より小さい番号は、漸化式を逆に延ばさない
        let below = (0..2).any(|k| fixed[k].is_some_and(|v| f.clauses.iter().filter_map(|c| if let Slot::Number(n) = c.slots[k] { Some(n) } else { None }).min().is_some_and(|low| v < low)));
        let Some(c) = f.clauses.iter().filter(fits).max_by_key(numbers).filter(|_| !below) else {
            return Err(format!("{name} の番号 ({}) の値は、どの行でも決まっていません", place()));
        };
        let mut letters: Vec<(String, String)> = Vec::new();
        let mut heads: Vec<String> = Vec::new();
        for k in 0..2 {
            match (&c.slots[k], fixed[k]) {
                (Slot::Letter(v), Some(n)) => letters.push((v.clone(), n.to_string())),
                (Slot::Letter(v), None) => heads.push(written(v)),
                _ => {}
            }
        }
        heads.extend(c.args.iter().map(|v| written(v)));
        let Some(s) = Scan::new(&c.body) else { return Err(format!("{name} の定義が読めません")) };
        let body = numbered(&s, &letters);
        self.made.insert(hidden.clone(), String::new());
        let body = self.opened(&body)?;
        self.made.insert(hidden.clone(), format!("{}({})={body}", written(&hidden), heads.join(",")));
        Ok(hidden)
    }
}

/// 式の一覧 `lines` とこれから読む行 `rows` を書き直す（変わらなければ None）
pub(super) fn open(lines: &[String], rows: &mut [String], params: &Params) -> Result<Option<Vec<String>>, String> {
    let all = || lines.iter().map(String::as_str).chain(rows.iter().map(|r| r.trim()));
    let special = |l: &str| l.contains("j_(") && l.contains(',') || l.contains("Y_") || l.contains('_') && l.contains("'(");
    let raised = |l: &str| l.contains("^(") && l.contains(")(");
    if !all().any(|l| special(l) || l.contains("_(") && l.contains(',') || raised(l)) {
        return Ok(None);
    }
    let mut families: BTreeMap<(String, bool), Family> = BTreeMap::new();
    let mut heads: Vec<(String, (String, bool))> = Vec::new();
    let mut nested: Vec<(String, [Slot; 2], String)> = Vec::new();
    for l in all() {
        if heads.iter().any(|h| h.0 == l) {
            continue;
        }
        let Some((name, raised, c)) = clause(l) else { continue };
        let arity = c.args.len();
        let f = families.entry((name.clone(), raised)).or_insert_with(|| Family { clauses: Vec::new(), split: [false; 2], arity, listed: None, plain: false });
        if f.arity != arity || f.clauses.iter().any(|o| o.slots == c.slots) {
            continue;
        }
        f.clauses.push(c);
        heads.push((l.to_string(), (name, raised)));
    }
    // 番号が文字の式 B_i^n(t)=… で全部の番号を決めたら（自分を使う漸化式でなければ）、番号を数で書いた B_1^3(t)=… は、値の主張
    let letters = |c: &Clause| c.slots.iter().all(|s| matches!(s, Slot::Letter(_)));
    for ((name, raised), f) in families.iter_mut() {
        let own = |s: &Scan| (0..s.len_tokens()).any(|k| call(s, k, Some(&|n: &str, up| n == name && up == *raised)).is_some());
        if f.arity > 0 && f.clauses.iter().any(|c| letters(c) && Scan::new(&c.body).is_some_and(|s| !own(&s))) {
            f.clauses.retain(letters);
        }
    }
    heads.retain(|(l, key)| clause(l).is_some_and(|(_, _, c)| families.get(key).is_some_and(|f| f.clauses.iter().any(|o| o.slots == c.slots))));
    // 行列・並びとして決めた名前の A_{1,2}=3 は、成分の値の主張（名前を決める行ではない）
    let valued: Vec<String> = all()
        .filter_map(Scan::new)
        .filter(|s| s.tok(1) == Some(&Tok::Rel(Rel::Eq)))
        .filter_map(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None })
        .collect();
    families.retain(|(n, _), f| f.arity > 0 || !valued.contains(n));
    heads.retain(|h| families.contains_key(&h.1));
    // 並びの並び P=[[A,B],[C,D]] の P_{1,2}（番号は 1 から）。使う行があるときだけ
    for l in all().filter(|l| l.contains("=[[")) {
        let Some(s) = Scan::new(l) else { continue };
        let (Some(Tok::Var(name)), Some(end)) = (s.tok(0), s.close(2)) else { continue };
        let used = all().any(|r| Scan::new(r).is_some_and(|t| (0..t.len_tokens()).any(|k| call(&t, k, Some(&|n: &str, raised| n == name && !raised)).is_some())));
        if s.tok(1) != Some(&Tok::Rel(Rel::Eq)) || end + 1 != s.len_tokens() || !used || families.contains_key(&(name.clone(), false)) {
            continue;
        }
        let mut clauses = Vec::new();
        for (i, r) in s.arguments(2, end).iter().enumerate() {
            let Some(t) = Scan::new(r) else { continue };
            let Some(close) = t.close(0).filter(|c| t.tok(0) == Some(&Tok::LBracket) && c + 1 == t.len_tokens()) else { continue };
            for (j, item) in t.arguments(0, close).into_iter().enumerate() {
                clauses.push(Clause { slots: [Slot::Number(i as i64 + 1), Slot::Number(j as i64 + 1)], args: Vec::new(), body: item });
            }
        }
        nested.extend(clauses.iter().map(|c| (name.clone(), c.slots.clone(), c.body.clone())));
        families.insert((name.clone(), false), Family { clauses, split: [false; 2], arity: 0, listed: None, plain: false });
    }
    families.retain(|(_, raised), f| {
        let number = |s: &Slot| matches!(s, Slot::Number(_));
        f.split = [0, 1].map(|k| f.clauses.iter().any(|c| number(&c.slots[k])));
        if f.arity > 0 {
            // 番号が全部数の行だけ（$Y_3^2(x)=…$ の等式など）は、名前を決める行と読まない
            return f.clauses.iter().any(|c| !c.slots.iter().all(number));
        }
        // 引数の無いもの: 番号が文字の c_{k,l} は今までの道。全部数で書いた点・数だけをまとめる
        let whole: Vec<[i64; 2]> = f.clauses.iter().filter_map(|c| if let [Slot::Number(a), Slot::Number(b)] = c.slots { Some([a, b]) } else { None }).collect();
        if *raised || whole.len() != f.clauses.len() {
            return false;
        }
        let low = [0, 1].map(|k| whole.iter().map(|w| w[k]).min().unwrap_or(0));
        let near = whole.iter().all(|w| (w[1] - low[1]).abs() < STRIDE);
        // まとめた並びの 0 番が無いと、番号で引けない
        f.plain = f.clauses.iter().all(|c| scalar(&c.body));
        f.listed = (near && whole.contains(&low)).then_some(low);
        f.listed.is_some()
    });
    heads.retain(|h| families.contains_key(&h.1));
    if families.is_empty() && !all().any(special) {
        return Ok(None);
    }
    // 番号まで数で書いた等式 j_{0,1}=2.40・Y_{2,1}(1,1)=… は、値の主張（名前を決める行ではない）
    let naming = |l: &str| {
        let s = Scan::new(l.split_once('=')?.0)?;
        let Some(Tok::Var(v)) = s.tok(0) else { return None };
        // P_2'(1)=3・P_{n}'(1)=3 は、値の主張
        let last = if s.tok(1) == Some(&Tok::Sub) { s.close(2)? } else { 0 };
        if s.tok(last + 1) == Some(&Tok::Prime) {
            return None;
        }
        let claimed = matches!(v.as_str(), "j" | "Y") && s.tok(1) == Some(&Tok::Sub) && clause(l).is_none_or(|c| c.2.slots.iter().all(|s| matches!(s, Slot::Number(_)))) && s.close(2).is_some_and(|end| s.arguments(2, end).len() == 2);
        (!claimed).then(|| v.clone())
    };
    families.retain(|(n, _), f| f.arity > 0 || !matches!(n.as_str(), "j" | "Y"));
    heads.retain(|h| families.contains_key(&h.1));
    let defined = all().filter_map(naming).collect();
    let numbered = all()
        .filter(|l| l.contains("_(") && l.contains(")("))
        .filter_map(Scan::new)
        .filter_map(|s| {
            let Some(Tok::Var(v)) = s.tok(0) else { return None };
            let (end, last) = (s.close(2)?, s.close(s.close(2)? + 1)?);
            let one = |a: usize, b: usize| letter(&s.chars(s.end(a), s.start(b))).is_some();
            (s.tok(1) == Some(&Tok::Sub) && s.tok(end + 1) == Some(&Tok::LParen) && one(2, end) && one(end + 1, last) && s.tok(last + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| v.clone())
        })
        .collect();
    let mut book = Book { params, families, defined, numbered, made: BTreeMap::new(), used: Vec::new(), told: Vec::new() };
    let mut changed = !heads.is_empty();
    let mut out: Vec<String> = Vec::new();
    for l in lines {
        if let Some((_, key)) = heads.iter().find(|h| h.0 == *l) {
            if let (Some([a, b]), false) = (book.families[key].listed, book.families[key].plain) {
                let Some((_, _, c)) = clause(l) else { continue };
                if let [Slot::Number(i), Slot::Number(j)] = c.slots {
                    let body = book.opened(&c.body).unwrap_or(c.body);
                    out.push(format!("{{{}{MARK}{}}}={body}", key.0, (i - a) * STRIDE + j - b));
                }
            }
            continue;
        }
        match book.rewrite(l) {
            Ok(Some(new)) => {
                super::remember(l, &new, Vec::new());
                super::depends(&new, book.used.clone());
                out.push(new);
                changed = true;
            }
            // ほかの行の誤りは、その行を読むときに出す
            _ => out.push(l.clone()),
        }
    }
    for r in rows.iter_mut() {
        if let Some((_, key)) = heads.iter().find(|h| h.0 == r.trim()) {
            if let (Some([a, b]), Some((_, _, c))) = (book.families[key].listed, clause(r)) {
                if let ([Slot::Number(i), Slot::Number(j)], false) = (&c.slots, book.families[key].plain) {
                    let body = book.opened(&c.body)?;
                    *r = format!("{{{}{MARK}{}}}={body}", key.0, (i - a) * STRIDE + j - b);
                }
            }
            continue;
        }
        book.used.clear();
        book.told.clear();
        if let Some(new) = book.rewrite(r.trim())? {
            // 使った名前には、開いた右辺がたどった番号のスライダーも入る
            super::remember(r.trim(), &new, std::mem::take(&mut book.told));
            super::depends(&new, book.used.clone());
            *r = new;
            changed = true;
        }
    }
    // 数の並びは、番号の関数 1 つに
    let plain: Vec<(String, [i64; 2], Vec<([i64; 2], String)>)> = book.families.iter().filter(|(_, f)| f.plain).filter_map(|((n, _), f)| {
        let cells = f.clauses.iter().filter_map(|c| if let [Slot::Number(i), Slot::Number(j)] = c.slots { Some(([i, j], c.body.clone())) } else { None }).collect();
        Some((n.clone(), f.listed?, cells))
    }).collect();
    for (name, [a, b], cells) in plain {
        let cases: Vec<String> = cells.into_iter().map(|([i, j], body)| format!("{}, k={}", book.opened(&body).unwrap_or(body), (i - a) * STRIDE + j - b)).collect();
        out.push(format!("{{{name}{MARK}{MARK}}}(k)=@cases({})", cases.join("; ")));
    }
    for (name, slots, body) in nested {
        if let (Some((Some([a, b]), false)), [Slot::Number(i), Slot::Number(j)]) = (book.families.get(&(name.clone(), false)).map(|f| (f.listed, f.plain)), slots) {
            let body = book.opened(&body).unwrap_or(body);
            out.push(format!("{{{name}{MARK}{}}}={body}", (i - a) * STRIDE + j - b));
        }
    }
    out.extend(book.made.into_values().filter(|t| !t.is_empty()));
    Ok(changed.then_some(out))
}

/// 番号 2 つの関数・1 つずつ書いた点の定義の行（描くのは、使う行）
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains("_(") && !text.contains("^(") {
        return Ok(Shaped::No);
    }
    // 番号が文字の族は、`index_rows` がもう `@indexed(…)` に直している
    let Some((name, _, c)) = clause(text).filter(|_| !text.contains("@indexed(")) else { return Ok(Shaped::No) };
    if c.args.is_empty() || c.slots.iter().all(|s| matches!(s, Slot::Number(_))) {
        return Ok(Shaped::No);
    }
    crate::parser::parse_with(&c.body, &crate::expand::names()).map_err(|e| e.to_string())?;
    let kind = if c.slots.iter().any(|s| matches!(s, Slot::Number(_))) { "番号 2 つの関数の、始めの行" } else { "番号 2 つの関数" };
    crate::expand::mark_def_line(&name, Some(kind.into()));
    Ok(Shaped::Scene(Scene::new(kind)))
}

/// `@jzero(m,k)`: $J_m$ の $k$ 番目の正の零点
pub(crate) fn zero(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [m, k] = args else { return Err("j_{m,k}（J_m の k 番目の正の零点）は、番号 2 つで書いてください".into()) };
    let k = x.integer(k, "零点の番号")?;
    let m = x.number(m, "ベッセル関数の次数")?;
    if k < 1 {
        return Err(format!("j_{{m,k}} の k は 1 以上にしてください（今は {k}。k 番目の正の零点）"));
    }
    if !(m >= 0.0 && m.is_finite()) {
        return Err(format!("j_{{m,k}} の m は 0 以上にしてください（今は {m}）"));
    }
    crate::ellipsis::record_note(r"j_{m,k}\ \text{を、}J_m\ \text{の }k\ \text{番目の正の零点と読みました}".into());
    let v = bessel_zero(m, k as u64).ok_or("この番号の零点は、数値で確かめられませんでした")?;
    Ok(Val::S(Expr::Num(v)))
}

/// $J_\nu$ の $k$ 番目の正の零点。$x=\nu$ から（そこまでは正）符号の変わり目を数え、二分法で詰める
pub(crate) fn bessel_zero(nu: f64, k: u64) -> Option<f64> {
    let f = |x: f64| crate::special::bessel_j(num_complex::Complex64::new(nu, 0.0), num_complex::Complex64::new(x, 0.0)).re;
    // 隣どうしの零点の間は 3 より広い（ν ≥ 0。ν ≤ 1/2 で π より少し狭く、ほかは π 以上）
    let step = 0.75;
    let mut a = nu.max(0.5);
    let (mut fa, mut found) = (f(a), 0);
    let job = crate::timing::job();
    loop {
        let b = a + step;
        let fb = f(b);
        if !fa.is_finite() || !fb.is_finite() || job.out_of_time() {
            return None;
        }
        if fa.signum() != fb.signum() {
            found += 1;
            if found == k {
                let (mut lo, mut hi) = (a, b);
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if f(mid).signum() == fa.signum() { lo = mid } else { hi = mid }
                }
                return Some(0.5 * (lo + hi));
            }
        }
        (a, fa) = (b, fb);
    }
}
