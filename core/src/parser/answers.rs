//! 文の中に書いた、方程式の解の並び: $x^2-3x+2=0\Leftrightarrow x=1,2$・$x^2+x-1=0\Leftrightarrow x=\frac{-1\pm\sqrt5}2$。
//!
//! - `x=1,2`（⇔・⇒ のある文で、値だけを並べたもの）は $x=1\lor x=2$
//! - 片側だけの複号 $x=a\pm b$ は $x=a+b\lor x=a-b$、両側の複号 $(a\pm b)^2=a^2\pm2ab+b^2$ は、上の符号どうし・下の符号どうしの両方（複号同順）

use super::*;

impl Parser<'_> {
    /// 等式の鎖 `chain` を読んだ後: 続く値の並びと複号を開いた文
    pub(super) fn answers(&mut self, chain: Chain) -> Result<Formula, ParseError> {
        let arrows = self.toks.iter().any(|t| matches!(t.tok, Tok::Sym('⇔' | '⇒' | '⇐')));
        let mut all = vec![chain];
        let unknown = matches!(all[0].exprs.as_slice(), [Expr::Var(_) | Expr::Tuple(_), _]) && all[0].rels == [Rel::Eq];
        while arrows && unknown && *self.peek() == Tok::Comma {
            let from = self.i;
            self.next();
            let pos = self.pos();
            let value = self.expr().ok().filter(|_| matches!(self.peek(), Tok::Eof | Tok::RParen | Tok::Comma) || matches!(self.sym(), Some('⇔' | '⇒' | '⇐' | '∧' | '∨')));
            let Some(value) = value else {
                self.i = from;
                break;
            };
            all.push(Chain { exprs: vec![all[0].exprs[0].clone(), value], rels: vec![Rel::Eq], pos: vec![all[0].pos[0], pos] });
        }
        let joined = arrows || self.toks.iter().any(|t| matches!(&t.tok, Tok::Sym('∧' | '∨')) || matches!(&t.tok, Tok::Op(n) if matches!(n.as_str(), "forall" | "exists" | "unique")));
        let mut cases: Vec<Formula> = Vec::new();
        for c in all {
            match c.exprs.iter().filter(|e| doubled(e)).count() {
                0 => cases.push(crate::expand::extremum::condition(&c).unwrap_or(Formula::Chain(c))),
                _ if !joined => cases.push(Formula::Chain(c)),
                1 if c.rels == [Rel::Eq] => cases.extend([signed(&c, false), signed(&c, true)]),
                1 => cases.push(Formula::Chain(c)),
                _ => cases.push(Formula::And(vec![signed(&c, false), signed(&c, true)])),
            }
        }
        Ok(if cases.len() == 1 { cases.remove(0) } else { Formula::Or(cases) })
    }
}

/// 複号のある式か
fn doubled(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Op { op, .. } if op == "pm" || op == "mp"));
        None
    });
    found.get()
}

/// 複号の上（`lower` なら下）の符号を取った等式
fn signed(c: &Chain, lower: bool) -> Formula {
    fn pick(e: &Expr, lower: bool) -> Expr {
        e.rewrite(&|x| {
            let Expr::Op { op, args } = x else { return None };
            let minus = match op.as_str() {
                "pm" => lower,
                "mp" => !lower,
                _ => return None,
            };
            match args.as_slice() {
                [a] => Some(if minus { Expr::Neg(Box::new(pick(a, lower))) } else { pick(a, lower) }),
                [a, b] => Some(Expr::Bin(if minus { BinOp::Sub } else { BinOp::Add }, Box::new(pick(a, lower)), Box::new(pick(b, lower)))),
                _ => None,
            }
        })
    }
    Formula::Chain(Chain { exprs: c.exprs.iter().map(|e| pick(e, lower)).collect(), rels: c.rels.clone(), pos: c.pos.clone() })
}
