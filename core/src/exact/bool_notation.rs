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
    /// ドントケアの組
    pub dc: Vec<u16>,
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
            if *self.peek() == Tok::Star || self.sym() == Some('∧') {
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

    fn atom(&mut self) -> Result<BExpr, String> {
        match self.next() {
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
                        if *name != v {
                            return e("定義した関数のブール微分はまだ使えません。式を括弧に入れて書いてください（∂/∂A (AB+C)）");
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
        BExpr::And(v) | BExpr::Or(v) => v.iter().for_each(|g| collect_vars(g, out)),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => {
            collect_vars(a, out);
            collect_vars(b, out);
        }
        BExpr::Const(_) | BExpr::Terms { .. } | BExpr::DontCare(_) => {}
    }
}

fn uses_terms(f: &BExpr) -> bool {
    match f {
        BExpr::Terms { .. } | BExpr::DontCare(_) => true,
        BExpr::Not(a) | BExpr::Diff(_, a) => uses_terms(a),
        BExpr::And(v) | BExpr::Or(v) => v.iter().any(uses_terms),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => uses_terms(a) || uses_terms(b),
        BExpr::Const(_) | BExpr::Var(_) => false,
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
        BExpr::Diff(x, a) => {
            let k = vars.iter().position(|w| w == x).ok_or_else(|| format!("変数 {x} が左辺の変数の並びにありません"))?;
            eval(a, vars, m | bit(n, k))? != eval(a, vars, m & !bit(n, k))?
        }
        BExpr::DontCare(_) => return e("ドントケア d(…) は、いちばん外の和（積和の形）か積（和積の形）の項にだけ書けます"),
    })
}

/// 回路の記法の行を読む（中身。`@boolean(…)` は外してある）
pub fn parse_line(inner: &str) -> Result<CircuitLine, String> {
    let toks = tokenize(inner).map_err(|x| x.message)?;
    // 左辺 `F(A, B, C) =`・`F =`
    let eq = toks.iter().position(|t| t.tok == Tok::Rel(Rel::Eq));
    let (name, header, body) = match eq {
        Some(k) => {
            let lhs = &toks[..k];
            let name = match lhs.first().map(|t| &t.tok) {
                Some(Tok::Var(v)) => v.clone(),
                _ => return e("左辺は F や F(A, B, C) の形で書いてください"),
            };
            let mut vars = Vec::new();
            if lhs.len() > 1 {
                if lhs[1].tok != Tok::LParen || lhs.last().map(|t| &t.tok) != Some(&Tok::RParen) {
                    return e("左辺は F や F(A, B, C) の形で書いてください");
                }
                for (j, t) in lhs[2..lhs.len() - 1].iter().enumerate() {
                    match (&t.tok, j % 2) {
                        (Tok::Var(v), 0) if !vars.contains(v) => vars.push(v.clone()),
                        (Tok::Comma, 1) => {}
                        _ => return e("左辺の変数は F(A, B, C) のようにカンマで区切り、同じ名前を 2 回書かないでください"),
                    }
                }
                if vars.is_empty() {
                    return e("左辺の括弧の中に変数を書いてください");
                }
            }
            let body: Vec<Token> = toks[k + 1..].to_vec();
            if body.iter().any(|t| t.tok == Tok::Rel(Rel::Eq)) {
                return e("= は 1 つだけ書いてください");
            }
            (Some(name), (!vars.is_empty()).then_some(vars), body)
        }
        None => (None, None, toks),
    };
    if body.iter().any(|t| matches!(t.tok, Tok::Rel(_))) {
        return e("論理回路の記法では不等号は使えません");
    }
    let mut p = P { toks: body, i: 0 };
    if *p.peek() == Tok::Eof {
        return e("式が空です");
    }
    let mut f = p.iff()?;
    if *p.peek() != Tok::Eof {
        return e(if *p.peek() == Tok::RParen {
            "閉じ括弧 ) が多すぎます"
        } else {
            "論理回路の記法では使えない記号があります（使えるのは +・積・上線・'・⊕・⊙・0・1・括弧）"
        });
    }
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
            if uses_terms(&f) || !dc.is_empty() {
                return e("最小項・最大項の番号を使うときは、F(A, B, C) = の形で変数の順を書いてください");
            }
            let mut v = Vec::new();
            collect_vars(&f, &mut v);
            v.sort();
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
    dc.sort_unstable();
    dc.dedup();
    let mut on = Vec::new();
    for m in 0..size as u16 {
        if eval(&f, &vars, m)? && dc.binary_search(&m).is_err() {
            on.push(m);
        }
    }
    Ok(CircuitLine { name, vars, on, dc })
}

fn check_ranges(f: &BExpr, size: u32) -> Result<(), String> {
    match f {
        BExpr::Terms { list, .. } | BExpr::DontCare(list) => match list.iter().find(|&&m| u32::from(m) >= size) {
            Some(bad) => e(format!("番号 {bad} は変数の範囲（0〜{}）の外です", size - 1)),
            None => Ok(()),
        },
        BExpr::Not(a) | BExpr::Diff(_, a) => check_ranges(a, size),
        BExpr::And(v) | BExpr::Or(v) => v.iter().try_for_each(|g| check_ranges(g, size)),
        BExpr::Xor(a, b) | BExpr::Xnor(a, b) | BExpr::Implies(a, b) => {
            check_ranges(a, size)?;
            check_ranges(b, size)
        }
        BExpr::Const(_) | BExpr::Var(_) => Ok(()),
    }
}

/// 回路の記法の最小積和形の (LaTeX, エンジンの文字列)。積は並べる（$A\overline{B}$。名前が 2 文字以上なら $\cdot$）、和は $+$、定数は 0・1
pub fn sop_texts(d: &Dnf, vars: &[String]) -> (String, String) {
    let n = d.n;
    if d.terms.is_empty() {
        return ("0".into(), "0".into());
    }
    let long = vars.iter().any(|v| v.chars().count() > 1);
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
    // 左辺の名前があれば「F = …」（前に「=」を付けない）
    match &line.name {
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
pub fn kind_label(inner: &str) -> Result<String, String> {
    let line = parse_line(inner)?;
    Ok(format!("論理式（変数 {}）", line.vars.join(", ")))
}
