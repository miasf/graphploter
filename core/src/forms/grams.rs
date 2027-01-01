//! 数のベクトルの外積の大きさと内積（検算 q12）: $|a\wedge b|$・$\lVert a\wedge b\wedge c\rVert$・$\langle a\wedge b,c\wedge d\rangle$。
//!
//! 平面・空間の 2 本の $a\wedge b$ は [`Book::vectors`] が $a\times b$ に直すが、4 次元からと 3 本からは、値が数でもベクトルでもない。
//! ここでは成分（小行列式）を作り、大きさを $\sqrt{\sum_I c_I^2}$、内積を $\sum_Ic_Id_I$ の文にする（$e_I$ が正規直交。グラムの行列式と同じ値）。
//! 中が数のベクトルの外積の和でなければ、何もしない（命題の $p\wedge q$・微分形式の ⟨α,β⟩ は、今までの道）。

use fieldnum::trees::CollectTree as _;
use super::read::{Book, Text, DEEP};
use super::{Coord, Form};
use crate::functions::Func;
use crate::parser::Tok;

impl Book<'_> {
    /// 最初に見つけた大きさか内積を、数の式に書き直した文（無ければ None）
    pub(super) fn grams(&self, source: &str) -> Option<String> {
        let t = Text::read(source)?;
        let mut out = String::new();
        let (mut from, mut k) = (0, 0);
        while k < t.toks.len() {
            let Some((value, end)) = self.gram(&t, k) else {
                k += 1;
                continue;
            };
            out.extend(&t.chars[from..t.toks[k].pos]);
            out.push_str(&format!("({value})"));
            // 閉じ括弧のすぐ後ろから
            from = t.toks[end].pos + 1;
            k = end + 1;
        }
        (from > 0).then(|| {
            out.extend(&t.chars[from..]);
            out
        })
    }

    /// 字句 k から始まる大きさか内積の値の文と、その閉じ括弧
    fn gram(&self, t: &Text, k: usize) -> Option<(String, usize)> {
        let single = match t.tok(k)? {
            Tok::Func(Func::Abs) => true,
            Tok::Op(o) if o == "norm" => true,
            Tok::Op(o) if o == "dot" => false,
            _ => return None,
        };
        let end = t.close(k + 1).filter(|_| t.tok(k + 1) == Some(&Tok::LParen))?;
        // 計量の名前つきの ⟨,⟩_h・‖‖_h
        if t.tok(end + 1) == Some(&Tok::Sub) {
            return None;
        }
        let parts: Vec<(Form, usize)> = t.split(k + 2, end, &Tok::Comma).into_iter().map(|(a, b)| self.blade(t, a, b, 0)).collect::<Option<_>>()?;
        let paired = |f: &Form, g: &Form| {
            let sum: Vec<String> = f.terms.iter().filter_map(|(key, c)| Some(format!("({c})*({})", g.terms.get(key)?))).collect();
            if sum.is_empty() { "0".to_string() } else { sum.join("+") }
        };
        match (&parts[..], single) {
            // 平面・空間の 2 本は、今までの外積の道（図もそのまま）
            ([(f, n)], true) if *n > 3 || f.degree > 2 => Some((format!("sqrt({})", paired(f, f)), end)),
            // 空間の 2 本どうしは、a×b の内積。平面の a∧b は数なので、ここで
            ([(f, n), (g, m)], false) if n == m && f.degree == g.degree && (*n != 3 || f.degree > 2) => Some((paired(f, g), end)),
            _ => None,
        }
    }

    /// 字句 a..b が、数のベクトル 2 本以上の外積の和なら、その成分（座標は番号）と空間の次元
    fn blade(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<(Form, usize)> {
        if a >= b || depth >= DEEP {
            return None;
        }
        let mut out: Option<(Form, usize)> = None;
        for (minus, p, q) in t.terms(a, b) {
            let (f, n) = self.wedge_chain(t, p, q, depth)?;
            let f = if minus { f.scaled("-1") } else { f };
            out = Some(match out {
                None => (f, n),
                Some((o, m)) if m == n && o.degree == f.degree => (o.plus(f).ok()?, n),
                Some(_) => return None,
            });
        }
        out
    }

    fn wedge_chain(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<(Form, usize)> {
        let parts = t.split(a, b, &Tok::Sym('∧'));
        if let [(p, q)] = parts[..] {
            // (a∧b) と、外積を決めた名前 B=a∧b
            if t.tok(p) == Some(&Tok::LParen) && t.close(p) == Some(q - 1) {
                return self.blade(t, p + 1, q - 1, depth + 1);
            }
            let (args, right) = t.var(p).filter(|v| q == p + 1 && !self.params.contains_key(*v)).and_then(|v| self.sides(v))?;
            let r = Text::read(right).filter(|_| args.is_empty() && right.contains('∧'))?;
            return self.blade(&r, 0, r.toks.len(), depth + 1);
        }
        let mut out: Option<(Form, usize)> = None;
        for (p, q) in parts {
            let v = self.arrow(t, p, q, depth).filter(|v| v.args.is_none() && !v.basis)?;
            let n = v.comps.len();
            let terms = v.comps.into_iter().enumerate().filter(|(_, c)| c.trim() != "0").map(|(i, c)| (vec![Coord::named(&format!("x{}", i + 1))], c)).collect_tree();
            let one = Form { degree: 1, terms, ..Default::default() };
            out = Some(match out {
                None => (one, n),
                Some((o, m)) if m == n => (o.wedge(&one).ok()?, n),
                Some(_) => return None,
            });
        }
        out
    }
}
