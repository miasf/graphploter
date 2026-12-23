//! 論理回路の記法の行（計画 `docs/plan-logic-circuits.md` の BL1）。
//!
//! 行の ⚙「ブール代数として読む」を入れた行は、画面が `@boolean(エンジンの文字列)` で包んで送る。中身は:
//!
//! - 和 `+`（∨ も）、積（並べる・`*`・∧）、否定 `conj(…)`（LaTeX の `\overline`）・後置の `'`・¬、XOR `⊕`、XNOR `⊙`、⇒・⇔、定数 `0`・`1`（⊥・⊤ も）
//! - 強さは弱い順に ⇔ < ⇒ < 和 < ⊕・⊙ < 積 < 否定（教科書の約束: 積は和より強い）
//! - 最小項・最大項の記法 `@minterms(1, 3, 5)`（$\sum m$）・`@maxterms(0, 2)`（$\prod M$）・`@dontcare(2, 7)`（$d$。いちばん外の和か積の項だけ）
//! - 左辺 `F(A, B, C) =` があれば、その順を変数の順にする（先頭がいちばん上の桁。D5）。`F =` だけなら名前の順
//!
//! 答えは回路の記法の最小積和形（$A\overline{B} + C$）と、0・1 の真理値表（000 の行から。ドントケアは X）

use super::boolean::{bit, minimize_with_dc, name_latex, Dnf, Truth, MAX_VARS};
use super::{Outcome, Report};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{tokenize, Constant, Rel, Tok, Token};

/// 回路の記法の式の木
#[derive(Debug, Clone, PartialEq)]
pub enum BExpr {
    Const(bool),
    Var(String),
    Not(Box<BExpr>),
    And(Vec<BExpr>),
    Or(Vec<BExpr>),
    Xor(Box<BExpr>, Box<BExpr>),
    Xnor(Box<BExpr>, Box<BExpr>),
    Implies(Box<BExpr>, Box<BExpr>),
    /// 最小項の番号の並び（$\sum m$）。`max` が true なら最大項の並び（$\prod M$）
    Terms { max: bool, list: Vec<u16> },
    /// ドントケア（いちばん外の和・積の項だけ。読んだ後で取り出す）
    DontCare(Vec<u16>),
    /// ブール微分 $\frac{\partial f}{\partial x} = f|_{x=1} \oplus f|_{x=0}$（BL3）
    Diff(String, Box<BExpr>),
    /// ほかの ⚙ の行で定義した関数（BL6）。`vars` はその定義の変数（名前で今の行の変数に対応させる）、`on` は真の組（ドントケアは 0）
    Defined { name: String, vars: Vec<String>, on: Vec<u16> },
    /// 引数を書いた呼び出し `F(0, B, C)`（文書 32 の BA1）。`on` は真の組（引数の順）
    Applied { name: String, on: Vec<u16>, args: Vec<BExpr> },
}

thread_local! {
    /// ⚙ の行の定義（名前 → `@boolean(…)` の中身）。描く道・厳密値の道の両方で、定義の行の一覧から作る（[`set_defs`]）
    static DEFS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 定義を読んでいる深さ（循環を止める）
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 定義の行の一覧（改行区切り。数の式の定義も混ざる）から、⚙ の行（`@boolean(F… = …)`）の定義を覚える
pub fn set_defs(src: &str) {
    let mut out = Vec::new();
    for line in src.lines() {
        let Some(inner) = unwrap(line) else { continue };
        let Ok(toks) = tokenize(inner) else { continue };
        let parts = split_top(&toks);
        let Some(first) = parts.first() else { continue };
        let Some(k) = first.iter().position(|t| t.tok == Tok::Rel(Rel::Eq)) else { continue };
        if let Ok(Some((name, _))) = header(&first[..k]) {
            if !out.iter().any(|(n, _): &(String, String)| *n == name) {
                out.push((name, inner.to_string()));
            }
        }
    }
    DEFS.with(|d| *d.borrow_mut() = out);
}

fn defined(name: &str) -> Option<String> {
    DEFS.with(|d| d.borrow().iter().find(|(n, _)| n == name).map(|(_, s)| s.clone()))
}

/// 定義した関数を読む（変数の並びと真の組）
fn load_defined(name: &str) -> Result<BExpr, String> {
    let src = defined(name).ok_or_else(|| format!("{name} は定義されていません"))?;
    // 定義を使ったことを覚える（定義の行が変わったら、この行を計算し直す）
    crate::expand::note_used(name);
    let depth = DEPTH.with(|d| d.get());
    if depth > 8 {
        return e(format!("{name} の定義が循環しています"));
    }
    DEPTH.with(|d| d.set(depth + 1));
    let r = parse_line(&src);
    DEPTH.with(|d| d.set(depth));
    let line = r.map_err(|m| format!("{name} の定義: {m}"))?;
    if line.system {
        return e(format!("{name} の行は方程式なので、関数として使えません"));
    }
    Ok(BExpr::Defined { name: name.to_string(), vars: line.vars, on: line.on })
}

/// 式の中の名前のうち、ほかの ⚙ の行で定義した関数（`except` の変数でないもの）を [`BExpr::Defined`] にする
fn resolve(f: BExpr, except: &[String]) -> Result<BExpr, String> {
    Ok(match f {
        BExpr::Var(v) if !except.contains(&v) && defined(&v).is_some() => load_defined(&v)?,
        BExpr::Not(a) => BExpr::Not(Box::new(resolve(*a, except)?)),
        BExpr::Diff(x, a) => BExpr::Diff(x, Box::new(resolve(*a, except)?)),
        BExpr::Applied { name, on, args } => BExpr::Applied { name, on, args: args.into_iter().map(|g| resolve(g, except)).collect::<Result<_, _>>()? },
        BExpr::And(v) => BExpr::And(v.into_iter().map(|g| resolve(g, except)).collect::<Result<_, _>>()?),
        BExpr::Or(v) => BExpr::Or(v.into_iter().map(|g| resolve(g, except)).collect::<Result<_, _>>()?),
        BExpr::Xor(a, b) => BExpr::Xor(Box::new(resolve(*a, except)?), Box::new(resolve(*b, except)?)),
        BExpr::Xnor(a, b) => BExpr::Xnor(Box::new(resolve(*a, except)?), Box::new(resolve(*b, except)?)),
        BExpr::Implies(a, b) => BExpr::Implies(Box::new(resolve(*a, except)?), Box::new(resolve(*b, except)?)),
        other => other,
    })
}

/// 読んだ行
#[derive(Debug, Clone, PartialEq)]
pub struct CircuitLine {
    /// 左辺の関数の名前（`F`）
    pub name: Option<String>,
    /// 変数の順（先頭がいちばん上の桁）
    pub vars: Vec<String>,
    /// 真の組（最小項の番号。ドントケアは除く）
    pub on: Vec<u16>,
    /// ドントケアの組（`d(…)` と、条件を満たさない組）
    pub dc: Vec<u16>,
    /// 後ろに書いた条件の数（入力の制約）
    pub conditions: usize,
    /// 連立のブール方程式の行（`on` は全部の方程式を満たす組）
    pub system: bool,
    /// `minterms(論理式)`（文書 21 の RD12）: 式の最小項の番号を答える行
    pub of_formula: bool,
}

/// `@boolean(…)` の中身（包まれていなければ None）
pub fn unwrap(source: &str) -> Option<&str> {
    let s = source.trim();
    let inner = s.strip_prefix("@boolean(")?.strip_suffix(')')?;
    // 外側の括弧が 1 組であること（`@boolean(A)+(B)` を弾く）
    let mut depth = 0i32;
    for c in inner.chars() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            _ => {}
        }
    }
    (depth == 0).then_some(inner)
}

struct P {
    toks: Vec<Token>,
    i: usize,
}

fn e<T>(m: impl Into<String>) -> Result<T, String> {
    Err(m.into())
}

impl P {
    fn peek(&self) -> &Tok {
        &self.toks[self.i.min(self.toks.len() - 1)].tok
    }
    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        self.i += 1;
        t
    }
    fn sym(&self) -> Option<char> {
        match self.peek() {
            Tok::Sym(c) => Some(*c),
            _ => None,
        }
    }

    fn iff(&mut self) -> Result<BExpr, String> {
        let mut f = self.implication()?;
        while self.sym() == Some('⇔') {
            self.next();
            let g = self.implication()?;
            f = BExpr::Xnor(Box::new(f), Box::new(g));
        }
        Ok(f)
    }

    fn implication(&mut self) -> Result<BExpr, String> {
        let f = self.or()?;
        if self.sym() == Some('⇒') {
            self.next();
            return Ok(BExpr::Implies(Box::new(f), Box::new(self.implication()?)));
        }
        Ok(f)
    }

    fn or(&mut self) -> Result<BExpr, String> {
        let mut v = vec![self.xor()?];
        while *self.peek() == Tok::Plus || self.sym() == Some('∨') {
            self.next();
            v.push(self.xor()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap_or(BExpr::Const(false)) } else { BExpr::Or(v) })
    }

    fn xor(&mut self) -> Result<BExpr, String> {
        let mut f = self.and()?;
        loop {
            let c = match self.sym() {
                Some(c @ ('⊕' | '⊙')) => c,
                _ => return Ok(f),
            };
            self.next();
            let g = self.and()?;
            f = if c == '⊕' { BExpr::Xor(Box::new(f), Box::new(g)) } else { BExpr::Xnor(Box::new(f), Box::new(g)) };
        }
    }

    /// 次の字句が項の始まりか（並べた積）
    fn starts_atom(&self) -> bool {
        matches!(self.peek(), Tok::Var(_) | Tok::Num(_) | Tok::LParen | Tok::Func(Func::Conj) | Tok::Op(_) | Tok::Const(Constant::E | Constant::I))
            || matches!(self.sym(), Some('¬' | '⊤' | '⊥'))
    }

    fn and(&mut self) -> Result<BExpr, String> {
        let mut v = vec![self.unary()?];
        loop {
            if matches!(self.peek(), Tok::Star | Tok::Ast) || self.sym() == Some('∧') {
                self.next();
            } else if !self.starts_atom() {
                break;
            }
            v.push(self.unary()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap_or(BExpr::Const(true)) } else { BExpr::And(v) })
    }

    fn unary(&mut self) -> Result<BExpr, String> {
        if self.sym() == Some('¬') {
            self.next();
            return Ok(BExpr::Not(Box::new(self.unary()?)));
        }
        let mut f = self.atom()?;
        while *self.peek() == Tok::Prime {
            self.next();
            f = BExpr::Not(Box::new(f));
        }
        Ok(f)
    }

    fn expect(&mut self, t: Tok, what: &str) -> Result<(), String> {
        if *self.peek() == t {
            self.next();
            Ok(())
        } else {
            e(format!("{what} が要ります"))
        }
    }

    fn numbers(&mut self) -> Result<Vec<u16>, String> {
        self.expect(Tok::LParen, "(")?;
        let mut out = Vec::new();
        if *self.peek() == Tok::RParen {
            self.next();
            return Ok(out);
        }
        loop {
            match self.next() {
                Tok::Num(n) if n >= 0.0 && n.fract() == 0.0 && n < 65536.0 => out.push(n as u16),
                _ => return e("最小項・最大項の番号は 0 以上の整数で書いてください"),
            }
            match self.next() {
                Tok::Comma => {}
                Tok::RParen => break,
                _ => return e("番号はカンマで区切ってください"),
            }
        }
        out.sort_unstable();
        out.dedup();
        Ok(out)
    }

    /// 今の `(` の中の深さ 1 にカンマがあるか（`F(0, B, C)` は呼び出し、`F(A + B)` は積）
    fn has_arguments(&self) -> bool {
        let mut depth = 0i32;
        for t in &self.toks[self.i.min(self.toks.len() - 1)..] {
            match t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Comma if depth == 1 => return true,
                _ => {}
            }
            if depth == 0 {
                return false;
            }
        }
        false
    }

    /// ほかの ⚙ の行で定義した関数に、引数を入れたもの `F(0, B, C)`
    fn applied(&mut self, name: String) -> Result<BExpr, String> {
        let BExpr::Defined { vars, on, .. } = load_defined(&name)? else { return e(format!("{name} は関数ではありません")) };
        self.expect(Tok::LParen, "(")?;
        let mut args = vec![self.iff()?];
        while *self.peek() == Tok::Comma {
            self.next();
            args.push(self.iff()?);
        }
        self.expect(Tok::RParen, "閉じ括弧 )")?;
        if args.len() != vars.len() {
            return e(format!("{name} の引数は {} 個です（{} 個あります）", vars.len(), args.len()));
        }
        Ok(BExpr::Applied { name, on, args })
    }

    fn atom(&mut self) -> Result<BExpr, String> {
        match self.next() {
            // ブール微分の短い書き方 D_A F・D_A D_B (ABC)（文書 32 の BA1。∂/∂A と同じ）
            Tok::Var(d) if d == "D" && *self.peek() == Tok::Sub => {
                self.next();
                self.expect(Tok::LParen, "(")?;
                let Tok::Var(v) = self.next() else { return e("D の下付きには変数を 1 つ書いてください") };
                self.expect(Tok::RParen, "閉じ括弧 )")?;
                let f = self.unary()?;
                if let BExpr::Var(name) = &f {
                    if *name != v && defined(name).is_none() {
                        return e("ブール微分の中身は、定義した関数の名前か、括弧に入れた式で書いてください（D_A (AB+C)）");
                    }
                }
                Ok(BExpr::Diff(v, Box::new(f)))
            }
            // latex.ts は D_A を 1 つの名前 {D_A} にする
            Tok::Var(d) if d.starts_with("D_") && defined(&d).is_none() => {
                let v = d[2..].to_string();
                let f = self.unary()?;
                if let BExpr::Var(name) = &f {
                    if *name != v && defined(name).is_none() {
                        return e("ブール微分の中身は、定義した関数の名前か、括弧に入れた式で書いてください（D_A (AB+C)）");
                    }
                }
                Ok(BExpr::Diff(v, Box::new(f)))
            }
            Tok::Var(v) if *self.peek() == Tok::LParen && self.has_arguments() && defined(&v).is_some() => self.applied(v),
            Tok::Var(v) => Ok(BExpr::Var(v)),
            Tok::Const(Constant::E) => Ok(BExpr::Var("e".into())),
            Tok::Const(Constant::I) => Ok(BExpr::Var("i".into())),
            Tok::Num(n) if n == 0.0 => Ok(BExpr::Const(false)),
            Tok::Num(n) if n == 1.0 => Ok(BExpr::Const(true)),
            Tok::Num(_) => e("論理回路の記法の数は 0 と 1 だけです"),
            Tok::Sym('⊤') => Ok(BExpr::Const(true)),
            Tok::Sym('⊥') => Ok(BExpr::Const(false)),
            Tok::LParen => {
                let f = self.iff()?;
                self.expect(Tok::RParen, "閉じ括弧 )")?;
                Ok(f)
            }
            Tok::Func(Func::Conj) => {
                self.expect(Tok::LParen, "(")?;
                let f = self.iff()?;
                self.expect(Tok::RParen, "閉じ括弧 )")?;
                Ok(BExpr::Not(Box::new(f)))
            }
            Tok::Op(name) => match name.as_str() {
                "minterms" => Ok(BExpr::Terms { max: false, list: self.numbers()? }),
                "maxterms" => Ok(BExpr::Terms { max: true, list: self.numbers()? }),
                "dontcare" => Ok(BExpr::DontCare(self.numbers()?)),
                // ブール微分 ∂/∂A（LaTeX の \frac{\partial}{\partial A}(…)。BL3）。中身は直後の項（括弧で囲む）
                "diff" => {
                    self.expect(Tok::LParen, "(")?;
                    let v = match self.next() {
                        Tok::Var(v) => v,
                        _ => return e("∂ の下には変数を 1 つ書いてください"),
                    };
                    self.expect(Tok::RParen, "閉じ括弧 )")?;
                    let f = self.unary()?;
                    if let BExpr::Var(name) = &f {
                        if *name != v && defined(name).is_none() {
                            return e("ブール微分の中身は、定義した関数の名前か、括弧に入れた式で書いてください（∂/∂A (AB+C)）");
                        }
                    }
                    Ok(BExpr::Diff(v, Box::new(f)))
                }
                _ => e(format!("論理回路の記法では @{name} は使えません")),
            },
            Tok::Eof => e("式が途中で終わっています"),
            _ => e("論理回路の記法では使えない記号があります（使えるのは +・積・上線・'・⊕・⊙・0・1・括弧）"),
        }
    }
}

fn collect_vars(f: &BExpr, out: &mut Vec<String>) {
    match f {
        BExpr::Var(v) => {
            if !out.contains(v) {
                out.push(v.clone());
            }
        }
        BExpr::Not(a) => collect_vars(a, out),
        BExpr::Diff(x, a) => {
            if !out.contains(x) {
                out.push(x.clone());
            }
            collect_vars(a, out);
        }
        BExpr::And(v) | BExpr::Or(v) | BExpr::Applied { args: v, .. } => v.iter().for_each(|g| collect_vars(g, out)),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => {
            collect_vars(a, out);
            collect_vars(b, out);
        }
        BExpr::Defined { vars, .. } => {
            for v in vars {
                if !out.contains(v) {
                    out.push(v.clone());
                }
            }
        }
        BExpr::Const(_) | BExpr::Terms { .. } | BExpr::DontCare(_) => {}
    }
}

/// 式の中の最小項・最大項・ドントケアの番号の最大
fn max_term(f: &BExpr, top: &mut u16) {
    match f {
        BExpr::Terms { list, .. } | BExpr::DontCare(list) => *top = (*top).max(list.iter().copied().max().unwrap_or(0)),
        BExpr::Not(a) | BExpr::Diff(_, a) => max_term(a, top),
        BExpr::And(v) | BExpr::Or(v) | BExpr::Applied { args: v, .. } => v.iter().for_each(|g| max_term(g, top)),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => {
            max_term(a, top);
            max_term(b, top);
        }
        BExpr::Const(_) | BExpr::Var(_) | BExpr::Defined { .. } => {}
    }
}

fn uses_terms(f: &BExpr) -> bool {
    match f {
        BExpr::Terms { .. } | BExpr::DontCare(_) => true,
        BExpr::Not(a) | BExpr::Diff(_, a) => uses_terms(a),
        BExpr::And(v) | BExpr::Or(v) | BExpr::Applied { args: v, .. } => v.iter().any(uses_terms),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => uses_terms(a) || uses_terms(b),
        BExpr::Const(_) | BExpr::Var(_) | BExpr::Defined { .. } => false,
    }
}

/// 組 m（ビット 2^(n−1−k) が変数 k）での値
fn eval(f: &BExpr, vars: &[String], m: u16) -> Result<bool, String> {
    let n = vars.len();
    Ok(match f {
        BExpr::Const(b) => *b,
        BExpr::Var(v) => {
            let k = vars.iter().position(|w| w == v).ok_or_else(|| format!("変数 {v} が左辺の変数の並びにありません"))?;
            m & bit(n, k) != 0
        }
        BExpr::Not(a) => !eval(a, vars, m)?,
        BExpr::And(v) => {
            let mut r = true;
            for g in v {
                r &= eval(g, vars, m)?;
            }
            r
        }
        BExpr::Or(v) => {
            let mut r = false;
            for g in v {
                r |= eval(g, vars, m)?;
            }
            r
        }
        BExpr::Xor(a, b) => eval(a, vars, m)? != eval(b, vars, m)?,
        BExpr::Xnor(a, b) => eval(a, vars, m)? == eval(b, vars, m)?,
        BExpr::Implies(a, b) => !eval(a, vars, m)? || eval(b, vars, m)?,
        BExpr::Terms { max, list } => list.binary_search(&m).is_ok() != *max,
        BExpr::Defined { name, vars: dv, on } => {
            let dn = dv.len();
            let mut idx = 0u16;
            for (j, v) in dv.iter().enumerate() {
                let k = vars.iter().position(|w| w == v).ok_or_else(|| format!("{name} の変数 {v} が左辺の変数の並びにありません"))?;
                if m & bit(n, k) != 0 {
                    idx |= bit(dn, j);
                }
            }
            on.binary_search(&idx).is_ok()
        }
        BExpr::Applied { on, args, .. } => {
            let mut idx = 0u16;
            for (j, a) in args.iter().enumerate() {
                if eval(a, vars, m)? {
                    idx |= bit(args.len(), j);
                }
            }
            on.binary_search(&idx).is_ok()
        }
        BExpr::Diff(x, a) => {
            let k = vars.iter().position(|w| w == x).ok_or_else(|| format!("変数 {x} が左辺の変数の並びにありません"))?;
            eval(a, vars, m | bit(n, k))? != eval(a, vars, m & !bit(n, k))?
        }
        BExpr::DontCare(_) => return e("ドントケア d(…) は、いちばん外の和（積和の形）か積（和積の形）の項にだけ書けます"),
    })
}

/// 字句の並びを、括弧の外のカンマで分ける（それぞれ最後に Eof を付ける）
fn split_top(toks: &[Token]) -> Vec<Vec<Token>> {
    let eof = toks.last().cloned().unwrap_or(Token { tok: Tok::Eof, pos: 0 });
    let mut parts = vec![Vec::new()];
    let mut depth = 0i32;
    for t in toks {
        match t.tok {
            Tok::Eof => break,
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Comma if depth == 0 => {
                parts.push(Vec::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = parts.last_mut() {
            last.push(t.clone());
        }
    }
    for p in &mut parts {
        p.push(eof.clone());
    }
    parts
}

/// 式を 1 つ読む（字句の並びの最後は Eof）
fn parse_expr(toks: Vec<Token>) -> Result<BExpr, String> {
    if toks.iter().any(|t| matches!(t.tok, Tok::Rel(_))) {
        return e("論理回路の記法では不等号は使えません");
    }
    let mut p = P { toks, i: 0 };
    if *p.peek() == Tok::Eof {
        return e("式が空です");
    }
    let f = p.iff()?;
    if *p.peek() != Tok::Eof {
        return e(if *p.peek() == Tok::RParen {
            "閉じ括弧 ) が多すぎます"
        } else {
            "論理回路の記法では使えない記号があります（使えるのは +・積・上線・'・⊕・⊙・0・1・括弧）"
        });
    }
    Ok(f)
}

/// 条件・方程式 `式 = 式`（`=` が無ければ `式 = 1`）を、成り立つとき真の式にする
fn parse_condition(toks: Vec<Token>) -> Result<BExpr, String> {
    let eqs: Vec<usize> = toks.iter().enumerate().filter(|(_, t)| t.tok == Tok::Rel(Rel::Eq)).map(|(k, _)| k).collect();
    match eqs.as_slice() {
        [] => parse_expr(toks),
        [k] => {
            let eof = toks.last().cloned().unwrap_or(Token { tok: Tok::Eof, pos: 0 });
            let mut lhs = toks[..*k].to_vec();
            lhs.push(eof);
            let l = parse_expr(lhs)?;
            let r = parse_expr(toks[k + 1..].to_vec())?;
            Ok(BExpr::Xnor(Box::new(l), Box::new(r)))
        }
        _ => e("1 つの条件に = は 1 つだけ書いてください"),
    }
}

/// 左辺 `F`・`F(A, B, C)` なら (名前, 変数の並び)。左辺の形でなければ None
fn header(lhs: &[Token]) -> Result<Option<(String, Option<Vec<String>>)>, String> {
    let name = match lhs.first().map(|t| &t.tok) {
        Some(Tok::Var(v)) => v.clone(),
        _ => return Ok(None),
    };
    if lhs.len() == 1 {
        return Ok(Some((name, None)));
    }
    if lhs[1].tok != Tok::LParen || lhs.last().map(|t| &t.tok) != Some(&Tok::RParen) {
        return Ok(None);
    }
    let inner = &lhs[2..lhs.len() - 1];
    // 変数とカンマだけでなければ、式（`A(B+C) = 1` のような方程式）
    if !inner.iter().enumerate().all(|(j, t)| matches!((&t.tok, j % 2), (Tok::Var(_), 0) | (Tok::Comma, 1))) {
        return Ok(None);
    }
    let mut vars = Vec::new();
    for t in inner {
        if let Tok::Var(v) = &t.tok {
            if vars.contains(v) {
                return e("左辺の変数は F(A, B, C) のようにカンマで区切り、同じ名前を 2 回書かないでください");
            }
            vars.push(v.clone());
        }
    }
    if vars.is_empty() {
        return e("左辺の括弧の中に変数を書いてください");
    }
    Ok(Some((name, Some(vars))))
}

/// 回路の記法の行を読む（中身。`@boolean(…)` は外してある）。
/// - `F(A,B,C) = 式, 条件, …`: 条件（`x + \overline{y} = 1` など）を満たさない入力の組はドントケア（入力の制約・禁止入力）
/// - `式 = 式, 式 = 式, …`（左辺が関数の名前でない）: 連立のブール方程式。全部を満たす組が真の関数（`system`）
pub fn parse_line(inner: &str) -> Result<CircuitLine, String> {
    let toks = tokenize(inner).map_err(|x| x.message)?;
    // `minterms(論理式)`: 括弧の中が番号の並びでなく式なら、その式の最小項の番号を答える（RD12。変数の順は名前の順）
    if let Some(body) = minterms_of_formula(&toks) {
        let mut line = parse_line_toks(body)?;
        line.of_formula = true;
        return Ok(line);
    }
    parse_line_toks(toks)
}

/// 行全体が `@minterms( … )` で、中が番号とカンマだけでない（式である）なら、中の字句の並び（最後に Eof）
fn minterms_of_formula(toks: &[Token]) -> Option<Vec<Token>> {
    let n = toks.len();
    if n < 4 || toks[0].tok != Tok::Op("minterms".into()) || toks[1].tok != Tok::LParen || toks[n - 2].tok != Tok::RParen || toks[n - 1].tok != Tok::Eof {
        return None;
    }
    // 最初の ( が最後の ) と対になっていること
    let mut depth = 0i32;
    for (k, t) in toks[1..n - 1].iter().enumerate() {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 && k + 1 != n - 2 {
                    return None;
                }
            }
            _ => {}
        }
    }
    let inner = &toks[2..n - 2];
    if inner.iter().all(|t| matches!(t.tok, Tok::Num(_) | Tok::Comma)) {
        return None;
    }
    let mut body = inner.to_vec();
    body.push(toks[n - 1].clone());
    Some(body)
}

fn parse_line_toks(toks: Vec<Token>) -> Result<CircuitLine, String> {
    let mut parts = split_top(&toks).into_iter();
    let first = parts.next().unwrap_or_default();
    let rest: Vec<Vec<Token>> = parts.collect();
    let eq = first.iter().position(|t| t.tok == Tok::Rel(Rel::Eq));
    if first.iter().filter(|t| t.tok == Tok::Rel(Rel::Eq)).count() > 1 {
        return e("= は 1 つだけ書いてください（条件はカンマで区切って後ろに書きます）");
    }
    // 左辺が関数の名前か（`F = 1` のように右辺が定数だけなら、名前ではなく方程式とみなす）
    let head = match eq {
        Some(k) => {
            let rhs_const = matches!(first[k + 1..].iter().map(|t| &t.tok).collect::<Vec<_>>().as_slice(), [Tok::Num(_), Tok::Eof]);
            match header(&first[..k])? {
                Some((n, v)) if !(v.is_none() && rhs_const) => Some((n, v, k)),
                _ => None,
            }
        }
        None => None,
    };
    let system = eq.is_some() && head.is_none();
    let (name, header_vars, mut f) = match head {
        Some((n, v, k)) => (Some(n), v, parse_expr(first[k + 1..].to_vec())?),
        None if system => (None, None, parse_condition(first)?),
        None => (None, None, parse_expr(first)?),
    };
    // 後ろの条件
    let mut conditions = Vec::new();
    for part in rest {
        conditions.push(parse_condition(part)?);
    }
    // ほかの ⚙ の行で定義した関数の名前を、その関数にする（左辺の変数と自分の名前は除く）
    let mut except = header_vars.clone().unwrap_or_default();
    if let Some(n) = &name {
        except.push(n.clone());
    }
    f = resolve(f, &except)?;
    conditions = conditions.into_iter().map(|c| resolve(c, &except)).collect::<Result<_, _>>()?;
    if system {
        // 連立: 全部の方程式の「かつ」
        let mut all = vec![f];
        all.append(&mut conditions);
        f = if all.len() == 1 { all.pop().unwrap_or(BExpr::Const(true)) } else { BExpr::And(all) };
    }
    let header = header_vars;
    // ドントケアを、いちばん外の和・積から取り出す
    let mut dc = Vec::new();
    let mut take = |v: &mut Vec<BExpr>| {
        v.retain(|g| match g {
            BExpr::DontCare(list) => {
                dc.extend_from_slice(list);
                false
            }
            _ => true,
        })
    };
    match &mut f {
        BExpr::Or(v) | BExpr::And(v) => take(v),
        _ => {}
    }
    let f = match f {
        BExpr::Or(mut v) if v.len() == 1 => v.pop().unwrap_or(BExpr::Const(false)),
        BExpr::And(mut v) if v.len() == 1 => v.pop().unwrap_or(BExpr::Const(true)),
        BExpr::Or(v) if v.is_empty() => return e("ドントケアのほかに式を書いてください"),
        BExpr::And(v) if v.is_empty() => return e("ドントケアのほかに式を書いてください"),
        other => other,
    };
    let vars = match header {
        Some(h) => h,
        None => {
            let mut v = Vec::new();
            collect_vars(&f, &mut v);
            conditions.iter().for_each(|c| collect_vars(c, &mut v));
            v.sort();
            if uses_terms(&f) || !dc.is_empty() {
                // 変数の名前が無く番号だけの行（`\sum m(0, 1, 2)`）は、番号が入る最小の桁数の変数 A, B, C, … と読む（RD12）
                if !v.is_empty() {
                    return e("最小項・最大項の番号を使うときは、F(A, B, C) = の形で変数の順を書いてください");
                }
                let mut top = dc.iter().copied().max().unwrap_or(0);
                max_term(&f, &mut top);
                let bits = (16 - top.leading_zeros() as usize).max(1);
                if bits > MAX_VARS {
                    return e(format!("変数が {MAX_VARS} 個を超える論理式は扱いません（番号 {top} は {bits} 個の変数が要ります）"));
                }
                v = (0..bits).map(|k| ((b'A' + k as u8) as char).to_string()).collect();
            }
            v
        }
    };
    let n = vars.len();
    if n == 0 {
        return e("変数がありません");
    }
    if n > MAX_VARS {
        return e(format!("変数が {MAX_VARS} 個を超える論理式は扱いません（{n} 個）"));
    }
    let size = 1u32 << n;
    if let Some(&bad) = dc.iter().find(|&&m| u32::from(m) >= size) {
        return e(format!("番号 {bad} は変数 {n} 個の範囲（0〜{}）の外です", size - 1));
    }
    check_ranges(&f, size)?;
    // 条件を満たさない入力の組は起こらないので、ドントケア
    for m in 0..size as u16 {
        for c in &conditions {
            check_ranges(c, size)?;
            if !eval(c, &vars, m)? {
                dc.push(m);
                break;
            }
        }
    }
    dc.sort_unstable();
    dc.dedup();
    let mut on = Vec::new();
    for m in 0..size as u16 {
        if eval(&f, &vars, m)? && dc.binary_search(&m).is_err() {
            on.push(m);
        }
    }
    Ok(CircuitLine { name, vars, on, dc, conditions: if system { 0 } else { conditions.len() }, system, of_formula: false })
}

fn check_ranges(f: &BExpr, size: u32) -> Result<(), String> {
    match f {
        BExpr::Terms { list, .. } | BExpr::DontCare(list) => match list.iter().find(|&&m| u32::from(m) >= size) {
            Some(bad) => e(format!("番号 {bad} は変数の範囲（0〜{}）の外です", size - 1)),
            None => Ok(()),
        },
        BExpr::Not(a) | BExpr::Diff(_, a) => check_ranges(a, size),
        BExpr::And(v) | BExpr::Or(v) | BExpr::Applied { args: v, .. } => v.iter().try_for_each(|g| check_ranges(g, size)),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => {
            check_ranges(a, size)?;
            check_ranges(b, size)
        }
        BExpr::Const(_) | BExpr::Var(_) | BExpr::Defined { .. } => Ok(()),
    }
}

/// 回路の記法の最小積和形の (LaTeX, エンジンの文字列)。積は並べる（$A\overline{B}$。名前が 2 文字以上なら $\cdot$）、和は $+$、定数は 0・1
pub fn sop_texts(d: &Dnf, vars: &[String]) -> (String, String) {
    let n = d.n;
    if d.terms.is_empty() {
        return ("0".into(), "0".into());
    }
    let long = super::boolean::needs_dot(vars);
    let mut tex = Vec::new();
    let mut eng = Vec::new();
    for t in &d.terms {
        let ks: Vec<usize> = (0..n).filter(|&k| t.mask & bit(n, k) == 0).collect();
        if ks.is_empty() {
            return ("1".into(), "1".into());
        }
        let mut tt = String::new();
        let mut prev_neg = false;
        for (j, &k) in ks.iter().enumerate() {
            let pos = t.bits & bit(n, k) != 0;
            if j > 0 {
                if long {
                    tt.push_str("\\cdot ");
                } else if prev_neg && !pos {
                    tt.push_str("\\,");
                }
            }
            if pos {
                tt.push_str(&name_latex(&vars[k]));
            } else {
                tt.push_str(&format!("\\overline{{{}}}", name_latex(&vars[k])));
            }
            prev_neg = !pos;
        }
        tex.push(tt);
        eng.push(ks.iter().map(|&k| if t.bits & bit(n, k) != 0 { vars[k].clone() } else { format!("conj({})", vars[k]) }).collect::<Vec<_>>().join("*"));
    }
    (tex.join("+"), eng.join("+"))
}

/// 厳密値の道の入口: `@boolean(…)` の行なら、回路の記法の最小積和形と 0・1 の真理値表
pub fn report(source: &str, _params: &Params, work: u64) -> Option<Report> {
    let inner = unwrap(source)?;
    if let Some(outputs) = multi_outputs(inner) {
        return Some(multi_report(&outputs, work));
    }
    let line = match parse_line(inner) {
        Ok(l) => l,
        Err(m) => return Some(Report::new(Outcome::NotFound(m))),
    };
    let n = line.vars.len();
    let Some(dnf) = minimize_with_dc(n, &line.on, &line.dc, work.saturating_mul(20)) else {
        return Some(Report::new(Outcome::NotFound("時間切れ".into())));
    };
    // 照らし合わせ: ドントケアでない組で、答えの値が元と同じ
    let size = 1usize << n;
    let mut values = Vec::with_capacity(size);
    let mut dcs = Vec::with_capacity(size);
    for m in 0..size as u16 {
        let is_dc = line.dc.binary_search(&m).is_ok();
        let want = line.on.binary_search(&m).is_ok();
        if !is_dc && dnf.value(m) != want {
            return Some(Report::new(Outcome::Rejected("簡単にした式の真理値表が元の式と合いません".into())));
        }
        values.push(want);
        dcs.push(is_dc);
    }
    let (latex, engine) = sop_texts(&dnf, &line.vars);
    let mut rep = Report::new(Outcome::Found(super::term::Term::Sym(engine.clone())));
    // 左辺の名前があれば「F = …」（前に「=」を付けない）。連立の方程式は解の組（8 組まで。多ければ解の条件と組の数）
    match &line.name {
        _ if line.system => {
            rep.equation = true;
            let names: Vec<String> = line.vars.iter().map(|v| name_latex(v)).collect();
            let tuple = |m: u16| (0..n).map(|k| if m & bit(n, k) != 0 { "1" } else { "0" }).collect::<Vec<_>>().join(",");
            rep.latex = match line.on.len() {
                0 => "\\text{解はありません}".into(),
                c if c <= 8 => format!(
                    "\\left({}\\right)={}",
                    names.join(","),
                    line.on.iter().map(|&m| format!("\\left({}\\right)", tuple(m))).collect::<Vec<_>>().join(",\\ ")
                ),
                c => format!("{latex}=1\\ \\text{{（{c} 組）}}"),
            };
        }
        _ if line.of_formula => {
            let list = line.on.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
            rep.latex = format!("\\sum m\\left({list}\\right) = {latex}");
            rep.equation = true;
        }
        Some(name) => {
            rep.latex = format!("{} = {latex}", name_latex(name));
            rep.equation = true;
        }
        None => rep.latex = latex,
    }
    rep.engine = engine;
    rep.rules = vec!["Quine–McCluskey"];
    let any_dc = dcs.iter().any(|&b| b);
    let truth = Truth { vars: line.vars.iter().map(|v| name_latex(v)).collect(), values, circuit: true, dc: if any_dc { dcs } else { Vec::new() } };
    rep.logic = Some(super::logic_json::encode(line.name.as_deref(), &truth, &line.vars, &line.on, &line.dc, work.saturating_mul(20)));
    rep.truth = Some(truth);
    Some(rep)
}

/// 描く道の説明（図形は無い）。読めなければ誤り
/// 描く道の説明と、定義の名前（左辺のある行。ほかの行から使える。BL6）
pub fn kind_label(inner: &str) -> Result<(String, Option<String>), String> {
    if let Some(outputs) = multi_outputs(inner) {
        return Ok((format!("多出力の論理回路（{}）", outputs.join(", ")), None));
    }
    let line = parse_line(inner)?;
    let name = if line.system { None } else { line.name.clone() };
    if line.of_formula {
        let list = line.on.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
        return Ok((format!("最小項の番号 Σm({list})（変数 {}）", line.vars.join(", ")), None));
    }
    Ok((format!("論理式（変数 {}）", line.vars.join(", ")), name))
}

/// 名前の組の行 `(S, C)`（全部が定義した関数）なら、その名前（BL6 の多出力）
pub fn multi_outputs(inner: &str) -> Option<Vec<String>> {
    let toks = tokenize(inner).ok()?;
    let body: Vec<&Tok> = toks.iter().map(|t| &t.tok).collect();
    if body.first() != Some(&&Tok::LParen) || body.len() < 6 || body[body.len() - 2] != &Tok::RParen || body[body.len() - 1] != &Tok::Eof {
        return None;
    }
    let mut names = Vec::new();
    for (j, t) in body[1..body.len() - 2].iter().enumerate() {
        match (t, j % 2) {
            (Tok::Var(v), 0) if defined(v).is_some() && !names.contains(v) => names.push(v.clone()),
            (Tok::Comma, 1) => {}
            _ => return None,
        }
    }
    (names.len() >= 2).then_some(names)
}

/// 多出力の行 `(S, C)`（BL6）: 出力ごとの最小積和形。変数は最初の出力の変数の順に、ほかの出力の変数を足した並び。
/// 「詳しく」の欄には、出力ごとの項（回路図で同じ積項を 1 つのゲートにまとめる）を JSON で渡す
fn multi_report(outputs: &[String], work: u64) -> Report {
    use super::logic_json::json_str;
    let mut funcs = Vec::new();
    for o in outputs {
        match load_defined(o) {
            Ok(f) => funcs.push((o.clone(), f)),
            Err(m) => return Report::new(Outcome::NotFound(m)),
        }
    }
    let mut vars: Vec<String> = Vec::new();
    for (_, f) in &funcs {
        collect_vars(f, &mut vars);
    }
    let n = vars.len();
    if n > MAX_VARS {
        return Report::new(Outcome::NotFound(format!("変数が {MAX_VARS} 個を超える論理式は扱いません（{n} 個）")));
    }
    let mut parts = Vec::new();
    let mut texts = Vec::new();
    for (name, f) in &funcs {
        let mut on = Vec::new();
        for m in 0..(1u32 << n) as u16 {
            match eval(f, &vars, m) {
                Ok(true) => on.push(m),
                Ok(false) => {}
                Err(x) => return Report::new(Outcome::NotFound(x)),
            }
        }
        let Some(d) = minimize_with_dc(n, &on, &[], work.saturating_mul(20)) else {
            return Report::new(Outcome::NotFound("時間切れ".into()));
        };
        // 照らし合わせ: 答えが全部の組で元と同じ
        if (0..(1u32 << n) as u16).any(|m| d.value(m) != on.binary_search(&m).is_ok()) {
            return Report::new(Outcome::Rejected("簡単にした式の真理値表が元の式と合いません".into()));
        }
        let (circuit, _) = sop_texts(&d, &vars);
        let logic = super::bool_forms::render(&super::bool_forms::sop(&d), &vars, super::bool_forms::Notation::Logic).0;
        texts.push(format!("{} = {circuit}", name_latex(name)));
        parts.push(format!(
            "{{\"name\":{},\"raw\":{},\"groups\":[{}],\"logic\":{},\"circuit\":{}}}",
            json_str(&name_latex(name)),
            json_str(name),
            d.terms.iter().map(|t| format!("[{},{}]", t.bits, t.mask)).collect::<Vec<_>>().join(","),
            json_str(&logic),
            json_str(&circuit)
        ));
    }
    let mut rep = Report::new(Outcome::Found(super::term::Term::Sym(String::new())));
    rep.latex = texts.join(",\\ ");
    rep.equation = true;
    rep.rules = vec!["Quine–McCluskey"];
    rep.logic = Some(format!(
        "{{\"multi\":true,\"vars\":[{}],\"outputs\":[{}]}}",
        vars.iter().map(|v| json_str(&name_latex(v))).collect::<Vec<_>>().join(","),
        parts.join(",")
    ));
    rep
}
