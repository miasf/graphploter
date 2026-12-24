//! 漸化式の数列の、番号の決まった項 $a_{34}$ を、分数のまま計算する（誤った真偽の直し 1 の A5）。
//! 展開（`expand.rs`）が返す項は f64 なので、$3^{34}$ のような大きい値も $6!$ のような小さい値も、正確な値とは限らない。
//!
//! - 初項と漸化式から分数で計算できれば、その値
//! - 根号などが入って分数にならない項・桁が増えすぎる項は、f64 の値の近くの数とだけ読む。幅は、初項を少し動かしたときの変わり方から決める

use super::*;
use crate::expand;

/// さかのぼる項の数・分数の桁（ビット）・書き並べる和の項の数の上限
const BACK: i64 = 2000;
const BITS: usize = 20_000;
const UNROLL: i64 = 300;

/// 近くの数とだけ読む項の名前の頭
pub(super) const SOFT: char = '≈';

/// 番号の式 1 つでは決まらない数列か
fn steps(name: &str) -> bool {
    expand::seq_def(name).is_some() && expand::current_defs().seq(name).is_some_and(|s| s.explicit().is_none())
}

fn uses_steps(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Index { name, .. } if steps(name)));
        None
    });
    found.get()
}

impl Builder {
    /// 式の中の、漸化式の項を正確な値に替える
    pub(super) fn with_terms(&mut self, e: Expr) -> R<Expr> {
        if !uses_steps(&e) {
            return Ok(e);
        }
        let e = self.unrolled(&e)?;
        let found = std::cell::RefCell::new(Vec::<(String, Expr)>::new());
        e.rewrite(&|x| {
            if let Expr::Index { name, index } = x {
                let one = (name.clone(), (**index).clone());
                if steps(name) && !found.borrow().contains(&one) {
                    found.borrow_mut().push(one);
                }
            }
            None
        });
        let mut values = Vec::new();
        for (name, index) in found.into_inner() {
            let Some(k) = self.number(&index).and_then(|k| num::as_int(&k)).and_then(|k| i64::try_from(k).ok()) else { continue };
            if let Some(v) = self.term_at(&name, k) {
                values.push((name, index, v));
            }
        }
        Ok(e.rewrite(&|x| {
            let Expr::Index { name, index } = x else { return None };
            values.iter().find(|(n, i, _)| n == name && *i == **index).map(|v| v.2.clone())
        }))
    }

    /// 項を含む Σ・Π を書き並べる。長すぎれば決められない
    fn unrolled(&mut self, e: &Expr) -> R<Expr> {
        let found = std::cell::RefCell::new(Vec::<Expr>::new());
        e.rewrite(&|x| match x {
            Expr::Binder { op, args, body, .. } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 && uses_steps(body) => {
                found.borrow_mut().push(x.clone());
                Some(x.clone())
            }
            _ => None,
        });
        let mut made = Vec::new();
        for b in found.into_inner() {
            let Expr::Binder { op, var, args, body } = &b else { continue };
            let mut end = |k: usize| self.number(&args[k]).and_then(|v| num::as_int(&v)).and_then(|v| i64::try_from(v).ok());
            // 番号が量化の変数で動く和・無限和は、そのまま
            let (Some(lo), Some(hi)) = (end(0), end(1)) else { continue };
            if hi.saturating_sub(lo) >= UNROLL {
                return Err(No::Unknown);
            }
            let (op, unit) = if op == "sum" { (BinOp::Add, 0.0) } else { (BinOp::Mul, 1.0) };
            let mut row: Vec<Expr> = Vec::new();
            for k in lo..=hi {
                row.push(self.unrolled(&body.substitute(&|v| (v == var).then(|| Expr::Num(k as f64))))?);
            }
            // 深くならないように、2 つずつ
            while row.len() > 1 {
                row = row.chunks(2).map(|p| if let [a, b] = p { Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone())) } else { p[0].clone() }).collect();
            }
            made.push((b.clone(), row.pop().unwrap_or(Expr::Num(unit))));
        }
        Ok(if made.is_empty() { e.clone() } else { e.rewrite(&|x| made.iter().find(|(b, _)| b == x).map(|m| m.1.clone())) })
    }

    /// 項の式。展開が数を返す項だけ（初項そのものなどは、今までの読み方で）
    fn term_at(&mut self, name: &str, k: i64) -> Option<Expr> {
        let read = |params: &Params| match expand::expand_exactly(&Expr::Index { name: name.into(), index: Box::new(Expr::Num(k as f64)) }, params).0 {
            Ok(Expr::Num(v)) if v.is_finite() => Some(v),
            _ => None,
        };
        let v = read(&self.params)?;
        if let Some(r) = self.exact_term(name, k) {
            return Some(crate::judge::literal::written(&r));
        }
        let mut gap = 1e-12 * (1.0 + v.abs());
        if let Some(first) = expand::first_term(name, &self.params).map(|k| format!("{name}{k}")) {
            let mut moved = self.params.clone();
            if let Some(p) = moved.get_mut(&first) {
                p.re += 1e-10 * (1.0 + p.re.abs());
            }
            gap += (read(&moved)? - v).abs();
        }
        let key = format!("{SOFT}{name}{k}");
        self.soft.entry(key.clone()).or_insert((v - gap, v + gap, None));
        // 展開が名前を知っているように
        self.params.insert(key.clone(), num_complex::Complex64::new(v, 0.0));
        Some(Expr::Var(key))
    }

    /// 近くの数とだけ分かっている項の変数（同じ項なら同じ変数）
    pub(super) fn soft_term(&mut self, key: &str) -> R<Cases> {
        let (lo, hi, at) = *self.soft.get(key).ok_or(No::Unknown)?;
        if let Some(t) = at {
            return Ok(Self::one(Fr::var(t)));
        }
        let v = self.near(lo, hi)?;
        let made = self.live.last().map(|a| a.var);
        if let Some(s) = self.soft.get_mut(key) {
            s.2 = made;
        }
        Ok(v)
    }

    /// 分数で計算した項
    fn exact_term(&mut self, name: &str, k: i64) -> Option<Rat> {
        let key = (name.to_string(), k);
        if let Some(v) = self.terms.get(&key) {
            return v.clone();
        }
        // 自分自身に戻る定義で止まるように
        self.terms.insert(key.clone(), None);
        // 小さい番号から順に（さかのぼりが深くならないように）
        let from = expand::first_term(name, &self.params).unwrap_or(k);
        if k.saturating_sub(from) > BACK {
            return None;
        }
        for j in from..k {
            self.exact_term(name, j);
        }
        let v = self.one_term(name, k).filter(|r| {
            let size = |t: String| t.len() * 10 / 3;
            size(r.numerator().to_string()).max(size(r.denominator().to_string())) <= BITS
        });
        self.terms.insert(key, v.clone());
        v
    }

    fn one_term(&mut self, name: &str, k: i64) -> Option<Rat> {
        if let Some(c) = self.params.get(&format!("{name}{k}")) {
            return if c.im == 0.0 { crate::judge::literal::exact(c.re) } else { None };
        }
        let defs = expand::current_defs();
        if let Some(e) = defs.coordinate_start(name, k) {
            return self.number(&e.clone());
        }
        let (var, n, body, _) = defs.seq(name)?.rule_at(k)?;
        let body = body.substitute(&|v| (v == var).then(|| Expr::Num(n as f64)));
        let found = std::cell::RefCell::new(Vec::<(String, Expr)>::new());
        body.rewrite(&|x| {
            if let Expr::Index { name, index } = x {
                found.borrow_mut().push((name.clone(), (**index).clone()));
            }
            None
        });
        let mut values = Vec::new();
        for (other, index) in found.into_inner() {
            let j = i64::try_from(num::as_int(&self.number(&index)?)?).ok()?;
            // 前の項だけを使う（後ろの項を使う定義は、さかのぼる深さが決まらない）
            if other == name && j >= k {
                return None;
            }
            values.push((other.clone(), index, self.exact_term(&other, j)?));
        }
        let e = body.rewrite(&|x| {
            let Expr::Index { name, index } = x else { return None };
            values.iter().find(|(n, i, _)| n == name && *i == **index).map(|v| crate::judge::literal::written(&v.2))
        });
        self.number(&e)
    }
}
