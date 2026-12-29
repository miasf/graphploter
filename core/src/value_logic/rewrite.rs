//! 行の文の書き直し: 値どうしの ∧・∨・⊕・¬・⇒・⇔ を `@band(…)` などの呼び出しにする（種類の決め方は [`super`] の頭）。
//!
//! 字句の並びを、括弧の入れ子と演算の強さでたどる。関係（=・<・∈）は演算より弱く書かれるのがふつうなので、
//! `x∧y=x∨z` は字句の上では「x」「y=x」「z」に分かれる。値だけの切れ端は、隣の関係の側へくっつける（[`Row::glue`]）。
//! 両側に関係があってどちらへ付けるか決まらないときは、括弧を頼む。何も書き直さなければ、文はそのまま

use super::{Kind, Names};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{tokenize, Tok, Token};
use std::cell::Cell;

/// 値の切れ端。`out` はそのまま使うときの文、`value` は値の演算の引数になるときの文
#[derive(Debug, Clone)]
struct Val {
    kind: Kind,
    out: String,
    value: String,
    /// 論理の演算（か、その否定）でできているか
    logical: bool,
    /// 共役の形 conj(…)（論理の演算と同じ式の中では否定。D5）
    bar: bool,
}

#[derive(Debug, Clone)]
enum Item {
    Val(Val),
    /// 関係の連鎖 `¬ a=b<c`（`neg` は頭の ¬ の数）
    Chain { neg: usize, sides: Vec<Val>, rels: Vec<String> },
    /// ほかの文（量化・括弧でくくった文・演算でつないだ文）
    Stmt(String),
}

const QUANTIFIERS: [&str; 3] = ["exists", "forall", "unique"];
/// 中身が集合になる命令
const SET_OPS: [&str; 17] = ["derived", "cl", "interior", "ext", "relcl", "relint", "relbd", "relext", "class", "ub", "lb", "maximal", "minimal", "bigcup", "bigcap", "bigvee", "bigwedge"];
/// 集合を受けて数を返す名前（`{count}(⦃…⦄)`）
const MEASURES: [&str; 6] = ["count", "lambda", "length", "area", "volume", "measure"];

struct Row<'a> {
    chars: Vec<char>,
    toks: Vec<Token>,
    /// 開き括弧の字句 → 閉じ括弧の字句
    close: Vec<usize>,
    names: &'a Names,
    params: &'a Params,
    /// 束縛している名前（内側が後ろ）
    local: Vec<(String, Kind)>,
    /// 束縛している名前のうち、{0,1} か {0,1}^n を動くもの（`local` の番号）
    bits: Vec<usize>,
    rels: std::rc::Rc<Vec<String>>,
    changed: Cell<bool>,
}

fn opens(t: &Tok) -> bool {
    matches!(t, Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃' | '⟪'))
}

fn closes(t: &Tok) -> bool {
    matches!(t, Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄' | '⟫'))
}

/// 字句の開き括弧と閉じ括弧の組（合わなければ None）。(1, 2] のような区間も 1 組
pub(crate) fn brackets(toks: &[Token]) -> Option<Vec<usize>> {
    let mut close = vec![0; toks.len()];
    let mut stack = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if opens(&t.tok) {
            stack.push(k);
        } else if closes(&t.tok) {
            close[stack.pop()?] = k;
        }
    }
    stack.is_empty().then_some(close)
}

/// 行の文を書き直す（変わらなければ None）
pub(super) fn line(source: &str, names: &Names, params: &Params) -> Result<Option<String>, String> {
    // 矢印の書き方で {0,1}^n から {0,1} への写像を決めた行は、値の演算の関数にする
    if let Some(text) = super::vectors::arrow(source) {
        return Ok(Some(line(&text, names, params)?.unwrap_or(text)));
    }
    // 字句に分ける所が個数 #{…} を命令に替えるので、位置が合うように、先に替えた文で見る
    let counted = crate::views::set_of_sets::counted(source);
    let source = counted.as_deref().unwrap_or(source);
    let opened = super::vectors::open(source, names, params);
    let opened = super::vectors::exponents(opened.as_deref().unwrap_or(source), params).or(opened);
    let source = opened.as_deref().unwrap_or(source);
    let Ok(toks) = tokenize(source) else { return Ok(opened) };
    let Some(close) = brackets(&toks) else { return Ok(opened) };
    let local = head_params(&toks, &close).into_iter().map(|p| { let k = used_as(&toks, &p); (p, k) }).collect();
    let mut row = Row { chars: source.chars().collect(), toks, close, names, params, local, bits: Vec::new(), rels: crate::expand::relation_names(), changed: Cell::new(false) };
    let end = row.toks.len() - 1;
    let (text, _) = row.parts(0, end, true)?;
    Ok(if row.changed.get() { Some(text.trim().to_string()) } else { opened })
}

/// 定義の行の左辺 `f(x,y)=` の引数の名前
fn head_params(toks: &[Token], close: &[usize]) -> Vec<String> {
    let mut at = 1;
    let mut out = Vec::new();
    if !matches!(toks[0].tok, Tok::Var(_)) {
        return out;
    }
    // F_(n+1)(x)・D(f)(x)
    if toks.get(1).map(|t| &t.tok) == Some(&Tok::Sub) {
        at = close.get(2).copied().unwrap_or(0) + 1;
    }
    while toks.get(at).map(|t| &t.tok) == Some(&Tok::LParen) {
        for t in &toks[at + 1..close[at]] {
            match &t.tok {
                Tok::Var(v) => out.push(v.clone()),
                Tok::Comma => {}
                _ => return Vec::new(),
            }
        }
        at = close[at] + 1;
    }
    if toks.get(at).map(|t| &t.tok) == Some(&Tok::Rel(crate::parser::Rel::Eq)) { out } else { Vec::new() }
}

/// 引数・束縛の名前が、集合として使われているか（∪ の隣・∈ の右）。そうでなければ値
fn used_as(toks: &[Token], name: &str) -> Kind {
    let set = |t: Option<&Tok>, sides: &str| matches!(t, Some(Tok::Sym(c)) if sides.contains(*c));
    let found = toks.iter().enumerate().any(|(k, t)| {
        matches!(&t.tok, Tok::Var(v) if v == name)
            && (set(k.checked_sub(1).map(|k| &toks[k].tok), "∈∉∪∩∖△⊂⊆⊊⊄⊈⊃⊇∂∁") || set(toks.get(k + 1).map(|t| &t.tok), "∪∩∖△⊂⊆⊊⊄⊈⊃⊇ᶜ∋"))
    });
    // 範囲が冪集合
    let power = toks.windows(3).any(|w| matches!((&w[0].tok, &w[1].tok, &w[2].tok), (Tok::Var(v), Tok::Sym('∈'), Tok::Var(p)) if v == name && p.ends_with("_P")));
    if found || power { Kind::Set } else { Kind::Value }
}

/// 引数のある定義の行 `f(x,y)=…` の名前
pub(super) fn defined_name(source: &str) -> Option<String> {
    let toks = tokenize(source).ok()?;
    let close = brackets(&toks)?;
    let Tok::Var(name) = &toks[0].tok else { return None };
    (!head_params(&toks, &close).is_empty()).then(|| name.clone())
}

/// 定義の行の左辺の名前・引数（取るなら）・右辺の種類
pub(super) fn head_kind(source: &str, names: &Names, params: &Params) -> Option<(String, Option<Vec<String>>, Kind)> {
    let source = crate::expand::arrow_body(source).unwrap_or(source);
    let counted = crate::views::set_of_sets::counted(source);
    let source = counted.as_deref().unwrap_or(source);
    let toks = tokenize(source).ok()?;
    let close = brackets(&toks)?;
    let Tok::Var(name) = &toks[0].tok else { return None };
    if params.contains_key(name) {
        return None;
    }
    let mut at = 1;
    let indexed = toks[at].tok == Tok::Sub;
    if indexed {
        at = close.get(2).copied()? + 1;
    }
    let called = toks.get(at)?.tok == Tok::LParen;
    while toks.get(at)?.tok == Tok::LParen {
        at = close[at] + 1;
    }
    if toks.get(at)?.tok != Tok::Rel(crate::parser::Rel::Eq) {
        return None;
    }
    let args = head_params(&toks, &close);
    let local = args.iter().map(|p| (p.clone(), used_as(&toks, p))).collect();
    let name = name.clone();
    let end = toks.len() - 1;
    let mut row = Row { chars: source.chars().collect(), toks, close, names, params, local, bits: Vec::new(), rels: Default::default(), changed: Cell::new(false) };
    // 同じ行に書いた初項 `a_(n+1)=…, a_0=0`
    let stop = (at + 1..end).find(|&k| row.top(at + 1, k) && row.toks[k].tok == Tok::Comma).unwrap_or(end);
    // 漸化式 p_(n+1)=p_(n)⊕q_(n) の p は、集合・関係の記号が無ければ数列（決めていない名前どうしの ⊕ でも、命題ではなく値）
    let stepped = indexed && !called && row.toks[3..row.close[2]].iter().any(|t| t.tok == Tok::Plus)
        && !row.toks[at + 1..stop].iter().any(|t| matches!(t.tok, Tok::Rel(_) | Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁' | '∅' | '∈' | '∉' | '⦃')));
    let kind = match row.formula(at + 1, stop, false).ok()? {
        Item::Val(v) => v.kind,
        _ if stepped => Kind::Value,
        // 右辺が文（集合の定義 A = x>0 など）
        _ => Kind::Set,
    };
    // 決めていない名前だけの右辺は、値とは限らない。引数のある定義は、読めていれば値
    Some((name, called.then_some(args), if kind == Kind::Unknown && (called || stepped) { Kind::Value } else { kind }))
}

/// 右辺が 0・1 の値の演算だけの関数の定義なら、その名前（D3。演算が 1 つも無い `f(x,y)=x` は含まない）
pub(super) fn boolean_head(source: &str, known: &std::collections::BTreeSet<String>, sliders: &std::collections::BTreeSet<String>) -> Option<String> {
    let toks = tokenize(source).ok()?;
    let close = brackets(&toks)?;
    let params = head_params(&toks, &close);
    let Tok::Var(name) = &toks.first()?.tok else { return None };
    if params.is_empty() || !source.contains(['@', '(']) {
        return None;
    }
    let eq = toks.iter().position(|t| t.tok == Tok::Rel(crate::parser::Rel::Eq))?;
    let mut logic = false;
    let mut at = eq + 1;
    while at < toks.len() - 1 {
        let k = at;
        at += 1;
        match &toks[k].tok {
            Tok::Op(o) if super::function(o).is_some() => logic = true,
            // ブール関数の微分もブール関数。向き @ddir((1,1))・@ddir(v) の中は見ない
            Tok::Op(o) if o == "diff" => {}
            Tok::Op(o) if o == "ddir" || o == "dirv" => at = close[k + 1] + 1,
            Tok::Var(v) if known.contains(v) => logic = true,
            // 代数標準形・多数決の命令（文書 32 の BA3）の値も 0・1 だけ
            Tok::Var(v) if matches!(v.as_str(), "anf" | "maj") => logic = true,
            Tok::Var(v) if params.contains(v) || sliders.contains(v) => {}
            Tok::Num(v) if *v == 0.0 || *v == 1.0 => {}
            Tok::LParen | Tok::RParen | Tok::Comma => {}
            _ => return None,
        }
    }
    logic.then(|| name.clone())
}

fn call(name: &str, args: &[&str]) -> String {
    format!("@{name}({})", args.join(","))
}

/// 演算の弱い順の段（同じ段は左から）
pub(crate) const LEVELS: [&str; 5] = ["⇔", "⇒⇐", "∨⊽", "⊕⊙", "∧⊼"];

impl Row<'_> {
    fn text(&self, a: usize, b: usize) -> String {
        self.chars[self.toks[a].pos..self.toks[b].pos].iter().collect()
    }

    /// `a` から始まる並びの中で、`k` が括弧の外か
    fn top(&self, a: usize, k: usize) -> bool {
        let mut i = a;
        while i < k {
            i = if opens(&self.toks[i].tok) { self.close[i] + 1 } else { i + 1 };
        }
        i == k
    }

    /// 括弧の外の字句の番号（開き括弧そのものは入る）
    fn outside(&self, a: usize, b: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut i = a;
        while i < b {
            out.push(i);
            i = if opens(&self.toks[i].tok) { self.close[i] + 1 } else { i + 1 };
        }
        out
    }

    fn kind_of(&self, name: &str) -> Kind {
        if let Some((_, k)) = self.local.iter().rev().find(|l| l.0 == name) {
            return *k;
        }
        self.names.kind(name, self.params)
    }

    /// `,`・`;` で並んだ条件・引数の文と、種類（いちばん強いもの）。`row` は行のいちばん外
    fn parts(&mut self, a: usize, b: usize, row: bool) -> Result<(String, Kind), String> {
        let mut out = String::new();
        let mut kind = Kind::Unknown;
        let mut from = a;
        let cuts: Vec<usize> = self.outside(a, b).into_iter().filter(|&k| matches!(self.toks[k].tok, Tok::Comma | Tok::Semi | Tok::Sym('↦'))).chain([b]).collect();
        for k in cuts {
            if from < k {
                let item = self.formula(from, k, row)?;
                if let Item::Val(v) = &item {
                    kind = kind.max(v.kind);
                }
                // 引数・成分の中の値は、演算でできていれば値の演算にする
                out += &match item {
                    Item::Val(v) if v.logical && v.kind == Kind::Value => self.valued(&v),
                    item => self.shown(item),
                };
            }
            if k < b {
                out += &self.text(k, k + 1);
                from = k + 1;
            }
        }
        Ok((out, kind))
    }

    /// 値の演算の文を使う（書き直した印を付ける）
    fn valued(&self, v: &Val) -> String {
        if v.value != v.out {
            self.changed.set(true);
        }
        v.value.clone()
    }

    /// そのまま使うときの文
    fn shown(&self, item: Item) -> String {
        match item {
            Item::Val(v) => v.out,
            Item::Stmt(t) => t,
            Item::Chain { neg, sides, rels } => {
                let value = sides.iter().any(|s| s.kind == Kind::Value) && sides.iter().all(|s| s.kind != Kind::Other);
                let logical = value && sides.iter().any(|s| s.logical);
                let mut out = "¬".repeat(neg);
                for (k, s) in sides.iter().enumerate() {
                    if k > 0 {
                        out += &rels[k - 1];
                    }
                    out += &if logical && s.kind != Kind::Set && (s.logical || s.bar) { self.valued(s) } else { s.out.clone() };
                }
                out
            }
        }
    }

    /// 論理式 1 つ（`,` を含まない）
    fn formula(&mut self, a: usize, b: usize, row: bool) -> Result<Item, String> {
        // 量化から後ろは、その中身
        let outside = self.outside(a, b);
        let stop = outside.iter().copied().find(|&k| matches!(&self.toks[k].tok, Tok::Op(n) if QUANTIFIERS.contains(&n.as_str()))).unwrap_or(b);
        for level in LEVELS {
            let mut cuts: Vec<usize> = outside.iter().copied().filter(|&k| k < stop && matches!(self.toks[k].tok, Tok::Sym(c) if level.contains(c))).collect();
            if level.contains('∧') {
                // ⨁_k a_k∧b_k: 中身は ∧ でつないだ所まで
                if let Some(&first) = cuts.iter().find(|&&k| self.big_xor_before(a, k)) {
                    cuts.retain(|&k| k < first);
                }
            }
            if cuts.is_empty() {
                continue;
            }
            let mut items = Vec::new();
            let mut ops = Vec::new();
            let mut from = a;
            for k in cuts.into_iter().chain([b]) {
                items.push(self.formula(from, k, row && from == a)?);
                if k < b {
                    ops.push((k, if let Tok::Sym(c) = self.toks[k].tok { c } else { ' ' }));
                    from = k + 1;
                }
            }
            return self.join(items, ops, row);
        }
        if stop == a && a < b {
            return self.quantified(a, b);
        }
        self.atom(a, b)
    }

    /// 演算の前の切れ端が、⨁ で始まるか
    fn big_xor_before(&self, a: usize, k: usize) -> bool {
        let from = self.outside(a, k).into_iter().rev().take_while(|&i| !matches!(self.toks[i].tok, Tok::Sym('∧' | '⊼' | '∨' | '⊕' | '⇒' | '⇔') | Tok::Rel(_))).last();
        from.is_some_and(|i| matches!(&self.toks[i].tok, Tok::Op(o) if o == "bigoplus"))
    }

    fn join(&mut self, mut items: Vec<Item>, mut ops: Vec<(usize, char)>, row: bool) -> Result<Item, String> {
        // 値だけの切れ端を、隣の関係へ
        if items.iter().any(|i| !matches!(i, Item::Val(_))) {
            self.glue(&mut items, &mut ops, row)?;
        }
        if items.iter().all(|i| matches!(i, Item::Val(_))) {
            let mut vals: Vec<Val> = items.into_iter().filter_map(|i| if let Item::Val(v) = i { Some(v) } else { None }).collect();
            // ⇒ は右から
            if ops.iter().any(|o| o.1 == '⇒') {
                let mut acc = vals.pop().unwrap_or_else(|| self.name_only(""));
                while let (Some(v), Some(op)) = (vals.pop(), ops.pop()) {
                    acc = self.combine(op, v, acc);
                }
                return Ok(Item::Val(acc));
            }
            return Ok(Item::Val(self.fold(vals, &ops)));
        }
        if items.len() == 1 {
            return Ok(items.remove(0));
        }
        let mut out = String::new();
        for (k, i) in items.into_iter().enumerate() {
            if k > 0 {
                out += &self.text(ops[k - 1].0, ops[k - 1].0 + 1);
            }
            out += &self.shown(i);
        }
        Ok(Item::Stmt(out))
    }

    fn name_only(&self, text: &str) -> Val {
        Val { kind: Kind::Unknown, out: text.into(), value: text.into(), logical: false, bar: false }
    }

    fn fold(&self, vals: Vec<Val>, ops: &[(usize, char)]) -> Val {
        let mut it = vals.into_iter();
        let mut acc = it.next().unwrap_or_else(|| self.name_only(""));
        for (v, op) in it.zip(ops) {
            acc = self.combine(*op, acc, v);
        }
        acc
    }

    fn combine(&self, (at, op): (usize, char), l: Val, r: Val) -> Val {
        let joined = format!("{}{}{}", l.out, self.text(at, at + 1), r.out);
        let kind = l.kind.max(r.kind);
        if matches!(kind, Kind::Set | Kind::Other) {
            return Val { kind, out: joined.clone(), value: joined, logical: false, bar: false };
        }
        let (a, b) = (l.value.trim(), r.value.trim());
        let not = |t: String| call("bnot", &[&t]);
        let value = match op {
            '∧' => call("band", &[a, b]),
            '∨' => call("bor", &[a, b]),
            '⊕' => call("bxor", &[a, b]),
            '⇒' => call("bimp", &[a, b]),
            '⇐' => call("bimp", &[b, a]),
            '⊼' => not(call("band", &[a, b])),
            '⊽' => not(call("bor", &[a, b])),
            _ => not(call("bxor", &[a, b])),
        };
        if kind == Kind::Value {
            self.changed.set(true);
            return Val { kind, out: value.clone(), value, logical: true, bar: false };
        }
        Val { kind, out: joined, value, logical: true, bar: false }
    }

    /// 値だけの切れ端を、隣の関係の近い側にくっつける: 「x」∧「y=x」→「x∧y=x」
    fn glue(&mut self, items: &mut Vec<Item>, ops: &mut Vec<(usize, char)>, row: bool) -> Result<(), String> {
        let bare = |i: &Item| matches!(i, Item::Val(v) if matches!(v.kind, Kind::Value | Kind::Unknown));
        let usable = |v: &Val| matches!(v.kind, Kind::Value | Kind::Unknown);
        let mut i = 0;
        while i < items.len() {
            if !bare(&items[i]) {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < items.len() && bare(&items[j]) {
                j += 1;
            }
            let run_value = items[i..j].iter().any(|x| matches!(x, Item::Val(v) if v.kind == Kind::Value));
            // くっつけるのは = と ≠ の側だけ（x>0∧b は、x>(0∧b) と読まない）
            let near = |sides: Option<&Val>, rel: Option<&String>, more: &str| sides.filter(|s| usable(s)).map(|s| (s.kind == Kind::Value, rel.is_some_and(|r| "=≠".contains(r.trim()) || more.contains(r.trim()))));
            let left = match i.checked_sub(1).map(|k| &items[k]) {
                Some(Item::Chain { sides, rels, .. }) => near(sides.last(), rels.last(), "="),
                _ => None,
            };
            let right = match items.get(j) {
                Some(Item::Chain { sides, rels, .. }) => near(sides.first(), rels.first(), "∈∉"),
                _ => None,
            };
            let order = left.is_some_and(|l| !l.1) || right.is_some_and(|r| !r.1);
            let (left, right) = (left.filter(|l| l.1).map(|l| l.0), right.filter(|r| r.1).map(|r| r.0));
            // ⇒・⇔ は、定義の行 f(x,y)=x⇒y の右辺だけ
            let weak = matches!(ops[i.min(ops.len() - 1)].1, '⇒' | '⇐' | '⇔');
            let left = left.filter(|_| !weak || (row && i == 1 && self.defines(&items[0])));
            let right = right.filter(|_| !weak);
            let value = run_value || left == Some(true) || right == Some(true);
            if !value {
                i = j;
                continue;
            }
            match (left, right) {
                (Some(_), Some(_)) => {
                    let shown = items[i..j].iter().map(|x| if let Item::Val(v) = x { v.out.trim().to_string() } else { String::new() }).collect::<Vec<_>>().join("・");
                    return Err(format!("{shown} が、左の式と右の式のどちらの続きか決まりません。値の演算は (x ∧ y) = 1 のように括弧で囲んでください"));
                }
                (None, None) if order && run_value => {
                    return Err("値と不等式は ∧・∨ でつなげません。値は (x ∧ y) = 1 のように、比べる式で書いてください".into());
                }
                (None, None) => i = j,
                (Some(_), None) => {
                    let run: Vec<Val> = items.drain(i..j).filter_map(|x| if let Item::Val(v) = x { Some(v) } else { None }).collect();
                    let own: Vec<(usize, char)> = ops.drain(i - 1..j - 1).collect();
                    if let Item::Chain { sides, .. } = &mut items[i - 1] {
                        let last = sides.pop().unwrap_or_else(|| self.name_only(""));
                        let vals = std::iter::once(last).chain(run).collect::<Vec<_>>();
                        let joined = if own[0].1 == '⇒' { self.fold_right(vals, &own) } else { self.fold(vals, &own) };
                        sides.push(joined);
                    }
                }
                (None, Some(_)) => {
                    let mut vals: Vec<Val> = items.drain(i..j).filter_map(|x| if let Item::Val(v) = x { Some(v) } else { None }).collect();
                    let own: Vec<(usize, char)> = ops.drain(i..j).collect();
                    if let Item::Chain { neg, sides, .. } = &mut items[i] {
                        // x∨¬x=1 の ¬ は x に掛かる
                        let mut first = sides.remove(0);
                        for _ in 0..std::mem::take(neg) {
                            first = self.negate(first);
                        }
                        vals.push(first);
                        sides.insert(0, self.fold(vals, &own));
                    }
                }
            }
        }
        Ok(())
    }

    fn fold_right(&self, mut vals: Vec<Val>, ops: &[(usize, char)]) -> Val {
        let mut acc = vals.pop().unwrap_or_else(|| self.name_only(""));
        for (v, op) in vals.into_iter().rev().zip(ops.iter().rev()) {
            acc = self.combine(*op, v, acc);
        }
        acc
    }

    /// 定義の行の左辺 `f(x,y) =`・`b =`・`x_(n+1) =` で始まる連鎖か
    fn defines(&self, item: &Item) -> bool {
        let Item::Chain { neg: 0, rels, .. } = item else { return false };
        if rels.len() != 1 || rels[0].trim() != "=" || !matches!(self.toks[0].tok, Tok::Var(_)) {
            return false;
        }
        let mut at = 1;
        if self.toks[at].tok == Tok::Sub {
            at += 1;
        }
        while self.toks[at].tok == Tok::LParen {
            at = self.close[at] + 1;
        }
        self.toks[at].tok == Tok::Rel(crate::parser::Rel::Eq)
    }

    fn negate(&self, v: Val) -> Val {
        let value = call("bnot", &[v.value.trim()]);
        if v.kind == Kind::Value {
            self.changed.set(true);
            return Val { kind: v.kind, out: value.clone(), value, logical: true, bar: false };
        }
        Val { out: format!("¬{}", v.out), value, logical: true, bar: false, ..v }
    }

    /// `@forall(x∈S) 中身`
    fn quantified(&mut self, a: usize, b: usize) -> Result<Item, String> {
        let open = a + 1;
        if self.toks[open].tok != Tok::LParen {
            return Ok(Item::Stmt(self.text(a, b)));
        }
        let end = self.close[open];
        let head = self.text(a, open + 1) + &self.parts(open + 1, end, false)?.0 + &self.text(end, end + 1);
        // 束縛する名前（∈ か `,` の前。組も）
        let stop = (open + 1..end).find(|&k| self.toks[k].tok == Tok::Sym('∈') || self.toks[k].tok == Tok::Comma && self.top(open + 1, k)).unwrap_or(end);
        let depth = self.local.len();
        self.bind(open + 1, stop);
        let body = self.parts_of_rest(end + 1, b)?;
        self.local.truncate(depth);
        Ok(Item::Stmt(head + &body))
    }

    /// 量化の中身: 値だけの式は、文になっていない
    fn parts_of_rest(&mut self, a: usize, b: usize) -> Result<String, String> {
        let item = self.formula(a, b, false)?;
        self.condition(item)
    }

    /// 条件の位置に来た式の文。値だけなら「= 1」を頼む
    fn condition(&mut self, item: Item) -> Result<String, String> {
        match &item {
            Item::Val(v) if v.kind == Kind::Value && v.logical => Err("∧・∨・⊕・¬ の値だけでは条件になりません。(x ∨ y) = 1 のように、値を比べる式で書いてください".to_string()),
            _ => Ok(self.shown(item)),
        }
    }

    fn bind(&mut self, a: usize, b: usize) {
        // Σ_{x; x∈⦃0,1⦄} は、範囲を ; の後ろに書く
        let range = if self.toks[b].tok == Tok::Semi { (b + 1..self.toks.len()).find(|&k| self.toks[k].tok == Tok::Sym('∈')).unwrap_or(b) } else { b };
        let bits = [Tok::Sym('∈'), Tok::Sym('⦃'), Tok::Num(0.0), Tok::Comma, Tok::Num(1.0), Tok::Sym('⦄')].iter().enumerate().all(|(i, t)| self.toks.get(range + i).map(|t| &t.tok) == Some(t));
        // 外の名前を束縛し直したときのため、使い終わった番号は捨てる
        self.bits.retain(|k| *k < self.local.len());
        for k in a..b {
            if let Tok::Var(v) = &self.toks[k].tok {
                let kind = used_as(&self.toks, v);
                if bits {
                    self.bits.push(self.local.len());
                }
                self.local.push((v.clone(), kind));
            }
        }
    }

    /// 字句 a から b の前までが、{0,1} を動く名前（とその成分・積）だけでできているか。その上線は、共役でなく否定（共役なら書く意味が無い）
    fn over_bits(&self, a: usize, b: usize) -> bool {
        let mut names = 0;
        (a..b).all(|k| match &self.toks[k].tok {
            Tok::Var(v) => {
                names += 1;
                self.local.iter().rposition(|l| l.0 == *v).is_some_and(|k| self.bits.contains(&k))
            }
            Tok::Sub | Tok::LParen | Tok::RParen | Tok::Star | Tok::Func(Func::Conj) => true,
            Tok::Num(_) => k > a + 1 && self.toks[k - 2].tok == Tok::Sub,
            _ => false,
        }) && names > 0
    }

    /// 演算の無い切れ端: 頭の ¬ と、関係の連鎖か値
    fn atom(&mut self, a: usize, b: usize) -> Result<Item, String> {
        // 関係の定義の行の左辺 `x R y ⇔`（R がほかの定義と重なっていても、積と読まない）
        if a == 0 && b == 3 && self.toks[b].tok == Tok::Sym('⇔') && self.toks[..b].iter().all(|t| matches!(t.tok, Tok::Var(_))) {
            return Ok(Item::Stmt(self.text(a, b)));
        }
        let neg = (a..b).take_while(|&k| self.toks[k].tok == Tok::Sym('¬')).count();
        let from = a + neg;
        let mut cuts = Vec::new();
        for k in self.outside(from, b) {
            match &self.toks[k].tok {
                Tok::Rel(_) | Tok::Sym('∈' | '∉' | '∋' | '≠' | '∣' | '∤' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈' | '⊅' | '⊉') => cuts.push(k),
                // 関係 x∼y・x R y は、そのまま
                Tok::Sym('∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃') => return Ok(Item::Stmt(self.text(a, b))),
                // 収束・漸近の主張（f_n ⇉ f・f ∼ g・→）も文
                Tok::Op(o) if matches!(o.as_str(), "asymp" | "unif" | "tends") => return Ok(Item::Stmt(self.text(a, b))),
                // 条件「Σ … が収束」（文書 33 の TS4）
                t if crate::parser::is_convergence(t) => return Ok(Item::Stmt(self.text(a, b))),
                Tok::Var(n) if k > from && self.rels.contains(n) && !opens(&self.toks[k + 1].tok) && k + 1 < b => return Ok(Item::Stmt(self.text(a, b))),
                _ => {}
            }
        }
        if cuts.is_empty() {
            let mut item = self.operand(from, b)?;
            if neg > 0 {
                item = match item {
                    Item::Val(mut v) => {
                        for _ in 0..neg {
                            v = self.negate(v);
                        }
                        Item::Val(v)
                    }
                    other => Item::Stmt("¬".repeat(neg) + &self.shown(other)),
                };
            }
            return Ok(item);
        }
        let mut sides = Vec::new();
        let mut rels: Vec<String> = Vec::new();
        let mut start = from;
        let mut set_next = false;
        for k in cuts.into_iter().chain([b]) {
            let mut v = self.side(start, k)?;
            let sym = if k < b { &self.toks[k].tok } else { &Tok::Eof };
            let subset = matches!(sym, Tok::Sym(c) if crate::parser::SUBSET_CHARS.contains(*c));
            if set_next || subset || *sym == Tok::Sym('∋') {
                v.kind = Kind::Set;
            }
            sides.push(v);
            set_next = subset || matches!(sym, Tok::Sym('∈' | '∉'));
            if k < b {
                rels.push(self.text(k, k + 1));
                start = k + 1;
            }
        }
        Ok(Item::Chain { neg, sides, rels })
    }

    /// 関係の片側（頭の ¬ も）
    fn side(&mut self, a: usize, b: usize) -> Result<Val, String> {
        if a < b && self.toks[a].tok == Tok::Sym('¬') {
            let v = self.side(a + 1, b)?;
            return Ok(self.negate(v));
        }
        Ok(match self.operand(a, b)? {
            Item::Val(v) => v,
            other => {
                let out = self.shown(other);
                Val { kind: Kind::Other, value: out.clone(), out, logical: false, bar: false }
            }
        })
    }

    /// 掛け算・足し算でできた 1 つの項（論理の演算も関係も、括弧の外には無い）
    fn operand(&mut self, a: usize, b: usize) -> Result<Item, String> {
        if a >= b {
            return Ok(Item::Val(self.name_only("")));
        }
        // 括弧 1 つだけ
        if self.toks[a].tok == Tok::LParen && self.close[a] + 1 == b && !self.outside(a + 1, b - 1).iter().any(|&k| matches!(self.toks[k].tok, Tok::Comma | Tok::Semi)) && self.toks[b - 1].tok == Tok::RParen {
            let inner = self.formula(a + 1, b - 1, false)?;
            let (l, r) = (self.text(a, a + 1), self.text(b - 1, b));
            return Ok(match inner {
                Item::Val(v) => {
                    // 呼び出しになった値には、括弧が要らない
                    let value = if v.logical { v.value.clone() } else { format!("{l}{}{r}", v.value) };
                    let out = if v.logical && v.kind == Kind::Value { v.out.clone() } else { format!("{l}{}{r}", v.out) };
                    Item::Val(Val { out, value, ..v })
                }
                other => Item::Stmt(format!("{l}{}{r}", self.shown(other))),
            });
        }
        // ⨁_k 中身（D6）: 中身が値なら XOR の和。行列なら、今までどおり直和
        if matches!(&self.toks[a].tok, Tok::Op(o) if o == "bigoplus") && self.toks[a + 1].tok == Tok::LParen {
            return self.big_xor(a, b).map(Item::Val);
        }
        // 上線 1 つだけ（同じ式に論理の演算があれば否定。D5）
        if self.toks[a].tok == Tok::Func(Func::Conj) && self.toks[a + 1].tok == Tok::LParen && self.close[a + 1] + 1 == b {
            if let Item::Val(v) = self.formula(a + 2, b - 1, false)? {
                let value = call("bnot", &[v.value.trim()]);
                if v.logical && v.kind == Kind::Value || self.over_bits(a + 2, b - 1) {
                    self.changed.set(true);
                    return Ok(Item::Val(Val { kind: Kind::Value, out: value.clone(), value, bar: true, ..v }));
                }
                let out = self.text(a, a + 2) + &v.out + &self.text(b - 1, b);
                return Ok(Item::Val(Val { kind: v.kind, out, value, logical: false, bar: true }));
            }
        }
        let depth = self.local.len();
        let v = self.term(a, b);
        self.local.truncate(depth);
        v.map(Item::Val)
    }

    /// 字句を順にたどって、文と種類を作る
    fn term(&mut self, a: usize, b: usize) -> Result<Val, String> {
        let mut out = String::new();
        // 積の中の上線 x̄ y（`out` の範囲と、値の演算の中での否定の文）
        let mut bars: Vec<(std::ops::Range<usize>, String)> = Vec::new();
        let mut kind = Kind::Unknown;
        // ⊤・⊥ 1 つだけなら、値の演算の中では 1・0
        if a + 1 == b {
            let constant = match self.toks[a].tok {
                Tok::Sym('⊤') => Some("1"),
                Tok::Sym('⊥') => Some("0"),
                _ => None,
            };
            if let Some(v) = constant {
                return Ok(Val { value: v.into(), ..self.name_only(&self.text(a, b)) });
            }
        }
        let mut k = a;
        while k < b {
            let next = self.toks[k + 1].tok.clone();
            match self.toks[k].tok.clone() {
                // 最大の元 max ⦃…⦄（latex.ts は \max\{…\mid…\} をこの形で送る）
                Tok::Func(f @ (Func::Max | Func::Min)) if next == Tok::Sym('⦃') => {
                    let end = self.close[k + 1];
                    out += &format!(" @{}(", if f == Func::Max { "maxof" } else { "minof" });
                    out += &self.group(k + 1)?;
                    out += ") ";
                    self.changed.set(true);
                    kind = kind.max(Kind::Value);
                    k = end + 1;
                }
                Tok::Var(name) => {
                    // D_x f（f はブール関数か、値の演算の式）
                    if let Some((text, end)) = self.derivative(k, b)? {
                        out += &text;
                        kind = kind.max(Kind::Value);
                        k = end;
                        continue;
                    }
                    let mut end = k + 1;
                    let mut own = self.kind_of(&name);
                    out += &self.text(k, k + 1);
                    if next == Tok::Sub && end + 1 < b && self.toks[end + 1].tok == Tok::LParen {
                        out += &self.text(end, end + 1);
                        out += &self.group(end + 1)?;
                        end = self.close[end + 1] + 1;
                    }
                    if end < b && self.toks[end].tok == Tok::LParen {
                        if crate::views::named(&name) || crate::views::subscripted(&name).is_some() || MEASURES.contains(&name.as_str()) {
                            own = Kind::Value;
                        }
                        out += &self.group(end)?;
                        end = self.close[end] + 1;
                        if let Some(args) = self.normal_form_arguments(k, end) {
                            out += &format!("({args})");
                            self.changed.set(true);
                        }
                    }
                    kind = kind.max(own);
                    k = end;
                }
                Tok::Func(Func::Conj) if next == Tok::LParen => {
                    let end = self.close[k + 1];
                    let before = self.changed.get();
                    let inner = self.formula(k + 2, end, false)?;
                    let from = out.len();
                    kind = kind.max(Kind::Value);
                    match inner {
                        Item::Val(v) if !matches!(v.kind, Kind::Set | Kind::Other) => {
                            let not = format!(" {} ", call("bnot", &[v.value.trim()]));
                            if v.logical && v.kind == Kind::Value || self.over_bits(k + 2, end) {
                                self.changed.set(true);
                                out += &not;
                            } else {
                                out += &(self.text(k, k + 2) + &v.out + &self.text(end, end + 1));
                                bars.push((from..out.len(), not));
                            }
                        }
                        // 集合の閉包など
                        _ => {
                            self.changed.set(before);
                            out += &self.text(k, k + 1);
                            let (text, inner) = self.group_kind(k + 1)?;
                            out += &text;
                            kind = kind.max(inner);
                        }
                    }
                    k = end + 1;
                }
                // 関数の値 |S|・gcd(a,b) は、引数が集合でも数
                Tok::Func(f) if f != Func::Conj && next == Tok::LParen => {
                    out += &self.text(k, k + 1);
                    out += &self.group(k + 1)?;
                    kind = kind.max(Kind::Value);
                    k = self.close[k + 1] + 1;
                }
                Tok::Op(name) if QUANTIFIERS.contains(&name.as_str()) => {
                    out += &self.text(k, b);
                    return Ok(Val { kind: Kind::Other, value: out.clone(), out, logical: false, bar: false });
                }
                // ∂f/∂x の f（引数の名前に x がある、2 変数以上の関数）には、引数を付ける: @diff(x) f(x,y)
                Tok::Op(name) if name == "diff" && next == Tok::LParen && self.bare_function(k, b).is_some() => {
                    let (f, args) = self.bare_function(k, b).unwrap_or_default();
                    out += &format!("{}{}({args})", self.text(k, f), self.text(f, f + 1).trim());
                    self.changed.set(true);
                    kind = kind.max(Kind::Value);
                    k = f + 1;
                }
                Tok::Op(name) => {
                    out += &self.text(k, k + 1);
                    if SET_OPS.contains(&name.as_str()) {
                        kind = kind.max(Kind::Set);
                    } else if !matches!(name.as_str(), "bigoplus" | "bigotimes") {
                        kind = kind.max(Kind::Value);
                    }
                    k += 1;
                    if k < b && self.toks[k].tok == Tok::LParen {
                        let end = self.close[k];
                        // Σ_{(a,b)∈S}・Σ_{k=1}^{n} が束縛する名前は、後ろの中身でも使う
                        let binder = matches!(name.as_str(), "sumset" | "prodset" | "sum" | "prod" | "int" | "lim" | "seqlim" | "max" | "min" | "sup" | "inf" | "bigoplus" | "bigotimes" | "bigcup" | "bigcap" | "bigvee" | "bigwedge");
                        if binder {
                            let stop = (k + 1..end).find(|&i| matches!(self.toks[i].tok, Tok::Semi | Tok::Sym('∈')) || self.toks[i].tok == Tok::Comma && self.top(k + 1, i)).unwrap_or(end);
                            self.bind(k + 1, stop);
                        }
                        out += &self.group(k)?;
                        k = end + 1;
                    }
                }
                t if opens(&t) => {
                    let (text, inner) = self.group_kind(k)?;
                    out += &text;
                    kind = kind.max(match t {
                        Tok::LMat => Kind::Other,
                        Tok::Sym('⦃' | '⟪') => Kind::Set,
                        Tok::LParen => inner,
                        _ => Kind::Value,
                    });
                    k = self.close[k] + 1;
                }
                t => {
                    kind = kind.max(match t {
                        Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁' | '∅' | '∂' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ') | Tok::Compose => Kind::Set,
                        Tok::Sym('⊗') => Kind::Other,
                        Tok::Sym('⊤' | '⊥') | Tok::Prime => Kind::Unknown,
                        _ => Kind::Value,
                    });
                    out += &self.text(k, k + 1);
                    k += 1;
                }
            }
        }
        let mut value = out.clone();
        for (at, not) in bars.iter().rev() {
            value.replace_range(at.clone(), not);
        }
        Ok(Val { kind, value, out, logical: false, bar: !bars.is_empty() })
    }

    /// 括弧の全体の文
    fn group(&mut self, open: usize) -> Result<String, String> {
        Ok(self.group_kind(open)?.0)
    }

    /// 括弧の全体の文と、中身の種類
    fn group_kind(&mut self, open: usize) -> Result<(String, Kind), String> {
        let end = self.close[open];
        let (l, r) = (self.text(open, open + 1), self.text(end, end + 1));
        // 集合 ⦃点∣条件⦄
        if self.toks[open].tok == Tok::Sym('⦃') {
            if let Some(bar) = self.outside(open + 1, end).into_iter().find(|&k| self.toks[k].tok == Tok::Sym('∣')) {
                let depth = self.local.len();
                self.bind(open + 1, bar);
                let head = self.parts(open + 1, bar, false)?.0;
                let mut out = l + &head + &self.text(bar, bar + 1);
                let mut from = bar + 1;
                let cuts: Vec<usize> = self.outside(from, end).into_iter().filter(|&k| self.toks[k].tok == Tok::Comma).chain([end]).collect();
                for k in cuts {
                    let item = self.formula(from, k, false)?;
                    out += &self.condition(item)?;
                    if k < end {
                        out += &self.text(k, k + 1);
                        from = k + 1;
                    }
                }
                self.local.truncate(depth);
                return Ok((out + &r, Kind::Set));
            }
        }
        let (inner, kind) = self.parts(open + 1, end, false)?;
        Ok((l + &inner + &r, kind))
    }

    /// `@diff(x) f` の f が、引数を書いていない 2 変数以上の関数なら、その字句と、引数の文
    fn bare_function(&self, at: usize, b: usize) -> Option<(usize, String)> {
        let end = self.close[at + 1];
        let Tok::Var(x) = &self.toks[at + 2].tok else { return None };
        self.with_arguments(end + 1, b, x)
    }

    /// 式の中の代数標準形 `{anf}(f)`（`at` から `end` の前まで）に付ける引数: 定義の行 g(x,y,z)=anf(f) は左辺の引数、
    /// ほかの行は座標。引数を書いてあるか、行がこれだけなら None
    fn normal_form_arguments(&self, at: usize, end: usize) -> Option<String> {
        if self.toks[at].tok != Tok::Var("anf".into()) || self.toks[end].tok == Tok::LParen || at == 0 && end + 1 == self.toks.len() {
            return None;
        }
        // 関数を受ける命令 cube(anf(f))・Inf_x(anf(f)) の中では、関数のまま渡す
        let around = (0..at).rev().find(|&o| self.close[o] > at && self.toks[o].tok == Tok::LParen).and_then(|o| o.checked_sub(1));
        let name = around.map(|k| match self.toks[k].tok {
            Tok::RParen => (0..k).rev().find(|&q| self.close[q] == k).and_then(|q| q.checked_sub(2)).unwrap_or(k),
            _ => k,
        });
        if matches!(name.map(|k| &self.toks[k].tok), Some(Tok::Var(n)) if n != "maj" && (crate::views::named(n) || crate::views::subscripted(n).is_some())) {
            return None;
        }
        let head = head_params(&self.toks, &self.close);
        let count = match (&self.toks[at + 2].tok, end == at + 4) {
            (Tok::Var(f), true) => self.names.functions.get(f).map(Vec::len),
            _ => None,
        };
        let args = match count {
            Some(n) if head.is_empty() => (0..n).map(crate::equation::coord_name).collect(),
            None if head.is_empty() => return None,
            _ => head,
        };
        Some(args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(","))
    }

    fn with_arguments(&self, f: usize, b: usize, x: &str) -> Option<(usize, String)> {
        let Tok::Var(name) = &self.toks.get(f).filter(|_| f < b)?.tok else { return None };
        let args = self.names.functions.get(name).filter(|a| a.len() > 1 && a.iter().any(|a| a == x))?;
        if matches!(self.toks[f + 1].tok, Tok::LParen | Tok::Prime | Tok::Sub) {
            return None;
        }
        Some((f, args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",")))
    }

    /// `D_(x) f`・`D_(x)D_(y) f(x,y)`・`D_(x)(x∧y)` を `@diff(x) …` に（f がブール関数か、中身が値の演算のときだけ。D3）
    fn derivative(&mut self, at: usize, b: usize) -> Result<Option<(String, usize)>, String> {
        let head = |k: usize| -> Option<String> {
            let t = |i: usize| self.toks.get(k + i).map(|t| &t.tok);
            match (t(0), t(1), t(2), t(3), t(4)) {
                (Some(Tok::Var(d)), Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen)) if d == "D" => Some(v.clone()),
                _ => None,
            }
        };
        let mut vars = Vec::new();
        let mut k = at;
        while let Some(v) = head(k).filter(|_| k + 5 <= b) {
            vars.push(v);
            k += 5;
        }
        if vars.is_empty() || k >= b || self.kind_of("D") != Kind::Unknown {
            return Ok(None);
        }
        let boolean = match &self.toks[k].tok {
            Tok::Var(f) => self.names.booleans.contains(f),
            Tok::LParen => {
                let changed = self.changed.get();
                let logical = matches!(self.formula(k + 1, self.close[k], false)?, Item::Val(v) if v.logical && v.kind == Kind::Value);
                self.changed.set(changed);
                logical
            }
            _ => false,
        };
        if !boolean {
            return Ok(None);
        }
        // D_v f の v がほかの行で決めた向き (1,1) なら、向きつきの差分。決めていない名前は、黙って 0 にしない
        let head_args = if let Tok::Var(f) = &self.toks[k].tok { self.names.functions.get(f) } else { None };
        let direction = |v: &str| -> Result<bool, String> {
            let Some(args) = head_args else { return Ok(false) };
            let written = matches!(self.toks[k + 1].tok, Tok::LParen) && (k + 2..self.close[k + 1]).any(|i| matches!(&self.toks[i].tok, Tok::Var(n) if n == v));
            if args.iter().any(|a| a == v) || written || crate::equation::coord_index(v).is_some() {
                return Ok(false);
            }
            if !self.params.contains_key(v) && (self.names.kinds.contains_key(v) || super::basis_index(v).is_some_and(|k| k <= args.len())) {
                return Ok(true);
            }
            Err(format!("D_{v} の {v} は、関数の変数でも、向きを決めた名前でもありません（{v}=(1,0) のように、0 と 1 の組の行を足してください）"))
        };
        let mut text = String::new();
        for v in &vars {
            text += &if direction(v)? { format!(" @ddir({}) ", crate::views::written(v)) } else { format!(" @diff({v}) ") };
        }
        self.changed.set(true);
        if let Some((f, args)) = vars.last().and_then(|x| self.with_arguments(k, b, x)) {
            text += &format!("{}({args})", self.text(f, f + 1).trim());
            k += 1;
        }
        Ok(Some((text, k)))
    }

    /// `@bigoplus(k,1,n) 中身`・`@bigoplus(S; S⊆A) 中身` → `mod(Σ 中身, 2)`（中身は 0・1 だけ）
    fn big_xor(&mut self, a: usize, b: usize) -> Result<Val, String> {
        let end = self.close[a + 1];
        let depth = self.local.len();
        let stop = (a + 2..end).find(|&i| self.toks[i].tok == Tok::Semi || self.toks[i].tok == Tok::Comma && self.top(a + 2, i)).unwrap_or(end);
        self.bind(a + 2, stop);
        let head = self.group(a + 1)?;
        let body = self.formula(end + 1, b, false)?;
        self.local.truncate(depth);
        let plain = |this: &Row, kind| {
            let out = this.text(a, b);
            Val { kind, value: out.clone(), out, logical: false, bar: false }
        };
        let Item::Val(v) = body else { return Ok(plain(self, Kind::Other)) };
        if v.kind != Kind::Value {
            return Ok(plain(self, if v.kind == Kind::Unknown { Kind::Unknown } else { Kind::Other }));
        }
        self.changed.set(true);
        let set = self.outside(a + 2, end).iter().any(|&k| self.toks[k].tok == Tok::Semi);
        let out = format!(" mod ( @{}{} @band({},1),2)", if set { "sumset" } else { "sum" }, head.trim(), v.value.trim());
        Ok(Val { kind: Kind::Value, value: out.clone(), out, logical: true, bar: false })
    }
}
