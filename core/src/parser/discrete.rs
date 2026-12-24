//! とびとびの微積分・$q$ 解析・分数階の書き方を、機能の節にする（文書 41 の CG4。意味と計算は [`crate::discrete`]）。
//!
//! `latex.ts` は、1 通りにしか読めない形（${}_aD_x^\alpha$・$\Delta^k$・$\int\dots d_qx$）を命令にして送る。$D^{1/2}f$・$I^\alpha f$・$D_qf$・$Ea_n$ のように、
//! 同じ字のスライダー・行列があるかもしれないものは、書いたままの文で届き、ここが名前を見て決める。読まない形なら、何も読まずに今までの読みに任せる

use super::*;
use crate::discrete::{self, delta, literal, reading, tex, tex_factor};

/// 微分・積分する文字とみなす添字（ほかの文字・数の添字は、始まりの点）
const MOVING: [&str; 8] = ["x", "y", "z", "t", "s", "u", "v", "w"];

/// 右肩の中の文字が、転置・共役の印か
fn is_mark(e: &Expr) -> bool {
    matches!(e, Expr::Var(n) if matches!(n.as_str(), "T" | "†" | "∗" | "c" | "Delta"))
}

/// 分数階の階数と読む右肩か: 整数でない数・ギリシャ文字など（$D$ は、文字ならどれでも。$I^nx$ は行列・電流のべきが多いので読まない）
fn is_order(letter: &str, e: &Expr) -> bool {
    if let Some(v) = literal(e) {
        return v.is_finite() && v.fract() != 0.0;
    }
    if is_mark(e) {
        return false;
    }
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    !vars.is_empty() && (letter == "D" || vars.iter().any(|v| matches!(v.as_str(), "alpha" | "beta" | "gamma" | "nu" | "mu" | "p" | "s")))
}

fn node(op: &str, var: &str, args: Vec<Expr>, body: Expr) -> Expr {
    Expr::Binder { op: op.into(), var: var.into(), args, body: Box::new(body) }
}

impl Parser<'_> {
    fn ahead(&self, k: usize) -> Option<&Tok> {
        self.toks.get(self.i + k).map(|t| &t.tok)
    }

    /// 利用者が決めた名前か
    fn own(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name) || discrete::taken(name) || self.is_bound(name, self.i)
    }

    /// 次の字句から、値が始まるか
    fn value_starts(&self) -> bool {
        matches!(self.peek(), Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Func(_) | Tok::Recip(..) | Tok::LParen | Tok::LBracket | Tok::Op(_))
    }

    /// `( 式 )`
    fn in_parens(&mut self) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, "'('")?;
        let e = self.expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(e)
    }

    /// 命令の掛かる中身: 直後の項（$\frac d{dx}$ と同じ）と、動く文字
    fn acted(&mut self, var: Option<String>) -> Result<(Expr, String), ParseError> {
        self.open_function_name();
        // D^{1/2}[x^2] の角括弧は、ガウス記号でなく中身のくくり（latex.ts は、後ろに何も無い [x] を `@gauss` で送る）
        let body = if *self.peek() == Tok::Op("gauss".into()) {
            self.next();
            self.in_parens()?
        } else {
            self.term()?
        };
        let var = var.unwrap_or_else(|| {
            let free: Vec<String> = {
                let mut v = Vec::new();
                body.collect_vars(&mut v);
                v.into_iter().filter(|v| !self.names.contains(v) && !crate::expand::is_slider(v)).collect()
            };
            let known = |v: &&String| matches!(v.as_str(), "x" | "t" | "s" | "u" | "y" | "z" | "r" | "v" | "w" | "theta");
            if free.iter().any(|v| v == "x") { "x".into() } else { free.iter().find(known).cloned().unwrap_or_else(|| "x".into()) }
        });
        Ok((body, var))
    }

    /// `@名前`（名前は読んだ後）。この機能の命令でなければ None
    pub(super) fn discrete_op(&mut self, name: &str, pos: usize) -> Result<Option<Expr>, ParseError> {
        match name {
            "findiff" | "backdiff" => {
                let order = self.in_parens()?;
                self.open_function_name();
                let body = self.term()?;
                let kind = if name == "findiff" { delta::Kind::Forward } else { delta::Kind::Backward };
                let made = delta::difference(kind, &order, &body, true).map_err(|message| ParseError { message, pos })?;
                if let Some(e) = made {
                    return Ok(Some(e));
                }
                // 座標の関数の Δ²u は、ラプラシアンを 2 回
                match literal(&order) {
                    Some(k) if k.fract() == 0.0 && (0.0..=4.0).contains(&k) && (name == "findiff" || k as i64 % 2 == 0) => {
                        delta::note_laplacian();
                        let times = if name == "findiff" { k as usize } else { k as usize / 2 };
                        // Δ²u(1, 1) は、2 回とも微分してから点を入れる
                        let mut e = body;
                        for _ in 0..times {
                            e = self.derivative(Expr::Op { op: "lap".into(), args: vec![e] });
                        }
                        Ok(Some(e))
                    }
                    _ => err("Δ・∇ の右上に階数を書いた差分は、番号 n, k の式か数列、1 点での値 Δ^k f(0) に使えます（変数 x の差分なら Δ_{x}^{k} と書いてください）", pos),
                }
            }
            "fracd" | "capd" | "glfd" | "fraci" => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                let var = if args.len() == 3 {
                    match args.pop() {
                        Some(Expr::Var(v)) => Some(v),
                        _ => return err("分数階の微分・積分をする変数は、文字 1 つで書いてください（{}_aD_x^α）", pos),
                    }
                } else {
                    None
                };
                let start = if args.len() == 2 { args.pop() } else { None };
                let (Some(order), true) = (args.pop(), args.is_empty()) else { return err("分数階の微分・積分の引数の数が違います", pos) };
                self.fractional(name, order, start, var).map(Some)
            }
            "qnum" | "qfact" | "qbinom" => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                if args.len() != if name == "qbinom" { 3 } else { 2 } {
                    return err("q 数の引数の数が違います", pos);
                }
                if name == "qbinom" {
                    reading(format!(r"\binom{{{}}}{{{}}}_{{{}}}\ \text{{を q 二項係数}}\ \frac{{[n]_q!}}{{[k]_q!\,[n-k]_q!}}\ \text{{と読みました}}", tex(&args[0]), tex(&args[1]), tex(&args[2])));
                    return Ok(Some(Expr::Op { op: name.into(), args }));
                }
                Ok(Some(self.after_q_number(args)))
            }
            "qint" => {
                self.expect(Tok::LParen, "@qint の後の '('")?;
                let Tok::Var(v) = self.next().tok else { return err("q 積分の変数は、d_q x のように文字 1 つで書いてください", pos) };
                self.expect(Tok::Comma, "','")?;
                let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                if args.len() != 3 {
                    return err("q 積分は ∫_0^a f(x) d_q x の形で、下と上の端を書いてください", pos);
                }
                let body = self.term()?;
                reading(format!(r"\int\dots d_q{}\ \text{{をジャクソン積分}}\ (1-q)a\sum_{{k\ge0}}q^kf(aq^k)\ \text{{と読みました}}", tex(&Expr::Var(v.clone()))));
                Ok(Some(node(name, &v, args, body)))
            }
            "tsint" => {
                self.expect(Tok::LParen, "@tsint の後の '('")?;
                let Tok::Var(v) = self.next().tok else { return err("時間尺度の積分の変数は、Δt のように文字 1 つで書いてください", pos) };
                self.expect(Tok::Comma, "','")?;
                let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                let body = self.term()?;
                reading(format!(r"\int\dots\Delta {}\ \text{{を、時間尺度}}\ \mathbb T\ \text{{の上の積分（離れた点では、次の点までの間を掛けた和）と読みました}}", tex(&Expr::Var(v.clone()))));
                Ok(Some(node(name, &v, args, body)))
            }
            _ => Ok(None),
        }
    }

    /// 分数階の微分・積分（階数と始まりの点は読んだ後）
    fn fractional(&mut self, op: &str, order: Expr, start: Option<Expr>, var: Option<String>) -> Result<Expr, ParseError> {
        let (body, var) = self.acted(var)?;
        let a = start.clone().unwrap_or(Expr::Num(0.0));
        let (o, s, v) = (tex(&order), tex(&a), tex(&Expr::Var(var.clone())));
        let word = match op {
            "capd" => r"カプートの分数階微分（先に微分してから、残りの階数だけ積分する）",
            "glfd" => r"グリュンワルト–レトニコフの分数階微分（差分の商の極限）",
            "fraci" => r"リーマン–リウヴィルの分数階積分",
            _ => r"リーマン–リウヴィルの分数階微分（残りの階数だけ積分してから、微分する）",
        };
        let note = if start.is_none() { r"\text{（書いていないので 0 としました）}" } else { "" };
        reading(format!(r"{v}\text{{ についての }}{o}\text{{ 階の{word}と読みました。始まりの点は}}\ a={s}{note}"));
        let node = node(op, &var, vec![order, a], body);
        Ok(self.derivative(node))
    }

    /// 名前の後ろの書き方（名前は読んだ後）。読まなければ、何も進めずに None
    pub(super) fn discrete_after(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let start = self.i;
        let out = match name {
            "D" | "I" if matches!(self.peek(), Tok::Caret | Tok::Sub) && !self.own(name) => self.operator_letter(name),
            // D_0^{1/2}（字句は D0）
            _ if self.peek() == &Tok::Caret && matches!(name.as_bytes(), [b'D' | b'I', d @ ..] if !d.is_empty() && d.len() < 4 && d.iter().all(u8::is_ascii_digit)) && !self.own(name) && !self.own(&name[..1]) => {
                let at = Expr::Num(name[1..].parse().unwrap_or(0.0));
                self.with_order(&name[..1], Some(at), None)
            }
            "E" if !self.own(name) => self.shift_operator(),
            "sigma" | "mu" | "rho" if self.peek() == &Tok::LParen && discrete::scale_row().is_some() && !self.own(name) => self.jump(name),
            _ if self.peek() == &Tok::Caret && self.ahead(1) == Some(&Tok::LParen) && self.names.iter().any(|n| n == name) => self.delta_derivative(name),
            _ => return Ok(None),
        };
        match out {
            Ok(Some(e)) => Ok(Some(e)),
            Ok(None) => {
                self.i = start;
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }

    /// `D^(α) 項`・`D_(a)^(α) 項`・`D_(q) 項`・`I^(α) 項`
    fn operator_letter(&mut self, letter: &str) -> Result<Option<Expr>, ParseError> {
        let mut start = None;
        let mut var = None;
        if *self.peek() == Tok::Sub {
            self.next();
            // 読めない添字（D_f・D_{\mathbf u}）は、今までの読みへ
            let Ok(sub) = self.in_parens() else { return Ok(None) };
            if letter == "D" && *self.peek() != Tok::Caret || matches!(&sub, Expr::Var(n) if n.starts_with('q')) {
                return self.q_derivative(sub);
            }
            match &sub {
                Expr::Var(v) if MOVING.contains(&v.as_str()) => var = Some(v.clone()),
                Expr::Tuple(_) | Expr::Matrix { .. } => return Ok(None),
                _ => start = Some(sub),
            }
        }
        self.with_order(letter, start, var)
    }

    /// `^(α) 項`
    fn with_order(&mut self, letter: &str, start: Option<Expr>, var: Option<String>) -> Result<Option<Expr>, ParseError> {
        if *self.peek() != Tok::Caret {
            return Ok(None);
        }
        self.next();
        let order = if *self.peek() == Tok::LParen { self.in_parens() } else { self.primary() };
        let Ok(order) = order else { return Ok(None) };
        if !is_order(letter, &order) || !self.value_starts() {
            return Ok(None);
        }
        // 行列の D^{1/2}A・I^α A は、行列の計算のまま
        let here = self.i;
        let body = if matches!(self.peek(), Tok::Op(_)) { Ok(Expr::Num(1.0)) } else { self.unary() };
        self.i = here;
        let Ok(body) = body else { return Ok(None) };
        if !matches!(&body, Expr::Var(n) if self.names.contains(n) && !crate::expand::is_factor_name(n)) && crate::views::matrix_language::may_be_matrix(&body) {
            return Ok(None);
        }
        self.fractional(if letter == "D" { "fracd" } else { "fraci" }, order, start, var).map(Some)
    }

    /// `D_(q)` の後（添字は読んだ後）: q という名前か、整数でない数の添字なら q 微分。中身が q の関数なら、q についての微分なので読まない
    fn q_derivative(&mut self, q: Expr) -> Result<Option<Expr>, ParseError> {
        let named = matches!(&q, Expr::Var(n) if n == "q" || n.starts_with('q') && n[1..].bytes().all(|b| b.is_ascii_digit()));
        if !named && !literal(&q).is_some_and(|v| v.fract() != 0.0) {
            return Ok(None);
        }
        // D_q^2 f は 2 回
        let mut times = 1;
        if *self.peek() == Tok::Caret {
            self.next();
            let order = if *self.peek() == Tok::LParen { self.in_parens()? } else { self.primary()? };
            match literal(&order) {
                Some(k) if k.fract() == 0.0 && (1.0..=8.0).contains(&k) => times = k as usize,
                _ => return Ok(None),
            }
        }
        if !self.value_starts() {
            return Ok(None);
        }
        let (body, var) = self.acted(None)?;
        if let Expr::Var(n) = &q {
            if body.uses_var(n) && !crate::expand::is_slider(n) && !matches!(&body, Expr::Binder { op, .. } if op == "qdiff") {
                return Ok(None);
            }
        }
        let (qt, v) = (tex_factor(&q), tex(&Expr::Var(var.clone())));
        reading(format!(r"D_{{{qt}}}f\ \text{{を q 微分}}\ \frac{{f({qt}{v})-f({v})}}{{({qt}-1){v}}}\ \text{{と読みました}}"));
        let made = (0..times).fold(body, |b, _| node("qdiff", &var, vec![q.clone()], b));
        // D_q f(2) は、q 微分してから 2 を入れた値
        Ok(Some(if times == 1 { self.derivative(made) } else { made }))
    }

    /// `E a_(n)`・`E^(2)f(n)`: 番号をずらす。相手が数列・番号の関数でなければ読まない
    fn shift_operator(&mut self) -> Result<Option<Expr>, ParseError> {
        let pos = self.pos();
        let order = if *self.peek() == Tok::Caret {
            self.next();
            let e = if *self.peek() == Tok::LParen { self.in_parens() } else { self.primary() };
            let Ok(e) = e else { return Ok(None) };
            e
        } else {
            Expr::Num(1.0)
        };
        // 相手は、数列の項 a_(n)・a5 か、決めた関数の呼び出し f(n)
        let target = matches!((self.ahead(0), self.ahead(1)), (Some(Tok::Var(_)), Some(Tok::Sub)))
            || matches!(self.ahead(0), Some(Tok::Var(n)) if delta::numbered(&Expr::Var(n.clone())).is_some())
            || matches!((self.ahead(0), self.ahead(1)), (Some(Tok::Var(n)), Some(Tok::LParen)) if self.names.contains(n) && !crate::expand::is_factor_name(n));
        if !target || is_mark(&order) {
            return Ok(None);
        }
        let body = self.unary()?;
        let fits = matches!(body, Expr::Index { .. } | Expr::Apply { primes: 0, .. } | Expr::Var(_));
        match delta::subject(&body, false) {
            Ok(Some(s)) if fits => delta::apply(delta::Kind::Shift, &order, &body, &s).map(Some).map_err(|message| ParseError { message, pos }),
            _ => Ok(None),
        }
    }

    /// 時間尺度の次の点 $\sigma(t)$・前の点 $\rho(t)$・間 $\mu(t)$
    fn jump(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let t = self.in_parens()?;
        let (op, word) = match name {
            "sigma" => ("tsnext", r"\sigma(t)\ \text{を、時間尺度}\ \mathbb T\ \text{の次の点と読みました}"),
            "rho" => ("tsprev", r"\rho(t)\ \text{を、時間尺度}\ \mathbb T\ \text{の前の点と読みました}"),
            _ => ("tsgrain", r"\mu(t)\ \text{を、時間尺度}\ \mathbb T\ \text{の次の点までの間}\ \sigma(t)-t\ \text{と読みました}"),
        };
        reading(word.into());
        Ok(Some(Expr::Op { op: op.into(), args: vec![t] }))
    }

    /// $f^\Delta(t)$: `f^({Delta})(t)`・`f^(@lap)(t)`
    fn delta_derivative(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let sign = matches!(self.ahead(2), Some(Tok::Var(d)) if d == "Delta") || matches!(self.ahead(2), Some(Tok::Op(d)) if d == "lap");
        if !sign || self.ahead(3) != Some(&Tok::RParen) || crate::expand::is_slider("Delta") || crate::expand::is_factor_name(name) {
            return Ok(None);
        }
        self.i += 4;
        let at = if *self.peek() == Tok::LParen { self.in_parens()? } else { Expr::Var("t".into()) };
        reading(format!(r"{f}^\Delta\ \text{{を、時間尺度}}\ \mathbb T\ \text{{の微分}}\ \frac{{{f}(\sigma(t))-{f}(t)}}{{\sigma(t)-t}}\ \text{{（右に点が続く所では}}\ {f}'(t)\text{{）と読みました}}", f = tex(&Expr::Var(name.into()))));
        let t = "t′";
        let call = Expr::Apply { name: name.into(), primes: 0, args: vec![Expr::Var(t.into())] };
        Ok(Some(node("tsdiff", t, vec![at], call)))
    }

    /// `@class(n,q)` の値: q 数 $[n]_q$（下付きが q という名前で、関係の名前でないとき）。`@class` は読んだ後
    pub(super) fn q_number(&mut self) -> Result<Option<Expr>, ParseError> {
        let start = self.i;
        if *self.peek() != Tok::LParen {
            return Ok(None);
        }
        self.next();
        let read = self.args_until(Tok::RParen, "閉じ括弧 ')'");
        match read {
            Ok(args) if matches!(args.as_slice(), [_, Expr::Var(q)] if q == "q") && !self.rels.iter().any(|r| r == "q") => Ok(Some(self.after_q_number(args))),
            _ => {
                self.i = start;
                Ok(None)
            }
        }
    }

    /// $[n]_q$ の後の $!$
    fn after_q_number(&mut self, args: Vec<Expr>) -> Expr {
        let (n, q) = (tex(&args[0]), tex_factor(&args[1]));
        let factorial = *self.peek() == Tok::Bang && !matches!((self.ahead(1), self.toks.get(self.i + 1)), (Some(Tok::Bang), Some(t)) if t.pos == self.pos() + 1);
        reading(format!(r"\left[{n}\right]_{{{q}}}\ \text{{を q 数}}\ \frac{{1-{q}^{{{n}}}}}{{1-{q}}}\ \text{{と読みました}}"));
        if factorial {
            self.next();
            return Expr::Op { op: "qfact".into(), args };
        }
        Expr::Op { op: "qnum".into(), args }
    }

    /// `Δ 項`・`∇ 項`（項は読んだ後）: 番号の式・数列なら差分。座標の関数なら None
    pub(super) fn difference_or_field(&mut self, name: &str, body: &Expr, pos: usize) -> Result<Option<Expr>, ParseError> {
        let kind = match name {
            "lap" => delta::Kind::Forward,
            "grad" => delta::Kind::Backward,
            _ => return Ok(None),
        };
        // Σ の番号の i は、まだ虚数単位の字。Σ を読み終わったところで差分にする（difference_of_index）
        let made = delta::difference(kind, &Expr::Num(1.0), body, false).map_err(|message| ParseError { message, pos })?;
        if made.is_none() && name == "lap" && ["x", "y", "z"].iter().any(|v| body.uses_var(v)) && !matches!(body, Expr::Var(_)) {
            delta::note_laplacian();
        }
        Ok(made)
    }

    /// 下降階乗 `^(@under(k))`・上昇階乗 `^(@over(k))`
    pub(super) fn factorial_power(&mut self, base: &Expr) -> Result<Option<Expr>, ParseError> {
        let falling = match (self.ahead(0), self.ahead(1), self.ahead(2)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Op(o))) if o == "under" => true,
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Op(o))) if o == "over" => false,
            _ => return Ok(None),
        };
        let pos = self.pos();
        self.i += 3;
        let k = self.in_parens()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        // f^{\underline k}(x) は、値 f(x) の下降階乗
        let base = match base {
            Expr::Var(n) if self.names.contains(n) && !crate::expand::is_factor_name(n) && *self.peek() == Tok::LParen => {
                self.next();
                Expr::Apply { name: n.clone(), primes: 0, args: self.args_until(Tok::RParen, "閉じ括弧 ')'")? }
            }
            b => b.clone(),
        };
        delta::factorial_power(base, k, falling).map(Some).map_err(|message| ParseError { message, pos })
    }
}
