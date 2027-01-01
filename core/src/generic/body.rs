//! 文を字句の上で見て、書き換える道具: 呼び出しの引数・束縛の変数・引数の入れ替え（文書 29）。
//! 字句 1 つの名前だけを、名前 1 つか括弧で囲ったまとまりに替えるので、式の優先順位は変わらない

use std::collections::BTreeSet;

/// 点の成分の番号の上限（$x_1x_2+x_{20}$ の 20。$\mathbb C^n$ の宣言と同じ）
const MOST: usize = 100;

use super::kinds::Taken;
use crate::parser::{OpKind, Tok, Token};

/// 字句に分けた文
pub(crate) struct Scan {
    chars: Vec<char>,
    toks: Vec<Token>,
    /// 番号が付いていても、点の成分でなく 1 つの文字と読む名前（定義の仮の引数。[`Scan::with_letters`]）
    own: Vec<String>,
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
pub(crate) fn written(name: &str) -> String {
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
pub(crate) fn binds(op: &str) -> bool {
    matches!(crate::parser::op_kind(op), Some(OpKind::Binder)) || matches!(op, "exists" | "forall" | "unique" | "intset" | "sumset" | "prodset" | "bigcup" | "bigcap" | "bigvee" | "bigwedge")
}

impl Scan {
    /// 添字の引数と丸括弧の引数の両方を取る集合の定義の頭 `B_(r)(a)=⦃…⦄` なら、その名前
    pub(super) fn indexed_head(&self) -> Option<String> {
        let Tok::Var(name) = self.tok(0)? else { return None };
        // 閉球 `{bar_B_r}(a)=⦃…⦄` は、画面が添字まで 1 つの名前にする
        let (name, next) = match name.strip_prefix("bar_").and_then(|n| n.split_once('_')) {
            Some((base, _)) => (format!("bar_{base}"), 1),
            None if self.tok(1) == Some(&Tok::Sub) && self.tok(2) == Some(&Tok::LParen) => (name.clone(), self.close(2)? + 1),
            None => return None,
        };
        let end = (self.tok(next) == Some(&Tok::LParen)).then(|| self.close(next))??;
        let words = |from: usize, to: usize| (from..to).all(|k| matches!(self.tok(k), Some(Tok::Var(_) | Tok::Comma)));
        let set = self.tok(end + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)) && self.tok(end + 2) == Some(&Tok::Sym('⦃'));
        (set && (next == 1 || words(3, next - 1)) && words(next + 1, end)).then_some(name)
    }

    /// 添字の引数と丸括弧の引数の両方を取る関数の定義の頭 `R_(a)(x)=…` なら、その名前・丸括弧の文字・右辺の始まりの字句
    pub(super) fn indexed_function(&self) -> Option<(String, Vec<String>, usize)> {
        let Tok::Var(name) = self.tok(0)? else { return None };
        if self.tok(1) != Some(&Tok::Sub) || self.tok(2) != Some(&Tok::LParen) {
            return None;
        }
        let next = self.close(2)? + 1;
        if self.tok(next) != Some(&Tok::LParen) {
            return None;
        }
        let end = self.close(next)?;
        let words = |from: usize, to: usize| (from..to).map(|k| match self.tok(k) {
            Some(Tok::Var(v)) => Some(v.clone()),
            _ => None,
        });
        let index: Vec<String> = words(3, next - 1).step_by(2).collect::<Option<_>>()?;
        let args: Vec<String> = words(next + 1, end).step_by(2).collect::<Option<_>>()?;
        (!index.is_empty() && !args.is_empty() && self.tok(end + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq))).then(|| (name.clone(), args, end + 2))
    }

    /// `names` の呼び出し `B_(r)(a)`・`B_1(a)` の添字を、丸括弧の引数 `B(r)(a)`・`B(1)(a)` に書き直した文（無ければ None）
    pub(super) fn index_as_argument(&self, names: &[String]) -> Option<String> {
        let mut out = String::new();
        let mut from = 0;
        let mut k = 0;
        while let Some(tok) = self.tok(k) {
            if let Tok::Var(v) = tok {
                if names.contains(v) && self.tok(k + 1) == Some(&Tok::Sub) && self.tok(k + 2) == Some(&Tok::LParen) {
                    let end = self.close(k + 2)?;
                    if self.tok(end + 1) == Some(&Tok::LParen) {
                        out.extend(&self.chars[from..self.toks[k + 1].pos]);
                        from = self.toks[k + 2].pos;
                    }
                } else if self.tok(k + 1) == Some(&Tok::LParen) {
                    let digits = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
                    let index = names.iter().find_map(|n| {
                        let rest = v.strip_prefix(n.as_str())?;
                        rest.strip_prefix('_').filter(|r| !r.is_empty() && n.starts_with("bar_")).or(Some(rest).filter(|r| digits(r))).map(|r| (n, r))
                    });
                    if let Some((n, d)) = index {
                        out.extend(&self.chars[from..self.toks[k].pos]);
                        let d = if digits(d) { d.to_string() } else { written(d) };
                        glue(&mut out, &format!("{}({d})", written(n)));
                        from = self.toks[k + 1].pos;
                    }
                }
            }
            k += 1;
        }
        (from > 0).then(|| {
            out.extend(&self.chars[from..]);
            out
        })
    }

    pub(crate) fn new(text: &str) -> Option<Scan> {
        let mut toks = crate::parser::tokenize(text).ok()?;
        if matches!(toks.last(), Some(Token { tok: Tok::Eof, .. })) {
            toks.pop();
        }
        let chars: Vec<char> = text.chars().collect();
        // 位置が文と合わない読み替え（集合の集合の個数）は、書き換えない
        toks.iter().all(|t| t.pos < chars.len()).then_some(Scan { chars, toks, own: Vec::new() })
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

    /// 字句 `k` の始めの字の位置（字句の終わりより後ろなら、文の終わり。`b∈` のように途中で切れた行）
    pub(crate) fn start(&self, k: usize) -> usize {
        self.toks.get(k).map_or(self.chars.len(), |t| t.pos)
    }

    /// 字句 `k` の終わりの字の位置
    pub(crate) fn end(&self, k: usize) -> usize {
        let Some(from) = self.toks.get(k).map(|t| t.pos) else { return self.chars.len() };
        let mut end = self.toks[k + 1..].iter().map(|t| t.pos).find(|p| *p > from).unwrap_or(self.chars.len());
        while end > from + 1 && self.chars[end - 1].is_whitespace() {
            end -= 1;
        }
        end
    }

    pub(crate) fn chars(&self, a: usize, b: usize) -> String {
        self.chars[a..b.max(a)].iter().collect()
    }

    /// 字の番号 `a` から後ろの文
    pub(crate) fn from_char(&self, a: usize) -> String {
        self.chars(a, self.len())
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
        .filter(|&j| {
            // 種類の違う括弧 `(…⦄` は組でない（丸と角は、半開区間で混ざる）
            let end = &self.toks[j].tok;
            match &self.toks[k].tok {
                Tok::LParen | Tok::LBracket => matches!(end, Tok::RParen | Tok::RBracket),
                Tok::LMat => *end == Tok::RMat,
                Tok::Sym('⦃') => *end == Tok::Sym('⦄'),
                _ => true,
            }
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
        self.find_outside(f).is_some()
    }

    /// 括弧の外の、条件に合う 1 つ目の字句の番号
    pub(crate) fn find_outside(&self, f: impl Fn(&Tok) -> bool) -> Option<usize> {
        self.find_outside_by(&f)
    }

    fn find_outside_by(&self, f: &dyn Fn(&Tok) -> bool) -> Option<usize> {
        let mut depth = 0i32;
        (0..self.toks.len()).find(|&k| {
            let t = &self.toks[k].tok;
            let d = depth;
            depth += i32::from(opens(t)) - i32::from(closes(t));
            d == 0 && f(t)
        })
    }

    /// 字句 `k` を囲む括弧の、開きの番号（内側から）
    pub(crate) fn around(&self, k: usize) -> Vec<usize> {
        let mut stack = Vec::new();
        for j in 0..k {
            if opens(&self.toks[j].tok) {
                stack.push(j);
            } else if closes(&self.toks[j].tok) {
                stack.pop();
            }
        }
        stack.reverse();
        stack
    }

    /// 括弧 `open` が、大きさ・距離・内積の括弧か
    pub(crate) fn norm(&self, open: usize) -> bool {
        self.toks[open].tok == Tok::LParen
            && match open.checked_sub(1).and_then(|j| self.tok(j)) {
                Some(Tok::Func(f)) => *f == crate::functions::Func::Abs,
                Some(Tok::Op(o)) => matches!(o.as_str(), "norm" | "dist" | "dot" | "angle"),
                _ => false,
            }
    }

    pub(crate) fn in_norm(&self, k: usize) -> bool {
        self.around(k).into_iter().any(|o| self.norm(o))
    }

    /// 点 `p` の成分 `p_1`・`p_x`・`p_(x)` の番号のいちばん大きいもの（1 から）。成分に使われていなければ None
    pub(crate) fn components(&self, p: &str) -> Option<usize> {
        (0..self.toks.len()).filter_map(|k| self.component_at(k).filter(|c| c.0 == p).map(|c| c.1 + 1)).max()
    }

    /// 仮の引数 `names` の中の `w2` を、点 w の成分でなく 1 つの文字にする（$f(w_1,w_2)=w_1w_2$。$w_1$ は字句では座標の w と同じ）
    pub(super) fn with_letters(mut self, names: &[String]) -> Scan {
        self.own = names.iter().filter(|n| component(n).is_some()).cloned().collect();
        self
    }

    /// 1 文字の元で集める集合 `⦃p∣…⦄` の p か
    pub(crate) fn gathered(&self, v: &str) -> bool {
        (0..self.toks.len()).any(|k| self.toks[k].tok == Tok::Sym('⦃') && matches!(self.tok(k + 1), Some(Tok::Var(p)) if p == v) && self.tok(k + 2) == Some(&Tok::Sym('∣')))
    }

    /// 字句 `k` から、点の成分 `p_1`・`p_x` と読めるか
    pub(crate) fn component_from(&self, k: usize) -> bool {
        self.component_at(k).is_some()
    }

    /// 字句 `k` から始まる成分: 点の名前・番号（0 から）・終わりの字句
    fn component_at(&self, k: usize) -> Option<(&str, usize, usize)> {
        let Tok::Var(v) = self.tok(k)? else { return None };
        if self.tok(k + 1) == Some(&Tok::Sub) {
            let j = match self.tok(k + 3)? {
                Tok::Var(l) => ["x", "y", "z"].iter().position(|c| c == l)?,
                Tok::Num(n) if (1.0..=MOST as f64).contains(n) && n.fract() == 0.0 => *n as usize - 1,
                _ => return None,
            };
            return (self.tok(k + 4) == Some(&Tok::RParen)).then_some((v, j, k + 4));
        }
        if self.own.contains(v) {
            return None;
        }
        component(v).map(|(p, j)| (p, j, k))
    }

    /// 字句 `k` の所まで届いている束縛の文字（`∀x …k…`・`⦃x∣…k…⦄` の x）。命令の作用域は、囲む括弧の終わりまで
    pub(super) fn bound_at(&self, k: usize) -> BTreeSet<String> {
        let around = self.around(k);
        let none = |_: &str| false;
        let mut out = BTreeSet::new();
        for q in 0..k {
            let set = self.toks[q].tok == Tok::Sym('⦃');
            let head = match &self.toks[q].tok {
                Tok::Op(op) if binds(op) && self.tok(q + 1) == Some(&Tok::LParen) => self.close(q + 1).filter(|&end| end < k && self.around(q).first().is_none_or(|o| around.contains(o))),
                _ if set && around.contains(&q) => self.close(q),
                _ => None,
            };
            let Some(scan) = head.and_then(|end| Scan::new(&self.chars(self.start(q), self.end(end)))) else { continue };
            // 集合は、いちばん外の ∣ の左だけ（中の命令は、それぞれの届く所で見る）
            let given = if set { scan.given_to_maps() } else { BTreeSet::new() };
            let own = if set { scan.bar().and_then(|bar| Scan::new(&format!("{}∣0=0⦄", scan.until(bar)))) } else { Some(scan) };
            out.extend(own.iter().flat_map(|s| s.bound(&none)).filter(|v| !given.contains(v)));
        }
        out
    }

    /// 集合 $\{(f(a),f(b))\mid f\in Y^X\}$ の、動く写像 $f$ に渡した名前だけの引数（$a$・$b$ は $X$ の元で、束縛した文字でない）
    fn given_to_maps(&self) -> BTreeSet<String> {
        let Some(bar) = self.bar() else { return BTreeSet::new() };
        let var = |k: usize| if let Some(Tok::Var(v)) = self.tok(k) { Some(v) } else { None };
        let moves = |f: &String| (bar + 1..self.toks.len()).any(|j| var(j) == Some(f) && self.tok(j + 1) == Some(&Tok::Sym('∈')));
        (1..bar)
            .filter(|&j| self.tok(j + 1) == Some(&Tok::LParen) && self.tok(j + 3) == Some(&Tok::RParen) && var(j).is_some_and(|f| moves(f)))
            .filter_map(|j| var(j + 2).filter(|v| !moves(v)).cloned())
            .collect()
    }

    /// `⦃…∣…⦄` の、いちばん外の ∣
    fn bar(&self) -> Option<usize> {
        (1..self.toks.len()).find(|&j| self.toks[j].tok == Tok::Sym('∣') && self.around(j).len() == 1)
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
}

/// `busy` にない文字 1 つ（`busy` に足す）
pub(super) fn fresh(busy: &mut BTreeSet<String>, global: &dyn Fn(&str) -> bool) -> String {
    // 1 文字が尽きたら、番号つき
    let l = FRESH.chars().map(String::from).chain((1..).map(|n| format!("k{n}"))).find(|c| !busy.contains(c) && !global(c)).expect("数は尽きない");
    busy.insert(l.clone());
    l
}

/// 付け替えに使う文字（座標・媒介変数・i・e は意味を持つので使わない）
const FRESH: &str = "kmnjlpqshcdabrosKMNJLPQSHCDABR";

/// 本体 `body` の引数 `params` に `taken` を入れる（None は数の引数のまま）。`extra` は足す引数
pub(super) fn fill(body: &Scan, params: &[String], taken: &[Option<&Taken>], extra: &[String], global: &dyn Fn(&str) -> bool) -> Filled {
    // 入れる文に出てくる名前。本体の束縛の変数・残る引数が同じ名前なら、本体の側を付け替える
    let incoming: BTreeSet<String> = taken.iter().flatten().flat_map(|t| t.names.iter().chain(&t.locals).cloned()).chain(extra.iter().cloned()).collect();
    let bound = body.bound(global);
    let mut busy: BTreeSet<String> = body.names().into_iter().chain(incoming.iter().cloned()).chain(params.iter().cloned()).collect();
    let mut renamed: Vec<(String, String)> = Vec::new();
    for b in bound.iter().filter(|b| incoming.contains(*b) && !params.contains(b)) {
        renamed.push((b.clone(), fresh(&mut busy, global)));
    }
    // 残る引数の文字と、引数ごとの入れる文
    let mut left: Vec<String> = Vec::new();
    let mut texts: Vec<Put> = Vec::new();
    for (p, t) in params.iter().zip(taken) {
        match t {
            None => {
                let l = if incoming.contains(p) { fresh(&mut busy, global) } else { p.clone() };
                texts.push(Put::One(written(&l)));
                left.push(l);
            }
            Some(t) if !t.numbers.is_empty() => {
                let letters: Vec<String> = t.numbers.iter().map(|_| fresh(&mut busy, global)).collect();
                left.extend(letters.iter().cloned());
                texts.push(Put::Parts(letters));
            }
            Some(t) if t.indexed => texts.push(Put::Row(t.text.clone())),
            Some(t) => texts.push(Put::One(t.text.clone())),
        }
    }
    left.extend(extra.iter().cloned());
    Filled { text: put(body, 0..body.toks.len(), params, &texts, &renamed), params: left }
}

/// 字句の範囲 `range` の中の、`params` の文字を `texts` に、`renamed` の文字を付け替えた、文の全部
pub(super) fn put(body: &Scan, range: std::ops::Range<usize>, params: &[String], texts: &[Put], renamed: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut done = 0;
    let mut k = range.start;
    while k < range.end {
        let part = body.component_at(k).and_then(|(p, j, end)| match params.iter().position(|q| q == p).map(|i| &texts[i]) {
            Some(Put::Parts(ls)) => ls.get(j).map(|l| (written(l), end)),
            // 1 つの字句の番号 `a1`（`a_(k)` は、名前だけが替わる）
            Some(Put::Row(t)) if end == k => Some((format!("{t}_({})", j + 1), end)),
            _ => None,
        });
        // 番号の式で引いた成分 `p_(k)`: 番号ごとの場合分け（番号が Σ の文字でも、点が座標 (x,y) でも書ける。文書 33 の TI11）
        let part = part.or_else(|| {
            let Tok::Var(v) = &body.toks[k].tok else { return None };
            let Put::Parts(ls) = &texts[params.iter().position(|p| p == v)?] else { return None };
            if body.tok(k + 1) != Some(&Tok::Sub) || body.tok(k + 2) != Some(&Tok::LParen) {
                return None;
            }
            let end = body.close(k + 2)?;
            let index = Scan::new(&body.chars(body.end(k + 2), body.start(end)))?;
            let index = put(&index, 0..index.toks.len(), params, texts, renamed);
            let cases: Vec<String> = ls.iter().enumerate().map(|(j, l)| format!("{},{}={}", written(l), index.trim(), j + 1)).collect();
            Some((format!("@cases({})", cases.join(";")), end))
        });
        let new = part.or_else(|| if let Tok::Var(v) = &body.toks[k].tok { replaced(v, params, texts, renamed).map(|t| (t, k)) } else { None });
        let Some((new, end)) = new else {
            k += 1;
            continue;
        };
        glue(&mut out, &body.chars(done, body.start(k)));
        glue(&mut out, &new);
        done = body.end(end);
        k = end + 1;
    }
    glue(&mut out, &body.chars(done, body.len()));
    out
}

/// 引数 1 つに入れるもの
pub(super) enum Put {
    One(String),
    /// 点の成分の文字
    Parts(Vec<String>),
    /// 番号つきで使う名前
    Row(String),
}

/// 字句 `v` に替わる文
fn replaced(v: &str, params: &[String], texts: &[Put], renamed: &[(String, String)]) -> Option<String> {
    if let Some(k) = params.iter().position(|p| p == v) {
        return Some(match &texts[k] {
            Put::One(t) | Put::Row(t) => t.clone(),
            Put::Parts(ls) => format!("({})", ls.join(",")),
        });
    }
    if let Some((_, new)) = renamed.iter().find(|r| r.0 == v) {
        return Some(written(new));
    }
    // 微分の記号 {d_x} の x
    let of = v.strip_prefix("d_")?;
    renamed.iter().find(|r| r.0 == of).map(|r| format!("{{d_{}}}", r.1))
}

/// 成分の名前 `p1`・`p_x` の、点の名前と番号（0 から）
fn component(v: &str) -> Option<(&str, usize)> {
    if let Some((p, l)) = v.split_once('_') {
        return ["x", "y", "z"].iter().position(|c| *c == l).map(|j| (p, j));
    }
    let (p, d) = crate::expand::split_subscript(v)?;
    let d: usize = d.parse().ok()?;
    (1..=MOST).contains(&d).then(|| (p, d - 1))
}

