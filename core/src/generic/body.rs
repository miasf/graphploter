//! 文を字句の上で見て、書き換える道具: 呼び出しの引数・束縛の変数・引数の入れ替え（文書 29）。
//! 字句 1 つの名前だけを、名前 1 つか括弧で囲ったまとまりに替えるので、式の優先順位は変わらない

use std::collections::BTreeSet;

use super::kinds::Taken;
use crate::parser::{OpKind, Tok, Token};

/// 字句に分けた文
pub(crate) struct Scan {
    chars: Vec<char>,
    toks: Vec<Token>,
}

/// 文をつなぐ（名前どうしがくっついて、別の名前に読めないように）
pub(super) fn glue(out: &mut String, next: &str) {
    let name = |c: char| c.is_alphabetic();
    if out.chars().last().is_some_and(name) && next.chars().next().is_some_and(name) {
        out.push(' ');
    }
    out.push_str(next);
}

/// 字句の名前を、文に書く形に（1 文字と、1 文字＋数字のほかは `{…}`）
pub(super) fn written(name: &str) -> String {
    let mut cs = name.chars();
    let one = cs.next().is_some_and(char::is_alphabetic);
    let rest = cs.as_str();
    if one && rest.is_empty() {
        name.into()
    } else if one && rest.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}_{rest}", &name[..name.len() - rest.len()])
    } else {
        format!("{{{name}}}")
    }
}

fn opens(t: &Tok) -> bool {
    matches!(t, Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃'))
}

fn closes(t: &Tok) -> bool {
    matches!(t, Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄'))
}

/// 1 つ目の引数の変数を束縛する命令
fn binds(op: &str) -> bool {
    matches!(crate::parser::op_kind(op), Some(OpKind::Binder)) || matches!(op, "exists" | "forall" | "intset" | "sumset" | "prodset" | "bigcup" | "bigcap" | "bigvee" | "bigwedge")
}

impl Scan {
    pub(crate) fn new(text: &str) -> Option<Scan> {
        let mut toks = crate::parser::tokenize(text).ok()?;
        if matches!(toks.last(), Some(Token { tok: Tok::Eof, .. })) {
            toks.pop();
        }
        let chars: Vec<char> = text.chars().collect();
        // 位置が文と合わない読み替え（集合の集合の個数）は、書き換えない
        toks.iter().all(|t| t.pos < chars.len()).then_some(Scan { chars, toks })
    }

    pub(crate) fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    pub(crate) fn len_tokens(&self) -> usize {
        self.toks.len()
    }

    /// 文の字の数
    pub(crate) fn len(&self) -> usize {
        self.chars.len()
    }

    pub(crate) fn start(&self, k: usize) -> usize {
        self.toks[k].pos
    }

    /// 字句 `k` の終わりの字の位置
    pub(crate) fn end(&self, k: usize) -> usize {
        let from = self.toks[k].pos;
        let mut end = self.toks[k + 1..].iter().map(|t| t.pos).find(|p| *p > from).unwrap_or(self.chars.len());
        while end > from + 1 && self.chars[end - 1].is_whitespace() {
            end -= 1;
        }
        end
    }

    pub(crate) fn chars(&self, a: usize, b: usize) -> String {
        self.chars[a..b.max(a)].iter().collect()
    }

    /// 字句 `k` から終わりまでの文
    pub(crate) fn from(&self, k: usize) -> String {
        if k < self.toks.len() { self.chars(self.start(k), self.chars.len()) } else { String::new() }
    }

    /// 字句 `k` の前までの文
    pub(crate) fn until(&self, k: usize) -> String {
        self.chars(0, if k < self.toks.len() { self.start(k) } else { self.chars.len() })
    }

    /// 開く括弧 `k` に合う閉じ括弧（`[0,1)` のように種類が違ってもよい）
    pub(crate) fn close(&self, k: usize) -> Option<usize> {
        let mut depth = 0i32;
        (k..self.toks.len()).find(|&j| {
            depth += i32::from(opens(&self.toks[j].tok)) - i32::from(closes(&self.toks[j].tok));
            depth == 0
        })
    }

    /// 括弧 `open`〜`close` の中の、コンマで分けた引数の文
    pub(crate) fn arguments(&self, open: usize, close: usize) -> Vec<String> {
        let mut out = Vec::new();
        let mut from = self.end(open);
        let mut depth = 0i32;
        for k in open + 1..close {
            let t = &self.toks[k].tok;
            depth += i32::from(opens(t)) - i32::from(closes(t));
            if depth == 0 && *t == Tok::Comma {
                out.push(self.chars(from, self.start(k)).trim().to_string());
                from = self.end(k);
            }
        }
        out.push(self.chars(from, self.start(close)).trim().to_string());
        out
    }

    /// 出てくる変数の名前（重なりは 1 つ）
    pub(crate) fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in &self.toks {
            if let Tok::Var(v) = &t.tok {
                if !out.contains(v) {
                    out.push(v.clone());
                }
            }
        }
        out
    }

    /// 名前 `v` の、出てくる字句の番号
    pub(crate) fn uses<'a>(&'a self, v: &'a str) -> impl Iterator<Item = usize> + 'a {
        (0..self.toks.len()).filter(move |&k| matches!(&self.toks[k].tok, Tok::Var(n) if n == v))
    }

    /// プライムを飛ばした、次の字句の番号（`f''(x)` の `(`）
    pub(crate) fn after_primes(&self, k: usize) -> usize {
        (k + 1..self.toks.len()).find(|&j| self.toks[j].tok != Tok::Prime).unwrap_or(self.toks.len())
    }

    /// 関数の名前を、呼び出さずに値として使っているか（`f+g`・`f∘g`・`2f'`。命令や関数の引数の中は見ない）
    pub(crate) fn uncalled(&self, functions: &BTreeSet<String>) -> bool {
        let mut stack: Vec<bool> = Vec::new();
        for (k, t) in self.toks.iter().enumerate() {
            if opens(&t.tok) {
                // 名前・命令のすぐ後の括弧は、引数の括弧
                let argument = t.tok != Tok::LParen || k > 0 && matches!(self.toks[k - 1].tok, Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Prime);
                stack.push(argument);
            } else if closes(&t.tok) {
                stack.pop();
            } else if let Tok::Var(v) = &t.tok {
                if functions.contains(v) && !stack.contains(&true) && !matches!(self.tok(self.after_primes(k)), Some(Tok::LParen | Tok::LBracket)) {
                    return true;
                }
            }
        }
        false
    }

    /// 括弧の外（深さ 0）に、条件に合う字句があるか
    pub(crate) fn outside(&self, f: impl Fn(&Tok) -> bool) -> bool {
        let mut depth = 0i32;
        self.toks.iter().any(|t| {
            let d = depth;
            depth += i32::from(opens(&t.tok)) - i32::from(closes(&t.tok));
            d == 0 && f(&t.tok)
        })
    }

    /// 本体が束縛する変数（Σ・∫・∃ などの 1 つ目の引数と、⦃…∣ の中の文字）。`global` は式の一覧の名前（束縛でない）
    pub(crate) fn bound(&self, global: &dyn Fn(&str) -> bool) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for k in 0..self.toks.len() {
            match &self.toks[k].tok {
                Tok::Op(op) if binds(op) && self.tok(k + 1) == Some(&Tok::LParen) => {
                    let mut depth = 0;
                    for t in &self.toks[k + 2..] {
                        match &t.tok {
                            Tok::Var(v) => {
                                out.insert(v.clone());
                            }
                            Tok::LParen => depth += 1,
                            Tok::RParen if depth > 0 => depth -= 1,
                            Tok::Comma if depth > 0 => {}
                            _ => break,
                        }
                    }
                }
                Tok::Sym('⦃') => {
                    let Some(end) = self.close(k) else { continue };
                    let mut depth = 0i32;
                    let Some(bar) = (k + 1..end).find(|&j| {
                        let t = &self.toks[j].tok;
                        depth += i32::from(opens(t)) - i32::from(closes(t));
                        depth == 0 && *t == Tok::Sym('∣')
                    }) else {
                        continue;
                    };
                    for j in k + 1..bar {
                        if let Tok::Var(v) = &self.toks[j].tok {
                            if !global(v) && self.tok(j + 1) != Some(&Tok::LParen) {
                                out.insert(v.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }
}

/// 具体化した本体
pub(super) struct Filled {
    pub text: String,
    /// 残った引数の文字
    pub params: Vec<String>,
    /// 集合の式か
    pub set: bool,
}

/// 付け替えに使う文字（座標・媒介変数・i・e は意味を持つので使わない）
const FRESH: &str = "kmnjlpqshcdabrosKMNJLPQSHCDABR";

/// 本体 `body` の引数 `params` に `taken` を入れる（None は数の引数のまま）。`extra` は足す引数
pub(super) fn fill(body: &Scan, params: &[String], taken: &[Option<&Taken>], extra: &[String], global: &dyn Fn(&str) -> bool) -> Filled {
    // 入れる文に出てくる名前。本体の束縛の変数・残る引数が同じ名前なら、本体の側を付け替える
    let incoming: BTreeSet<String> = taken.iter().flatten().flat_map(|t| t.names.iter().chain(&t.locals).cloned()).chain(extra.iter().cloned()).collect();
    let bound = body.bound(global);
    let mut busy: BTreeSet<String> = body.names().into_iter().chain(incoming.iter().cloned()).chain(params.iter().cloned()).collect();
    let fresh = |busy: &mut BTreeSet<String>| -> String {
        let l = FRESH.chars().map(String::from).find(|c| !busy.contains(c) && !global(c)).unwrap_or_else(|| {
            // 1 文字が尽きたら、番号つき
            (1..).map(|n| format!("k{n}")).find(|c| !busy.contains(c) && !global(c)).expect("数は尽きない")
        });
        busy.insert(l.clone());
        l
    };
    let mut renamed: Vec<(String, String)> = Vec::new();
    for b in bound.iter().filter(|b| incoming.contains(*b) && !params.contains(b)) {
        renamed.push((b.clone(), fresh(&mut busy)));
    }
    // 残る引数の文字と、引数ごとの入れる文
    let mut left: Vec<String> = Vec::new();
    let mut texts: Vec<Put> = Vec::new();
    for (p, t) in params.iter().zip(taken) {
        match t {
            None => {
                let l = if incoming.contains(p) { fresh(&mut busy) } else { p.clone() };
                texts.push(Put::One(written(&l)));
                left.push(l);
            }
            Some(t) if !t.numbers.is_empty() => {
                let letters: Vec<String> = t.numbers.iter().map(|_| fresh(&mut busy)).collect();
                left.extend(letters.iter().cloned());
                texts.push(Put::Parts(letters));
            }
            Some(t) => texts.push(Put::One(t.text.clone())),
        }
    }
    left.extend(extra.iter().cloned());
    let mut out = String::new();
    let mut done = 0;
    for k in 0..body.toks.len() {
        let Tok::Var(v) = &body.toks[k].tok else { continue };
        let Some(new) = replaced(v, params, &texts, &renamed) else { continue };
        glue(&mut out, &body.chars(done, body.start(k)));
        glue(&mut out, &new);
        done = body.end(k);
    }
    glue(&mut out, &body.chars(done, body.len()));
    let set = Scan::new(&out).is_some_and(|s| is_set(&s));
    Filled { text: out, params: left, set }
}

/// 引数 1 つに入れるもの
enum Put {
    One(String),
    /// 点の成分の文字
    Parts(Vec<String>),
}

/// 字句 `v` に替わる文
fn replaced(v: &str, params: &[String], texts: &[Put], renamed: &[(String, String)]) -> Option<String> {
    if let Some(k) = params.iter().position(|p| p == v) {
        return Some(match &texts[k] {
            Put::One(t) => t.clone(),
            Put::Parts(ls) => format!("({})", ls.join(",")),
        });
    }
    // 点の成分 p_1・p_x
    if let Some((p, j)) = component(v) {
        if let Some(Put::Parts(ls)) = params.iter().position(|q| q == p).map(|k| &texts[k]) {
            return ls.get(j).cloned();
        }
    }
    if let Some((_, new)) = renamed.iter().find(|r| r.0 == v) {
        return Some(written(new));
    }
    // 微分の記号 {d_x} の x
    let of = v.strip_prefix("d_")?;
    renamed.iter().find(|r| r.0 == of).map(|r| format!("{{d_{}}}", r.1))
}

/// 成分の名前 `p1`・`p_x` の、点の名前と番号（0 から）
pub(super) fn component(v: &str) -> Option<(&str, usize)> {
    if let Some((p, l)) = v.split_once('_') {
        return ["x", "y", "z"].iter().position(|c| *c == l).map(|j| (p, j));
    }
    let (p, d) = crate::expand::split_subscript(v)?;
    let d: usize = d.parse().ok()?;
    (1..=3).contains(&d).then(|| (p, d - 1))
}

/// 書き方だけで集合と分かる式か
pub(super) fn is_set(s: &Scan) -> bool {
    s.outside(|t| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁' | '∂'))) || s.tok(0) == Some(&Tok::Sym('⦃')) && s.close(0) == Some(s.len_tokens() - 1)
}
