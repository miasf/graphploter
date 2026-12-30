//! 分割・リーマン和・測度の書き方（文書 28 の RL0）を、機能の命令（[`crate::views::has`] の `Expr::Op`・`Expr::Binder`）にする。
//!
//! 届く文と節の対応は docs/plan-integration-theory.md の記録「RL0」の表。どれも、**今までの式の読みを変えない**ように、
//! 分割・測度を決めた行があるとき（名前の並びの印 [`PARTITION`]・[`NODE`]・[`MEASURE`]。[`crate::views::Claim::marks`]）か、
//! 今まではどう書いても誤りだった形のときだけ読む。同じ名前の関数の定義があれば、ここへ来る前に呼び出しになる
//!
//! 集合の引数は `Expr::Cond(Formula::Set(集合))`（`@supof` と同じ）。省いた引数は `Expr::Text("")`

use super::*;

/// 名前の並びに足す印: 分割の名前 `Delta%partition`・分割の点の文字 `x%node`・測度の名前 `mu%measure`（`%` は名前に使えないので、ほかの名前とぶつからない）
pub const PARTITION: &str = "%partition";
pub const NODE: &str = "%node";
pub const MEASURE: &str = "%measure";
/// 集合の文字の印（集合の関数の行 $\nu(A)=\lambda(A)^2$ の A。文書 41 の CG8）
pub(crate) const LETTER: &str = "%setletter";

/// 決めていなくても、集合の書き方の括弧が続けば測度と読む名前（`count` は数える測度 `\#`）
pub(crate) const MEASURE_NAMES: [&str; 5] = ["mu", "nu", "lambda", "m", "count"];

/// 集合を引数に取る命令: 名前, 集合の引数の番号（0 から）
const SET_ARGUMENTS: &[(&str, usize)] = &[
    ("restrict", 1),
    ("lpnormon", 2),
    ("esssup", 1),
    ("essinf", 1),
    ("length", 0),
    ("area", 0),
    ("volume", 0),
    ("outercontent", 0),
    ("innercontent", 0),
];

fn set_value(set: SetE) -> Expr {
    Expr::Cond(Box::new(Formula::Set(set)))
}

/// 変動の文字: 全変動 V・正の変動 P・負の変動 N
fn variation_kind(letter: &str) -> Option<&'static str> {
    match letter {
        "V" => Some("variation"),
        "P" => Some("posvar"),
        "N" => Some("negvar"),
        _ => None,
    }
}

fn op(name: &str, args: Vec<Expr>) -> Expr {
    Expr::Op { op: name.into(), args }
}

impl Parser<'_> {
    pub(super) fn at(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    fn marked(&self, name: &str, mark: &str) -> bool {
        self.names.iter().any(|n| n.strip_suffix(mark) == Some(name))
    }

    /// 位置 k の `(` に合う閉じ括弧の位置
    pub(super) fn close_of(&self, k: usize) -> Option<usize> {
        let mut depth = 0i32;
        for (j, t) in self.toks.iter().enumerate().skip(k) {
            match &t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(j);
                    }
                }
                Tok::Eof => return None,
                _ => {}
            }
        }
        None
    }

    /// 位置 k から分割が始まるか: 分割の名前 `{Delta}`・`{Delta}_1`・`{Delta}_(n)` か、`{partition}(…)`
    fn partition_at(&self, k: usize) -> bool {
        match self.at(k) {
            // 括弧で包んだ直積 (Δ_1×Δ_2)
            Some(Tok::LParen) => self.partition_at(k + 1) && self.close_of(k).is_some_and(|end| (k..end).any(|j| self.at(j) == Some(&Tok::Cross))),
            Some(Tok::Var(n)) if n == "partition" => self.at(k + 1) == Some(&Tok::LParen),
            Some(Tok::Op(n)) => n == "partition",
            Some(Tok::Var(n)) => self.marked(n, PARTITION) || crate::expand::split_subscript(n).is_some_and(|(h, _)| self.marked(h, PARTITION)),
            _ => false,
        }
    }

    /// 位置 k の `(` の中が、分割の名前 1 つか、その直積 `{Delta}_1×{Delta}_2` だけか
    fn only_partition(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k).filter(|_| self.at(k) == Some(&Tok::LParen)) else { return false };
        let mut j = k + 1;
        while self.partition_at(j) {
            // 名前の後の番号 _(n)・(n) の次
            let next = match self.at(j + 1) {
                Some(Tok::Sub) => self.close_of(j + 2),
                Some(Tok::LParen) => self.close_of(j + 1),
                _ => Some(j),
            };
            let Some(next) = next.map(|e| e + 1) else { return false };
            if next == end {
                return true;
            }
            if next > end || self.at(next) != Some(&Tok::Cross) {
                return false;
            }
            j = next + 1;
        }
        false
    }

    /// 位置 k の `(` の中の、2 つ目の引数が分割か（`R(f,Δ,ζ)`・`U(f,Δ)`）
    fn second_is_partition(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k).filter(|_| self.at(k) == Some(&Tok::LParen)) else { return false };
        let mut j = k + 1;
        while j < end {
            match self.at(j) {
                Some(Tok::Comma) => return self.partition_at(j + 1),
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => j = self.close_of(j).unwrap_or(end),
                _ => {}
            }
            j += 1;
        }
        false
    }

    /// 位置 k の `(` の中が、集合の書き方か: 集合の記号・区間 1 つ・逆像・集合を定義した名前（`names` のとき）。数の式・組なら偽
    pub(super) fn set_like(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k).filter(|_| self.at(k) == Some(&Tok::LParen)) else { return false };
        // 逆像 f^(-1)[B]・f^(-1)([1,4])
        let one = |t: Option<&Tok>| matches!(t, Some(Tok::Num(n)) if *n == 1.0);
        if matches!(self.at(k + 1), Some(Tok::Var(_))) && self.at(k + 2) == Some(&Tok::Caret) && self.at(k + 3) == Some(&Tok::LParen) && self.at(k + 4) == Some(&Tok::Minus) && one(self.at(k + 5)) && self.at(k + 6) == Some(&Tok::RParen) {
            return match self.at(k + 7) {
                Some(Tok::LBracket) => true,
                Some(Tok::LParen) => self.set_like(k + 7),
                _ => false,
            };
        }
        // 番号・点ごとの集合の 1 つ F_2・F(3)・S^(1/2)（文書 26 の SN16）
        if crate::views::families::member_at(&self.toks, k + 1).is_some_and(|m| m.2 == end) {
            return true;
        }
        match self.at(k + 1) {
            // 関係の閉包 R^(∗)・R^(+)
            Some(Tok::Var(n))
                if end == k + 6 && self.at(k + 2) == Some(&Tok::Caret) && matches!(self.at(k + 4), Some(Tok::Plus)) | (self.at(k + 4) == Some(&Tok::Var("∗".into()))) && crate::relation::closure::is_relation(n) =>
            {
                return true
            }
            Some(Tok::Var(n)) if end == k + 2 => return self.marked(n, LETTER) || crate::expand::is_set_name(n) || crate::expand::interval_name(n) || numbered(n).is_some(),
            // 不連続点の集合 D_(f)・{disc}(f)
            Some(Tok::Var(n)) if n == "D" && self.at(k + 2) == Some(&Tok::Sub) && self.close_of(k + 3) == Some(end - 1) && self.function_name(k + 4).is_some() => return end == k + 6,
            Some(Tok::Var(n)) if n == "disc" && self.close_of(k + 2) == Some(end - 1) && self.function_name(k + 3).is_some() => return end == k + 5,
            // 点の並びの凸包 {hull}(P) と、その境界 ∂{hull}(P)（文書 25 の FV12）
            Some(Tok::Sym('∂')) if self.at(k + 2) == Some(&Tok::Var("hull".into())) && !self.names.iter().any(|n| n == "hull") => return true,
            Some(Tok::Var(n)) if n == "hull" && self.close_of(k + 2) == Some(end - 1) && !self.names.contains(n) => return true,
            // 境界 ∂A・閉包 conj(A)・内部 A^(°)（文書 26 の SN22）
            Some(Tok::Sym('∂')) => return true,
            Some(Tok::Func(Func::Conj)) if self.close_of(k + 2) == Some(end - 1) => return self.set_like(k + 2),
            Some(Tok::Var(n)) if crate::expand::is_set_name(n) && (self.at(end - 2) == Some(&Tok::Sym('°')) || self.at(end - 1) == Some(&Tok::Sym('°'))) => return true,
            // 番号つきの集合 A_(n)
            Some(Tok::Var(n)) if self.at(k + 2) == Some(&Tok::Sub) && self.close_of(k + 3) == Some(end - 1) => {
                return crate::views::measure::numbered_set(n, &Expr::Num(1.0)).is_some();
            }
            // 関数の像 p(A)・p(A∖B)
            Some(Tok::Var(_)) if self.image_at(k + 1) == Some(end - 1) => return true,
            // 区間 1 つ（括弧がもう 1 組ある）
            Some(Tok::LBracket | Tok::LParen) if self.close_of_interval(k + 1) == Some(end - 1) => return self.commas(k + 1) == 1,
            Some(Tok::Op(n)) if matches!(n.as_str(), "bigcup" | "bigcap" | "limsup" | "liminf" | "limset" | "cl" | "interior" | "ext" | "relcl" | "relint" | "relbd" | "relext" | "derived") => return true,
            _ => {}
        }
        let mut depth = 0i32;
        for j in k..end {
            match self.at(j) {
                Some(Tok::Sym('⦃')) if depth == 1 => return true,
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
                Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
                // 区間・集合の名前の直積（ベクトルの外積 (1,2,3)×(4,5,6) は数の式）
                Some(Tok::Cross) if depth == 1 => {
                    let set = |t: Option<&Tok>| matches!(t, Some(Tok::LBracket | Tok::RBracket)) || matches!(t, Some(Tok::Var(n)) if crate::expand::is_set_name(n) && !crate::expand::brace_list(n));
                    if set(self.at(j - 1)) || set(self.at(j + 1)) || (self.at(j + 1) == Some(&Tok::LParen) && self.set_like(j + 1)) {
                        return true;
                    }
                }
                Some(Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁' | '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℚ' | 'ℂ')) if depth == 1 => return true,
                _ => {}
            }
        }
        false
    }

    /// 位置 k の `(` の中が、集合の名前で始まり、集合の演算 ∪・∩・∖・△ か直積 × でつながる式か（|A ∩ C|・|A × B|）
    fn sets_combined(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k) else { return false };
        // 番号・点ごとの集合の 1 つ |R(4)|・|F_2|
        if crate::views::families::member_at(&self.toks, k + 1).is_some_and(|m| m.2 == end) {
            return true;
        }
        if !matches!(self.at(k + 1), Some(Tok::Var(n)) if crate::expand::is_set_name(n)) {
            return false;
        }
        self.joined(k)
    }

    /// 位置 k の括弧のすぐ中に、集合の演算 ∪・∩・∖・△ か直積 × があるか
    fn joined(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k) else { return false };
        let mut depth = 0i32;
        (k..end).any(|j| {
            match self.at(j) {
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
                Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
                _ => {}
            }
            depth == 1 && matches!(self.at(j), Some(Tok::Cross | Tok::Sym('∪' | '∩' | '∖' | '△')))
        })
    }

    /// 位置 k から始まる、決めた関数による集合の像 `p(A)`・`p(A∖B)`・`p[A∖B]` の、閉じ括弧の位置。中身は、集合の名前 1 つか、∪・∩・∖・△・× の付いた集合の式
    /// （`f(x)`・`f([1,2])` は、数・並びの値のまま）
    pub(super) fn image_at(&self, k: usize) -> Option<usize> {
        let Some(Tok::Var(f)) = self.at(k) else { return None };
        let end = self.close_of(k + 1).filter(|_| matches!(self.at(k + 1), Some(Tok::LParen | Tok::LBracket)))?;
        crate::expand::function_arity(f)?;
        let named = end == k + 3 && matches!(self.at(k + 2), Some(Tok::Var(d)) if crate::expand::is_set_name(d));
        (named || self.joined(k + 1) && (self.at(k + 1) == Some(&Tok::LBracket) || self.set_like(k + 1))).then_some(end)
    }

    /// 位置 k の括弧の中が、名前の集合から作った集合 1 つか: 関係の閉包 R^(∗)・R^(+)、直積の冪 D^(2)、像 f(D)。
    /// 保存した行の波括弧の並びの名前 D は、ベクトルなので除く
    fn set_by_name(&self, k: usize) -> bool {
        let (Some(end), Some(Tok::Var(n))) = (self.close_of(k), self.at(k + 1)) else { return false };
        let set = |n: &str| crate::expand::is_set_name(n) && !crate::expand::brace_list(n);
        match (self.at(k + 2), self.at(k + 3), self.at(k + 4)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(inner)) if end == k + 6 => match inner {
                Tok::Plus => crate::relation::closure::is_relation(n),
                Tok::Var(v) => v == "∗" && crate::relation::closure::is_relation(n),
                Tok::Num(p) => p.fract() == 0.0 && *p >= 2.0 && set(n),
                _ => false,
            },
            (Some(Tok::LParen), Some(Tok::Var(d)), Some(Tok::RParen)) if end == k + 5 => crate::expand::function_arity(n).is_some() && set(d),
            _ => self.joined(k + 2) && self.image_at(k + 1) == Some(end - 1),
        }
    }

    /// 区間の閉じ括弧の位置（開きと閉じの形が違ってもよい）
    fn close_of_interval(&self, k: usize) -> Option<usize> {
        self.close_of(k)
    }

    /// 位置 k の括弧の中の、深さ 1 のカンマの数
    fn commas(&self, k: usize) -> usize {
        let Some(end) = self.close_of(k) else { return 0 };
        let mut depth = 0i32;
        let mut n = 0;
        for j in k..end {
            match self.at(j) {
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
                Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
                Some(Tok::Comma) if depth == 1 => n += 1,
                _ => {}
            }
        }
        n
    }

    /// ⋃・⋂ の中身が、区間・番号つきの集合だけ（後ろに関係が続かない）なら、その集合。当てはまらなければ何も読まずに None
    pub(super) fn plain_set_body(&mut self) -> Option<SetE> {
        let interval = matches!(self.peek(), Tok::LBracket | Tok::LParen) && self.commas(self.i) == 1;
        let item = match self.peek() {
            Tok::Var(n) if self.at(self.i + 1) == Some(&Tok::Sub) => crate::views::measure::numbered_set(n, &Expr::Num(1.0)).is_some(),
            // 引数・上の添字の 1 つ F(x)・S^(y)
            Tok::Var(_) => crate::views::families::member_at(&self.toks, self.i).is_some(),
            _ => false,
        };
        if !interval && !item {
            return self.written_set_body();
        }
        let start = self.i;
        let found = self.set_factor().ok().filter(|_| !matches!(self.peek(), Tok::Rel(_)) && !matches!(self.sym(), Some('∈' | '∉' | '∋' | '≠')));
        if found.is_none() {
            self.i = start;
        }
        found
    }

    /// ⋃・⋂ の中身の、集合の演算 `(ℤ∩[1,m])`・`ℤ∩[1,m]`、伸ばした数の集合 `((1)/(q))ℤ`、保存した行の `{p/q}`（小数部分の字句
    /// `@fracpart(…)` で届く。数は ⋃ の中身にならないので、ここでは要素 1 つの集合。文書 34 の NS2）。当てはまらなければ何も読まずに None
    fn written_set_body(&mut self) -> Option<SetE> {
        let start = self.i;
        let numbers = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('ℤ' | 'ℕ' | 'ℚ')));
        // 数の括弧か、数・文字 1 つのすぐ後ろが ℤ・ℕ・ℚ
        let end = match self.peek() {
            Tok::LParen => self.close_of(start),
            Tok::Num(_) | Tok::Var(_) => Some(start),
            _ => None,
        };
        let scaled = end.is_some_and(|e| numbers(self.at(e + 1)));
        let found = match self.peek() {
            Tok::Op(n) if n == "fracpart" && self.at(start + 1) == Some(&Tok::LParen) => {
                self.i += 2;
                let item = self.expr().ok();
                let closed = self.expect(Tok::RParen, "閉じ括弧 ')'").is_ok();
                item.filter(|_| closed).map(|e| {
                    crate::ellipsis::not_a_fraction_part(&e);
                    SetE::Finite(vec![e])
                })
            }
            _ if scaled => {
                let by = self.atom_of_body(end.unwrap_or(start));
                let set = self.set_factor().ok();
                by.zip(set).map(|(a, s)| {
                    let k = Expr::Var(crate::bound::fresh(8_999, "k"));
                    let point = Expr::Bin(BinOp::Mul, Box::new(a), Box::new(k.clone()));
                    SetE::Builder { point, cond: Box::new(Formula::In(k, s)) }
                })
            }
            Tok::LParen if self.set_like(start) => self.set_factor().ok(),
            Tok::Sym('ℤ' | 'ℕ' | 'ℚ') => self.set_inter().ok(),
            _ => None,
        };
        let found = found.filter(|_| !matches!(self.peek(), Tok::Rel(_)) && !matches!(self.sym(), Some('∈' | '∉' | '∋' | '≠')));
        if found.is_none() {
            self.i = start;
        }
        found
    }

    /// 字句 `end` までの、数の括弧か数・文字 1 つ
    fn atom_of_body(&mut self, end: usize) -> Option<Expr> {
        let e = if *self.peek() == Tok::LParen {
            self.next();
            let e = self.expr().ok()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'").ok()?;
            e
        } else {
            match self.next().tok {
                Tok::Num(v) => Expr::Num(v),
                Tok::Var(v) => Expr::Var(v),
                _ => return None,
            }
        };
        (self.i == end + 1).then_some(e)
    }

    /// `(` 集合 `)` を読む
    fn set_in_parens(&mut self) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, "'('")?;
        let set = self.set_expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(set_value(set))
    }

    /// 関数の引数: 式か、関数の名前だけの `sin`（x の式 sin(x) にする）
    fn function_arg(&mut self) -> Result<Expr, ParseError> {
        if let Tok::Func(f) = *self.peek() {
            if matches!(self.at(self.i + 1), Some(Tok::Comma | Tok::RParen | Tok::Semi)) {
                self.next();
                return Ok(Expr::Call(f, vec![Expr::Var("x".into())]));
            }
        }
        self.expr()
    }

    /// 和 `R(f, Δ, ζ; g)`（名前は読んだ後）→ `Op { rsum・upsum・downsum, [名前, f, Δ, ζ か "", g] }`（g は書いたときだけ）
    fn sum_over_partition(&mut self, name: &str) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, "'('")?;
        let mut args = vec![Expr::Var(name.into()), self.function_arg()?];
        while *self.peek() == Tok::Comma {
            self.next();
            args.push(self.expr()?);
        }
        let tagged = args.len() > 3;
        if *self.peek() == Tok::Semi {
            self.next();
            if !tagged {
                args.push(Expr::Text(String::new()));
            }
            args.push(self.function_arg()?);
        }
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let kind = match name {
            "R" => "rsum",
            // S(f,Δ,ζ) はリーマン和、S(f,Δ) は上の和
            "S" if tagged => "rsum",
            "S" | "U" | "bar_S" => "upsum",
            _ => "downsum",
        };
        Ok(op(kind, args))
    }

    /// 名前のすぐ後ろの、分割・測度の書き方（[`Parser::after_name`] から。`name` は読んだ後）。当てはまらなければ何も読まずに None
    pub(super) fn notation_after(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let i = self.i;
        let var = || Expr::Var(name.into());
        match self.peek() {
            Tok::LParen => {
                if matches!(name, "R" | "S" | "U" | "L" | "s" | "under_S") && self.second_is_partition(i) {
                    return self.sum_over_partition(name).map(Some);
                }
                if name == "d" && self.only_partition(i) {
                    self.next();
                    let p = self.expr()?;
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    return Ok(Some(op("mesh", vec![p])));
                }
                if name == "under_J" && self.set_like(i) {
                    return Ok(Some(op("innercontent", vec![self.set_in_parens()?])));
                }
                if self.measures(name, i) {
                    return Ok(Some(op("measure", vec![var(), self.set_in_parens()?])));
                }
            }
            // 括弧の無い個数 \#p(A)
            Tok::Var(_) if name == "count" && self.image_at(i).is_some() => return Ok(Some(op("measure", vec![var(), set_value(self.image_of_set()?)]))),
            // 正の部分・負の部分 ν^+(A)・ν^-(A)（文書 36 の RG4）
            Tok::Caret if self.at(i + 1) == Some(&Tok::LParen) && matches!(self.at(i + 2), Some(Tok::Plus | Tok::Minus)) && self.at(i + 3) == Some(&Tok::RParen) && self.marked(name, MEASURE) => {
                let part = if self.at(i + 2) == Some(&Tok::Plus) { "posmeasure" } else { "negmeasure" };
                self.i += 4;
                return self.part_of_measure(op(part, vec![var()])).map(Some);
            }
            // 外測度 μ^∗(A)
            Tok::Caret if self.at(i + 1) == Some(&Tok::LParen) && self.at(i + 2) == Some(&Tok::Var("∗".into())) && self.at(i + 3) == Some(&Tok::RParen) && self.measures(name, i + 4) => {
                self.i += 4;
                return Ok(Some(op("outermeasure", vec![var(), self.set_in_parens()?])));
            }
            // 全変動 V_0^(b)(f)・正の変動 P_0^(b)(f)・負の変動 N_0^(b)(f)（添字が数字なら、字句が V0 の 1 つの名前にする）
            Tok::Caret => {
                if let Some((kind, digits)) = crate::expand::split_subscript(name).and_then(|(h, d)| Some((variation_kind(h)?, d))) {
                    let lo = Expr::Num(digits.parse().unwrap_or(f64::NAN));
                    return self.variation(kind, lo);
                }
            }
            Tok::Sub if self.at(i + 1) == Some(&Tok::LParen) => {
                // ルベーグ分解の部分 ν_(ac)(A)・ν_(s)(A)（文書 41 の CG1）
                if self.marked(name, MEASURE) || MEASURE_NAMES.contains(&name) {
                    if let Some(end) = self.close_of(i + 1).filter(|e| self.at(e + 1) == Some(&Tok::LParen) && self.set_like(e + 1)) {
                        let letters: Option<String> = (i + 2..end).map(|k| if let Some(Tok::Var(v)) = self.at(k) { Some(v.as_str()) } else { None }).collect();
                        if letters.as_deref().is_some_and(|t| matches!(t, "ac" | "s" | "pp" | "sc")) {
                            self.i = i + 2;
                            let index = self.expr()?;
                            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                            let m = Expr::Index { name: name.into(), index: Box::new(index) };
                            return Ok(Some(op("measure", vec![m, self.set_in_parens()?])));
                        }
                    }
                }
                // 乱数の分布 P_(X)(A)
                if let (Some(Tok::Var(r)), Some(Tok::RParen)) = (self.at(i + 2).cloned(), self.at(i + 3)) {
                    if name == "P" && self.set_like(i + 4) {
                        self.i += 4;
                        return Ok(Some(op("measure", vec![Expr::Var(format!("P_{r}")), self.set_in_parens()?])));
                    }
                }
                // 内測度 μ_*(A)・写した測度 f_*μ
                if self.at(i + 2) == Some(&Tok::Star) && self.at(i + 3) == Some(&Tok::RParen) {
                    if self.measures(name, i + 4) {
                        self.i += 4;
                        return Ok(Some(op("innermeasure", vec![var(), self.set_in_parens()?])));
                    }
                    self.i += 4;
                    // f_*μ(B) は (f_*μ)(B)
                    if let (Tok::Var(m), true) = (self.peek().clone(), self.set_like(self.i + 1)) {
                        self.next();
                        let image = op("pushforward", vec![var(), Expr::Var(m)]);
                        return Ok(Some(op("measure", vec![image, self.set_in_parens()?])));
                    }
                    let of = self.primary()?;
                    return Ok(Some(op("pushforward", vec![var(), of])));
                }
                // 振れ幅 ω_f(…)（f は定義した関数）
                if name == "omega" && self.at(i + 3) == Some(&Tok::RParen) && self.at(i + 4) == Some(&Tok::LParen) {
                    if let Some(f) = self.function_name(i + 2) {
                        self.i += 4;
                        let at = if self.set_like(self.i) {
                            self.set_in_parens()?
                        } else {
                            self.next();
                            let e = self.expr()?;
                            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                            e
                        };
                        return Ok(Some(op("oscillation", vec![Expr::Var(f), at])));
                    }
                }
                // 全変動 V_(a)^(b)(f)
                if let Some(kind) = variation_kind(name) {
                    let Some(end) = self.close_of(i + 1).filter(|e| self.at(e + 1) == Some(&Tok::Caret)) else { return Ok(None) };
                    self.i = i + 2;
                    let lo = self.expr()?;
                    if self.i != end {
                        self.i = i;
                        return Ok(None);
                    }
                    self.next();
                    let found = self.variation(kind, lo)?;
                    if found.is_none() {
                        self.i = i;
                    }
                    return Ok(found);
                }
            }
            _ => {}
        }
        Ok(None)
    }

    /// 今の位置が、写した測度 `f_(*)` の下付きか（定義した関数の名前の後ろでも読む）
    pub(super) fn pushes_forward(&self) -> bool {
        *self.peek() == Tok::Sub && self.at(self.i + 1) == Some(&Tok::LParen) && self.at(self.i + 2) == Some(&Tok::Star) && self.at(self.i + 3) == Some(&Tok::RParen)
    }

    /// 位置 k の `(` が、測度 `name` の引数か
    fn measures(&self, name: &str, k: usize) -> bool {
        let point = crate::expand::split_subscript(name).is_some_and(|(h, _)| h == "delta");
        let increment = name.strip_prefix("mu_").is_some_and(|f| self.names.iter().any(|n| n == f));
        self.at(k) == Some(&Tok::LParen) && (self.marked(name, MEASURE) || ((point || increment || MEASURE_NAMES.contains(&name)) && self.set_like(k)))
    }

    /// 足し算でない積分 `(C) @lebint(…)(…)`・`(S) @lebint(…)(…)`（初めの `(` は読んだ後。文書 41 の CG8）: 測度の引数を `choquet(…)`・`sugeno(…)` で包む。
    /// C・S という名前のスライダー・数の行があれば、今までどおり積
    pub(super) fn nonadditive(&mut self) -> Result<Option<Expr>, ParseError> {
        let i = self.i;
        let Some(Tok::Var(n)) = self.at(i).cloned() else { return Ok(None) };
        let way = match n.as_str() {
            "C" => "choquet",
            "S" => "sugeno",
            _ => return Ok(None),
        };
        let own = crate::expand::is_slider(&n) || crate::expand::is_defined(&n) && !crate::expand::is_set_name(&n) && !crate::expand::interval_name(&n);
        let integral = self.at(i + 1) == Some(&Tok::RParen) && matches!(self.at(i + 2), Some(Tok::Op(o)) if o == "lebint" || o == "int");
        if !integral || own {
            return Ok(None);
        }
        self.i += 2;
        match self.primary()? {
            Expr::Binder { op, var, mut args, body } if op == "lebint" && args.len() == 2 => {
                let m = args.pop().unwrap_or(Expr::Num(f64::NAN));
                args.push(Expr::Op { op: way.into(), args: vec![m] });
                Ok(Some(Expr::Binder { op, var, args, body }))
            }
            _ => {
                self.i = i;
                Ok(None)
            }
        }
    }

    /// 測度の式の括弧と集合 `( mu × nu )([0,1]×[0,1])`・`( {lambda} + {delta}_0)([0,1])`（初めの `(` は読んだ後）。当てはまらなければ何も読まずに None
    pub(super) fn measure_group(&mut self) -> Result<Option<Expr>, ParseError> {
        let Some(end) = self.close_of(self.i - 1) else { return Ok(None) };
        let own = |t: &Token| matches!(&t.tok, Tok::Var(n) if self.marked(n, MEASURE) || MEASURE_NAMES.contains(&n.as_str()) || crate::expand::split_subscript(n).is_some_and(|(h, _)| h == "delta"));
        let named = self.toks[self.i..end].iter().any(own);
        if !named || self.at(end + 1) != Some(&Tok::LParen) || !self.set_like(end + 1) {
            return Ok(None);
        }
        let start = self.i;
        let m = match self.expr() {
            Ok(m) if self.i == end => m,
            _ => {
                self.i = start;
                return Ok(None);
            }
        };
        self.next();
        Ok(Some(op("measure", vec![m, self.set_in_parens()?])))
    }

    /// 位置 k が、定義した関数の名前なら、その名前
    fn function_name(&self, k: usize) -> Option<String> {
        match self.at(k) {
            Some(Tok::Var(f)) if self.names.contains(f) => Some(f.clone()),
            _ => None,
        }
    }

    /// 関数の名前を引数無しで書いた条件 $f>t$・$\lvert f-g\rvert\ge\varepsilon$ の、水準集合 $\{u\mid f(u)>t\}$。
    /// 引数の無い 1 変数の関数の名前が無ければ `None`（今までの読みへ）
    pub(super) fn level_set(&self, cond: &Formula) -> Option<SetE> {
        if !matches!(cond, Formula::Chain(_)) {
            return None;
        }
        let mut vars = Vec::new();
        cond.collect_vars(&mut vars);
        let listed: Vec<&String> = vars.iter().filter(|v| self.names.contains(v) && !crate::expand::is_slider(v)).collect();
        // 定義の表を作っている途中（関数の行 G(t) = μ({f > t}) の右辺）では、まだ引数の数が分からない。定義の名前が 1 つだけなら、それ
        let unsure = listed.iter().all(|v| crate::expand::function_arity(v).is_none());
        let own = |v: &str| listed.iter().any(|n| *n == v) && (crate::expand::function_arity(v) == Some(1) || unsure && listed.len() == 1);
        if !vars.iter().any(|v| own(v)) {
            return None;
        }
        let point = ["u", "s", "v", "a", "b", "p", "q", "h"].into_iter().find(|p| !vars.iter().any(|v| v == p) && !crate::expand::is_slider(p))?;
        let at = Expr::Var(point.into());
        let named = |e: &Expr| match e {
            Expr::Var(v) if own(v) => Some(Expr::Apply { name: v.clone(), primes: 0, args: vec![at.clone()] }),
            _ => None,
        };
        Some(SetE::Builder { point: at.clone(), cond: Box::new(cond.rewrite_exprs(&named)) })
    }

    /// 全変動の `^(b)(f)`（下の端は読んだ後）→ `Op { variation・posvar・negvar, [f, a, b] }`。f が関数でなければ何も読まずに None
    fn variation(&mut self, kind: &str, lo: Expr) -> Result<Option<Expr>, ParseError> {
        let start = self.i;
        if *self.peek() != Tok::Caret || self.at(start + 1) != Some(&Tok::LParen) {
            return Ok(None);
        }
        let Some(open) = self.close_of(start + 1).map(|e| e + 1).filter(|k| self.at(*k) == Some(&Tok::LParen)) else { return Ok(None) };
        let end = self.close_of(open).unwrap_or(open);
        let name = end == open + 2 && (self.function_name(open + 1).is_some() || matches!(self.at(open + 1), Some(Tok::Func(_))));
        // x の式 V_0^(3)(floor(x)) は、V・V0 のスライダーが無いとき（あれば今までどおり、累乗との積）
        let formula = kind == "variation" && (open..end).any(|k| self.at(k) == Some(&Tok::Var("x".into()))) && !self.at(start - 1).is_some_and(|t| matches!(t, Tok::Var(v) if crate::expand::is_slider(v))) && !crate::expand::is_slider("V");
        if !(name || formula) {
            return Ok(None);
        }
        self.i = start + 2;
        let hi = self.expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        self.next();
        let f = self.function_arg()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(Some(op(kind, vec![f, lo, hi])))
    }

    /// 測度の部分 `m` の後ろに集合の括弧が続けば、その大きさ
    fn part_of_measure(&mut self, m: Expr) -> Result<Expr, ParseError> {
        Ok(if *self.peek() == Tok::LParen { op("measure", vec![m, self.set_in_parens()?]) } else { m })
    }

    /// 関数の字句の後ろの書き方（字句は読んだ後）: 幅 `abs({Delta})`・集合の大きさ `abs(A)`・上の和 `conj(S)(f,Δ)`・外容積 `conj(J)(A)`
    pub(super) fn notation_call(&mut self, f: Func) -> Result<Option<Expr>, ParseError> {
        let i = self.i;
        if f == Func::Abs {
            // 測度の全変動 |ν|(A)（文書 36 の RG4）
            if let (Some(Tok::LParen), Some(Tok::Var(n)), Some(Tok::RParen)) = (self.at(i), self.at(i + 1).cloned(), self.at(i + 2)) {
                if self.marked(&n, MEASURE) {
                    self.i += 3;
                    return self.part_of_measure(op("absmeasure", vec![Expr::Var(n)])).map(Some);
                }
            }
            if self.only_partition(i) {
                self.next();
                let p = self.expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                return Ok(Some(op("mesh", vec![p])));
            }
            // 点の並びの凸包 |hull(P)|（文書 25 の FV12）
            if self.at(i + 1) == Some(&Tok::Var("hull".into())) && self.set_like(i) {
                return Ok(Some(op("size", vec![self.set_in_parens()?])));
            }
            // 点とも開区間とも読める列・関数の 1 つ |p_2|・|F(2)|（p_k=(k,k^2)）は、名前の組 A=(2,4) の |A| と同じに、点の大きさ
            if self.at(i) == Some(&Tok::LParen) && crate::views::families::point_inside(&self.toks, i) {
                return Ok(None);
            }
            // その場に書いた集合 |[0,1]∪[2,3]|（区間 1 つの [0,1] は、今までどおり数の並び）
            let wrapped = self.at(i + 1) == Some(&Tok::LParen) && self.close_of(i + 1).map(|e| e + 1) == self.close_of(i) && self.set_like(i + 1) && self.joined(i + 1);
            if wrapped || self.set_like(i) && (!matches!((self.at(i + 1), self.close_of(i + 1), self.close_of(i)), (Some(Tok::LBracket | Tok::LParen), Some(a), Some(b)) if a + 1 == b)) && (!matches!(self.at(i + 1), Some(Tok::Var(_))) || self.sets_combined(i)) {
                return Ok(Some(op("size", vec![self.set_in_parens()?])));
            }
            if self.set_by_name(i) {
                return Ok(Some(op("size", vec![self.set_in_parens()?])));
            }
            // 条件で定義した集合・区間の集合だけ（波括弧の並びの名前は、今までどおりベクトルの大きさ）
            if let (Some(Tok::LParen), Some(Tok::Var(a)), Some(Tok::RParen)) = (self.at(i), self.at(i + 1), self.at(i + 2)) {
                // 同じ行で A ∪ B のように集合として使っていれば、集合（|A ∪ B| = |A| + |B| − |A ∩ B|）
                if crate::expand::is_set_name(a) && (!crate::expand::brace_list(a) || self.joined_name(a)) {
                    return Ok(Some(op("size", vec![self.set_in_parens()?])));
                }
            }
        }
        if f == Func::Conj {
            if let (Some(Tok::LParen), Some(Tok::Var(n)), Some(Tok::RParen)) = (self.at(i), self.at(i + 1).cloned(), self.at(i + 2)) {
                if n == "S" && !self.names.contains(&n) && self.second_is_partition(i + 3) {
                    self.i += 3;
                    return self.sum_over_partition("bar_S").map(Some);
                }
                if n == "J" && !self.names.contains(&n) && self.set_like(i + 3) {
                    self.i += 3;
                    return Ok(Some(op("outercontent", vec![self.set_in_parens()?])));
                }
            }
        }
        Ok(None)
    }

    /// `@名前` の後ろの書き方（名前は読んだ後）: 点の幅 `@lap x_(k)`・`@norm({Delta})`・測度の積分 `@lebint(集合; 測度; x)(中身)`・集合を取る命令
    /// クロネッカーの $\delta_{ij}$（`@cdiff(ij)`）と、後ろに掛かる式の無い $\delta_{i,j}$（`@cdiff(i,j)`）: $1-\lvert\operatorname{sgn}(i-j)\rvert$。
    /// ほかは None（差分 $\delta_xf$・$\delta_{x,h}f$ のまま）
    fn kronecker(&mut self, end: usize) -> Result<Option<Expr>, ParseError> {
        let start = self.i;
        if self.at(start) != Some(&Tok::LParen) {
            return Ok(None);
        }
        let index = |e: &Expr| match e {
            Expr::Var(v) if v.chars().count() == 1 => Some(e.clone()),
            // 決めていない i は、字句では虚数単位
            Expr::Const(crate::parser::Constant::I) => Some(Expr::Var("i".into())),
            Expr::Num(v) if v.fract() == 0.0 => Some(e.clone()),
            _ => None,
        };
        self.next();
        let first = self.expr();
        let pair = match (first, self.peek().clone()) {
            (Ok(Expr::Bin(BinOp::Mul, a, b)), Tok::RParen) if self.i == end => index(&a).zip(index(&b)),
            (Ok(a), Tok::Comma) => {
                self.next();
                let b = self.expr();
                let alone = matches!(self.at(end + 1), None | Some(Tok::Eof | Tok::RParen | Tok::Comma | Tok::Semi | Tok::Plus | Tok::Minus | Tok::Rel(Rel::Eq) | Tok::Star | Tok::Slash));
                // 番号の片方は式でもよい（δ_{i+1,j}・δ_{j,1+(i mod n)}）。1 つ目が式なら、差分 δ_{x,h} とは読めないので両方とも
                let formula = !matches!(a, Expr::Var(_) | Expr::Const(_));
                match b {
                    Ok(b) if self.i == end && alone => match index(&a) {
                        Some(a) => Some((a, index(&b).unwrap_or(b))),
                        None if formula => Some((a, index(&b).unwrap_or(b))),
                        None => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((a, b)) = pair else {
            self.i = start;
            return Ok(None);
        };
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(Some(crate::discrete::kronecker::node(a, b)))
    }

    pub(super) fn notation_op(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let i = self.i;
        match name {
            // Δx_k: x が分割の点の文字のときだけ（ほかはラプラシアン）
            "lap" => {
                let Tok::Var(v) = self.peek().clone() else { return Ok(None) };
                let numbered = crate::expand::split_subscript(&v).is_some_and(|(h, _)| self.marked(h, NODE));
                if !numbered && !(self.at(i + 1) == Some(&Tok::Sub) && self.marked(&v, NODE)) {
                    return Ok(None);
                }
                let node = self.primary()?;
                Ok(Some(op("nodewidth", vec![node])))
            }
            // δ_{(1,1)}(A)（文書 41 の CG9）
            "pointmass" => {
                let Some(end) = self.close_of(i).filter(|e| self.at(*e + 1) == Some(&Tok::LParen) && self.set_like(*e + 1)) else { return Ok(None) };
                self.next();
                let at = self.expr()?;
                if self.i != end {
                    self.i = i;
                    return Ok(None);
                }
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                Ok(Some(op("measure", vec![op("pointmass", vec![at]), self.set_in_parens()?])))
            }
            // δ_a(A): A が集合の名前なら、点 a の重み（ほかは、今までどおり差分）
            "cdiff" => {
                let Some(end) = self.close_of(i) else { return Ok(None) };
                let named = matches!(self.at(end + 2), Some(Tok::Var(a)) if crate::expand::is_set_name(a) && !crate::expand::brace_list(a)) && self.at(end + 3) == Some(&Tok::RParen);
                if self.at(i) != Some(&Tok::LParen) || self.at(end + 1) != Some(&Tok::LParen) || !named {
                    return self.kronecker(end);
                }
                self.next();
                let at = self.expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                Ok(Some(op("measure", vec![op("pointmass", vec![at]), self.set_in_parens()?])))
            }
            "norm" if self.only_partition(i) => {
                self.next();
                let p = self.expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                Ok(Some(op("mesh", vec![p])))
            }
            "lebint" => {
                self.expect(Tok::LParen, "@lebint の後の '('")?;
                let set = self.set_expr()?;
                self.expect(Tok::Semi, "測度の前の ';'")?;
                let measure = self.expr()?;
                let named = if *self.peek() == Tok::Semi {
                    self.next();
                    match self.next().tok {
                        Tok::Var(v) => Some(v),
                        _ => return err("測度の積分の動く文字は、名前 1 つで書いてください", self.pos()),
                    }
                } else {
                    None
                };
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                let body = self.term()?;
                // ∫_A f dF の F が決めた関数なら、積む文字は x で、測り方が F の増分（文書 41 の D2）
                if let (Expr::Var(d), Some(f)) = (&measure, &named) {
                    let function = d == "dx" && !matches!(f.as_str(), "x" | "y" | "z") && self.names.iter().any(|n| n == f) && !crate::expand::is_factor_name(f) && !body.uses_var(f);
                    if function {
                        let at = Expr::Apply { name: f.clone(), primes: 0, args: vec![Expr::Var("x".into())] };
                        let increment = Expr::Binder { op: "increment".into(), var: "x".into(), args: Vec::new(), body: Box::new(at) };
                        return Ok(Some(Expr::Binder { op: name.into(), var: "x".into(), args: vec![set_value(set), increment], body: Box::new(body) }));
                    }
                }
                let var = named.unwrap_or_else(|| moving_letter(&body, self.names));
                Ok(Some(Expr::Binder { op: name.into(), var, args: vec![set_value(set), measure], body: Box::new(body) }))
            }
            // 選んだ元の上限など: `@choicesup({zeta}) 項`・`@choicesup(c∈A) 項`・`@choicesup({zeta}_(k)∈[x_(k-1),x_(k)]) 項`
            "choicesup" | "choiceinf" | "choicemax" | "choicemin" => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let Tok::Var(v) = self.next().tok else { return err("上限・下限の下には、選んだ元の名前を書いてください（sup_ζ など）", self.pos()) };
                let of = if *self.peek() == Tok::Sub {
                    self.i += 2;
                    let index = self.expr()?;
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    Expr::Index { name: v, index: Box::new(index) }
                } else {
                    Expr::Var(v)
                };
                let set = if *self.peek() == Tok::Sym('∈') {
                    self.next();
                    // 点を 1 文字で書いた集合 ⦃x∣x∈[-1,1]^(5)⦄ は、成分の組に（名前の付いた集合は、引くときに開く）
                    set_value(crate::views::point_letters::open(self.set_expr()?))
                } else {
                    Expr::Text(String::new())
                };
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                let body = self.term()?;
                Ok(Some(op(name, vec![of, set, body])))
            }
            _ => match SET_ARGUMENTS.iter().find(|s| s.0 == name) {
                Some(&(_, k)) => self.set_call(name, k).map(Some),
                None => Ok(None),
            },
        }
    }

    /// k 番目の引数が集合の命令 `@restrict(mu,A)`・`{length}(A)`（名前は読んだ後）
    fn set_call(&mut self, name: &str, k: usize) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
        let mut args = Vec::new();
        loop {
            args.push(if args.len() == k && args.is_empty() && self.image_like(self.i - 1) { set_value(self.image_of_set()?) } else if args.len() == k { set_value(self.set_expr()?) } else if args.is_empty() { self.function_arg()? } else { self.expr()? });
            if *self.peek() != Tok::Comma {
                break;
            }
            self.next();
        }
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(op(name, args))
    }

    /// 行のどこかで、名前 `a` が集合の演算 ∪・∩・∖・△ の隣にあるか
    fn joined_name(&self, a: &str) -> bool {
        let sign = |k: Option<usize>| k.and_then(|k| self.at(k)).is_some_and(|t| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '△')));
        (0..self.toks.len()).any(|k| self.at(k) == Some(&Tok::Var(a.into())) && (sign(k.checked_sub(1)) || sign(Some(k + 1))))
    }

    /// `{名前}(…)` が集合を取る命令か（[`Parser::after_name`] から）
    pub(super) fn takes_set(&self, name: &str) -> bool {
        SET_ARGUMENTS.iter().any(|s| s.0 == name)
    }

    /// 像 `gamma([0,4 pi])`（[`Parser::image_like`] を確かめた後）
    fn image_of_set(&mut self) -> Result<SetE, ParseError> {
        let Tok::Var(f) = self.next().tok else { return err("像 f(A) の f は、決めた関数の名前にしてください", self.pos()) };
        let square = *self.peek() == Tok::LBracket;
        self.expect(if square { Tok::LBracket } else { Tok::LParen }, "'('")?;
        let of = self.set_expr()?;
        self.expect(if square { Tok::RBracket } else { Tok::RParen }, if square { "閉じ括弧 ']'" } else { "閉じ括弧 ')'" })?;
        Ok(SetE::Image(f, Box::new(of)))
    }

    /// 位置 k の括弧の中が、決めた関数による集合の像 `(gamma([0,4 pi]))` か（集合を取る命令の引数だけで見る。ほかの所の f([1,2]) は、並びの値のまま）
    pub(super) fn image_like(&self, k: usize) -> bool {
        let named = matches!(self.at(k + 1), Some(Tok::Var(n)) if self.names.contains(n)) && self.at(k + 2) == Some(&Tok::LParen);
        named && self.close_of(k + 2).zip(self.close_of(k)).is_some_and(|(a, b)| a + 1 == b) && (self.at(k + 3) == Some(&Tok::LBracket) || self.set_like(k + 2))
    }

    /// `∫_a^b f dg`（`@int(g,a,b)(f)`。g は定義した関数で、中身に数としての g が無い）は、スティルチェス積分。ほかは None
    pub(super) fn stieltjes(&self, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
        // ∫_a^b x dP（P は測度・集合関数の行の名前）は、P の上の積分（P を積む文字と読まない。文書 41 の CG8）
        if let ([a, b], true) = (args, self.marked(var, MEASURE) && !body.uses_var(var) && !crate::expand::is_slider(var)) {
            let on = set_value(SetE::closed(a.clone(), b.clone()));
            return Some(Expr::Binder { op: "lebint".into(), var: moving_letter(body, self.names), args: vec![on, Expr::Var(var.into())], body: Box::new(body.clone()) });
        }
        if args.len() != 2 || !(matches!(var, "f" | "g" | "h") || var.len() == 1 && var.starts_with(|c: char| c.is_ascii_uppercase()) && !crate::expand::is_factor_name(var)) || !self.names.iter().any(|n| n == var) || body.uses_var(var) {
            return None;
        }
        let x = Expr::Var("x".into());
        let pair = Expr::Tuple(vec![body.clone(), Expr::Apply { name: var.into(), primes: 0, args: vec![x] }]);
        Some(Expr::Binder { op: "stieltjes".into(), var: "x".into(), args: args.to_vec(), body: Box::new(pair) })
    }

    /// 名前だけを括弧に入れて届く `(F) (2)`・`(S)^(1/2)`（\sup F(2) の `@supof` の後）: 族の 1 つなら読む
    pub(super) fn member_after_name(&mut self) -> Result<Option<SetE>, ParseError> {
        let (Some(Tok::LParen), Some(Tok::Var(_)), Some(Tok::RParen), Some(Tok::LParen | Tok::Caret)) = (self.at(self.i), self.at(self.i + 1), self.at(self.i + 2), self.at(self.i + 3)) else {
            return Ok(None);
        };
        // 括弧を外した並び `F(2)` で見る
        let mut toks = self.toks.clone();
        toks.remove(self.i + 2);
        toks.remove(self.i);
        if crate::views::families::member_at(&toks, self.i).is_none() {
            return Ok(None);
        }
        // 読んだ字句は 2 つ少ないので、位置を戻す
        let full = std::mem::replace(&mut self.toks, toks);
        let set = self.family_member();
        self.toks = full;
        self.i += 2;
        set
    }

    /// 字句 `at` より前に、`v` を番号にする命令 `@sum(v,…`・`@int(…` があるか
    fn summed(&self, v: &str, at: usize) -> bool {
        (0..at).any(|k| matches!(self.at(k), Some(Tok::Op(_))) && self.at(k + 1) == Some(&Tok::LParen) && matches!(self.at(k + 2), Some(Tok::Var(n)) if n == v))
    }

    /// 番号・点ごとの集合の 1 つ `F_(b)`・`F_2`・`F(3)`・`S^(1/2)`（文書 26 の SN16）。族の定義の行が無ければ何も読まずに None
    fn family_member(&mut self) -> Result<Option<SetE>, ParseError> {
        let Some((name, style, end)) = crate::views::families::member_at(&self.toks, self.i) else { return Ok(None) };
        let from = self.i;
        let args = if end == self.i + 1 {
            // 字句 1 つの F_2・F_alpha
            let Tok::Var(v) = self.next().tok else { return Ok(None) };
            let Some(e) = crate::views::families::plain_index(&v) else { return Ok(None) };
            vec![e]
        } else {
            self.next();
            // `_`・`^`
            if style != crate::views::families::Style::Call {
                self.next();
            }
            if *self.peek() == Tok::LParen {
                self.next();
                let mut args = vec![self.expr()?];
                while *self.peek() == Tok::Comma {
                    self.next();
                    args.push(self.expr()?);
                }
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                args
            } else {
                vec![self.primary()?]
            }
        };
        debug_assert_eq!(self.i, end);
        // 漸化式の段 C_k の番号が、この行の中で束縛した文字でないか（文書 26 の SN17）
        let mut letters = Vec::new();
        args.iter().for_each(|a| a.collect_vars(&mut letters));
        let free = !letters.iter().any(|v| self.is_bound(v, from) || self.summed(v, from));
        let set = crate::views::recursion::reading(free, || crate::views::families::member(&name, style, &args));
        // 補集合 F_2^(c)
        if set.is_some() && self.at(end) == Some(&Tok::Caret) && self.at(end + 1) == Some(&Tok::LParen) && matches!(self.at(end + 2), Some(Tok::Var(c)) if c == "c") && self.at(end + 3) == Some(&Tok::RParen) {
            self.i += 4;
            return Ok(set.map(|s| SetE::Complement(Box::new(s))));
        }
        Ok(set)
    }

    /// 集合の極限を定義どおりに書いた $\bigcap_{r>0}\bigcup_{0<t<r}A_t$・$\bigcup_{r>0}\bigcap_{0<t<r}A_t$ の、内側の ⋃・⋂ から
    /// （外側の頭は読んだ後。文書 34）。内側の範囲が実数で、外側の文字で決まるときだけ。ほかは何も読まずに None
    pub(super) fn net_definition(&mut self, outer: &str, v: &Expr, range: &Formula) -> Result<Option<Formula>, ParseError> {
        let inner = match outer {
            "bigcap" => "bigcup",
            "bigcup" => "bigcap",
            _ => return Ok(None),
        };
        if !matches!(self.peek(), Tok::Op(n) if n == inner) {
            return Ok(None);
        }
        let start = self.i;
        self.next();
        let found = self.index_set(inner).ok().filter(|(t, near, _)| crate::views::nets::looks_real(v, t, near));
        let Some((t, near, _)) = found else {
            self.i = start;
            return Ok(None);
        };
        let body = match self.plain_set_body() {
            Some(s) => Formula::Set(s),
            None => self.negation()?,
        };
        let big = |or: bool, v: Expr, cond: Formula, body: Formula| {
            let (vars, cond, body) = crate::views::families::index_apart(v, cond, body);
            Formula::Big { or, vars, cond: Box::new(cond), body: Box::new(body) }
        };
        let f = big(outer == "bigcup", v.clone(), range.clone(), big(inner == "bigcup", t, near, body));
        Ok(Some(match crate::logic::as_set(&f) {
            Some(s) => Formula::Set(crate::views::limits::open(s)),
            None => f,
        }))
    }

    /// 集合の位置の書き方（文書 28 の 2.7a）: 集合の上極限・下極限 `@limsup(n,∞) A_(n)`、不連続点の集合 `{disc}(f)`・`D_(f)`、
    /// 逆像 `f^(-1)([1,4])`。当てはまらなければ何も読まずに None
    pub(super) fn notation_set(&mut self) -> Result<Option<SetE>, ParseError> {
        let i = self.i;
        if let Some(s) = self.family_member()? {
            return Ok(Some(s));
        }
        // 番号つきの集合 A_(n)・A_3
        if let Tok::Var(name) = self.peek().clone() {
            if self.at(i + 1) == Some(&Tok::Sub) && self.at(i + 2) == Some(&Tok::LParen) && crate::views::measure::numbered_set(&name, &Expr::Num(1.0)).is_some() {
                self.i += 3;
                let index = self.expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                return Ok(crate::views::measure::numbered_set(&name, &index));
            }
            if let Some(s) = numbered(&name).filter(|_| !crate::expand::is_set_name(&name) && self.at(i + 1) != Some(&Tok::LParen)) {
                self.next();
                return Ok(Some(s));
            }
        }
        match self.peek().clone() {
            Tok::Op(name) if matches!(name.as_str(), "limsup" | "liminf" | "limset") => {
                self.next();
                self.expect(Tok::LParen, "'('")?;
                let Tok::Var(n) = self.next().tok else { return err("集合の上極限・下極限は、n → ∞ の形で書いてください", self.pos()) };
                self.expect(Tok::Comma, "','")?;
                let to = self.expr()?;
                // 近づく側（右 1・左 −1。無ければ両側）
                let mut side = 0;
                if *self.peek() == Tok::Comma {
                    self.next();
                    side = match self.expr()? {
                        Expr::Num(1.0) => 1,
                        _ => -1,
                    };
                }
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                let at = self.pos();
                let body = self.set_factor()?;
                // n → ∞ は番号、t → ∞・t → a は実数の文字（文書 34）
                let index = to.infinity_sign() == Some(1) && crate::views::nets::index_letter(&n);
                let one = |upper: bool, side: i32| {
                    crate::views::limits::open(if index { tail_sets(upper, &n, body.clone()) } else { net_sets(upper, &n, &to, side, body.clone()) })
                };
                if name == "limset" {
                    let two = side == 0 && to.infinity_sign().is_none();
                    return crate::set_limit::settled(&one, side, two).map(Some).or_else(|e| err(e, at));
                }
                Ok(Some(one(name == "limsup", side)))
            }
            Tok::Var(name) if name == "disc" && self.at(i + 1) == Some(&Tok::LParen) => {
                let Some(f) = self.function_name(i + 2).filter(|_| self.at(i + 3) == Some(&Tok::RParen)) else { return Ok(None) };
                self.i += 4;
                Ok(Some(SetE::Named(format!("{}{f}", crate::views::measure::DISCONTINUITIES))))
            }
            // 点の並びの凸包 hull(P)（文書 25 の FV12）
            Tok::Var(name) if name == "hull" && self.at(i + 1) == Some(&Tok::LParen) && !self.names.contains(&name) && !crate::expand::is_slider(&name) => {
                self.i += 2;
                let mut args = vec![self.expr()?];
                while *self.peek() == Tok::Comma {
                    self.next();
                    args.push(self.expr()?);
                }
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                match crate::views::data::plane::named(&args) {
                    Some(n) => Ok(Some(SetE::Named(n))),
                    None => err("集合にする hull( ) の中は、点の並びの名前か、数で書いた点の並びにしてください（ほかの式は、先に P = … の行にしてください）", self.pos()),
                }
            }
            Tok::Var(name) if name == "D" && self.at(i + 1) == Some(&Tok::Sub) && self.at(i + 4) == Some(&Tok::RParen) => {
                let Some(f) = self.function_name(i + 3) else { return Ok(None) };
                self.i += 5;
                Ok(Some(SetE::Named(format!("{}{f}", crate::views::measure::DISCONTINUITIES))))
            }
            Tok::Var(name) => {
                // f^(-1)( 集合の書き方 )。名前 1 つ・角括弧は今までの道（[`Parser::image_or_preimage`]）
                let one = |t: Option<&Tok>| matches!(t, Some(Tok::Num(n)) if *n == 1.0);
                let inverse = self.at(i + 1) == Some(&Tok::Caret) && self.at(i + 2) == Some(&Tok::LParen) && self.at(i + 3) == Some(&Tok::Minus) && one(self.at(i + 4)) && self.at(i + 5) == Some(&Tok::RParen);
                if !inverse || !self.set_like(i + 6) || self.close_of(i + 6) == Some(i + 8) {
                    return Ok(None);
                }
                self.i += 6;
                match self.set_in_parens()? {
                    Expr::Cond(f) => match *f {
                        Formula::Set(s) => Ok(Some(SetE::Preimage(name, Box::new(s)))),
                        _ => Ok(None),
                    },
                    _ => Ok(None),
                }
            }
            _ => Ok(None),
        }
    }
}

/// 番号つきの集合の 1 つ（`A_3` は字句で `A3`）
fn numbered(name: &str) -> Option<SetE> {
    let (head, digits) = crate::expand::split_subscript(name)?;
    crate::views::measure::numbered_set(head, &Expr::Num(digits.parse().ok()?))
}

/// 測度の積分の動く文字（書いていないとき）: 中身の x、無ければ中身にただ 1 つある座標・番号の文字、どちらも無ければ x。
/// 定義した名前 `names` は、関数か数で、動く文字ではない（$s(x)=x+3$ の $\int s\,d\lambda$）
fn moving_letter(body: &Expr, names: &[String]) -> String {
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    vars.retain(|v| !names.contains(v));
    let plain: Vec<&String> = vars.iter().filter(|v| matches!(v.as_str(), "x" | "y" | "z" | "t" | "s" | "u" | "v" | "w" | "r" | "n" | "k" | "theta" | "omega")).collect();
    match plain.as_slice() {
        list if list.iter().any(|v| *v == "x") => "x".into(),
        [v] => (*v).clone(),
        _ => "x".into(),
    }
}

/// 数の列の上極限・下極限を、定義どおりに書いた $\inf_{n\ge1}\sup_{k\ge n}a_k$・$\sup_{n\ge1}\inf_{k\ge n}a_k$（文書 34）。`body` は内側の
/// 上限・下限。番号の範囲が、いくらでも先から始まるときだけ
pub(super) fn tail_bound(outer: &str, vars: &[String], cond: &Formula, body: &Expr) -> Option<Expr> {
    let (inner, op) = match outer {
        "inf" => ("supof", "limsup"),
        "sup" => ("infof", "liminf"),
        _ => return None,
    };
    let ([v], Expr::Op { op: found, args }) = (vars, body) else { return None };
    let [Expr::Cond(set)] = args.as_slice() else { return None };
    let Formula::Set(SetE::Builder { point, cond: near }) = &**set else { return None };
    let mut names = Vec::new();
    near.collect_vars(&mut names);
    let k = names.into_iter().find(|n| n.ends_with('′')).filter(|_| found == inner)?;
    let big = |or: bool, v: &str, cond: &Formula, body: Formula| Formula::Big { or, vars: Expr::Var(v.into()), cond: Box::new(cond.clone()), body: Box::new(body) };
    let dummy = Formula::Ne(point.clone(), Expr::Num(0.0));
    let net = crate::views::nets::read(&big(op == "liminf", v, cond, big(op == "limsup", &k, near, dummy)), &crate::expand::sliders())?;
    let crate::views::nets::To::Index = net.to else { return None };
    // 数の列の極限の番号の文字は n
    let body = point.substitute(&|w: &str| (w == k).then(|| Expr::Var("n".into())));
    Some(Expr::Binder { op: op.into(), var: "n".into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(body) })
}

/// 実数の文字 t の上極限・下極限の集合（$\limsup_{t\to a}A_t=\bigcap_{r>0}\bigcup_{0<\lvert t-a\rvert<r}A_t$。文書 34）
fn net_sets(upper: bool, t: &str, to: &Expr, side: i32, body: SetE) -> SetE {
    let (vars, _, body) = crate::views::families::index_apart(Expr::Var(t.into()), Formula::True, Formula::Set(body));
    let Expr::Var(t) = vars else { return SetE::Empty };
    let f = crate::views::nets::definition(upper, &t, to, side, body);
    crate::logic::as_set(&f).unwrap_or(SetE::Builder { point: Expr::Var("x".into()), cond: Box::new(f) })
}

/// $\limsup A_n = \bigcap_n \bigcup_{k \ge n} A_k$・$\liminf A_n = \bigcup_n \bigcap_{k \ge n} A_k$（ある番号から先だけで決まる）
fn tail_sets(upper: bool, n: &str, body: SetE) -> SetE {
    // 内側の番号（n と、中身の文字とぶつからない名前）
    // 中で束縛した文字とも分ける（$\{\frac kn\mid k\in\mathbb Z\}$ の n を k に替えると、違う集合になる）
    let whole = Formula::Set(body.clone());
    let k = ["k", "j", "m", "l", "q"].iter().find(|c| **c != n && !crate::views::nets::written(&whole, c)).map_or("kk".to_string(), |c| c.to_string());
    let renamed = body.rewrite_exprs(&|e| matches!(e, Expr::Var(v) if v == n).then(|| Expr::Var(k.clone())));
    let natural = |v: &str| Formula::In(Expr::Var(v.into()), SetE::Numbers('ℕ'));
    let after = Formula::Chain(Chain { exprs: vec![Expr::Var(k.clone()), Expr::Var(n.into())], rels: vec![Rel::Ge], pos: vec![0, 0] });
    let inner = Formula::Big { or: upper, vars: Expr::Var(k.clone()), cond: Box::new(Formula::And(vec![natural(&k), after])), body: Box::new(Formula::Set(renamed)) };
    let outer = Formula::Big { or: !upper, vars: Expr::Var(n.into()), cond: Box::new(natural(n)), body: Box::new(inner) };
    crate::logic::as_set(&outer).unwrap_or(SetE::Builder { point: Expr::Var("x".into()), cond: Box::new(outer) })
}
