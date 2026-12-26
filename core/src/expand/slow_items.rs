//! 成分が積分・極限・上限の行列（グラム行列 $G_{ij}=\int_0^1r_i(t)r_j(t)\,dt$ など）の成分を、1 つずつ求めて覚える。
//!
//! - 同じ式の成分は 1 回だけ。積の順だけが違うもの（$r_ir_j$ と $r_jr_i$）も同じ式と見るので、対称な行列は半分で済む
//! - 大きさに上限は付けない。1 回の頼みの持ち時間（[`crate::timing`]）を過ぎたら、途中と知らせて、次の頼みで続きから進む

use std::collections::HashMap;

use super::Expander;
use crate::parser::{BinOp, Expr};

/// 1 つの値に時間のかかる命令（積分・極限・上限）を使うか
pub(crate) fn slow(e: &Expr) -> bool {
    let heavy = |op: &str| op.contains("int") || op.contains("lim") || matches!(op, "sup" | "inf" | "argmax" | "argmin");
    match e {
        Expr::Binder { op, args, body, .. } => heavy(op) || slow(body) || args.iter().any(slow),
        Expr::Op { op, args } => heavy(op) || args.iter().any(slow),
        Expr::Neg(a) => slow(a),
        Expr::Bin(_, a, b) => slow(a) || slow(b),
        Expr::Call(_, args) | Expr::Apply { args, .. } => args.iter().any(slow),
        _ => false,
    }
}

/// 式の文。積・和の並びの順をそろえる（値が数の式だけ。行列の積は順で変わる）
fn sorted(e: &Expr) -> String {
    fn parts<'e>(e: &'e Expr, op: BinOp, out: &mut Vec<&'e Expr>) {
        match e {
            Expr::Bin(o, a, b) if *o == op => {
                parts(a, op, out);
                parts(b, op, out);
            }
            e => out.push(e),
        }
    }
    match e {
        Expr::Bin(op @ (BinOp::Mul | BinOp::Add), ..) => {
            let mut list = Vec::new();
            parts(e, *op, &mut list);
            let mut texts: Vec<String> = list.into_iter().map(sorted).collect();
            texts.sort();
            format!("{op:?}[{}]", texts.join("; "))
        }
        Expr::Binder { op, var, args, body } => format!("{op} {var} {args:?} {}", sorted(body)),
        Expr::Neg(a) => format!("-({})", sorted(a)),
        e => format!("{e:?}"),
    }
}

/// 同じ値の成分に付ける鍵
pub(crate) fn key(e: &Expr) -> String {
    if crate::views::matrix_language::may_be_matrix(e) { format!("{e:?}") } else { sorted(e) }
}

impl Expander<'_> {
    /// 時間のかかる成分のある行列の、開いた成分。そうでなければ None
    pub(super) fn slow_items(&mut self, items: &[Expr]) -> Option<Result<Vec<Expr>, String>> {
        use crate::timing::{self, Resumed};
        if items.len() < 2 || !items.iter().any(slow) {
            return None;
        }
        // 極限を探す点ごとの値などは、覚えない
        if self.probing_limit || self.limit_sample_depth > 0 {
            return None;
        }
        // 式ごとの値と、値になって消えたスライダー
        type Found = HashMap<String, (Expr, Vec<String>)>;
        let name = timing::digest(&[&"slow items", &items, self.params, self.defs]);
        let (mut found, job) = match timing::resume::<Found>(&name) {
            Resumed::Done(v) => (v, None),
            Resumed::Paused(v) => (v, None),
            Resumed::Continue(v) => (v.unwrap_or_default(), Some(timing::job())),
        };
        let keys: Vec<String> = items.iter().map(key).collect();
        let mut late = false;
        let mut fresh = false;
        for (e, k) in items.iter().zip(&keys) {
            if found.contains_key(k) {
                continue;
            }
            let Some(job) = &job else {
                late = true;
                break;
            };
            // 1 回の頼みで、少なくとも 1 つは進める
            if fresh && job.out_of_time() {
                late = true;
                break;
            }
            let v = match self.scalar(e) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            fresh = true;
            let mut names = Vec::new();
            v.collect_vars(&mut names);
            names.retain(|n| self.params.contains_key(n));
            // 文字の残らない成分は、ここで数にする（行列式などの式の中で、何度も積分しないように）
            let v = match self.constant_value(&v) {
                Some(c) if c.im == 0.0 && slow_value(&v) => Expr::Num(c.re),
                _ => {
                    names.clear();
                    v
                }
            };
            found.insert(k.clone(), (v, names));
        }
        let out = keys.iter().map(|k| match found.get(k) {
            Some((v, names)) => {
                super::note_params(names);
                v.clone()
            }
            None => Expr::Num(f64::NAN),
        });
        let out: Vec<Expr> = out.collect();
        if late {
            let done = keys.iter().filter(|k| found.contains_key(*k)).count();
            timing::note_unfinished(&format!("行列の成分 {done} / {} 個まで", keys.len()));
        }
        timing::save(&name, found, !late);
        Some(Ok(out))
    }
}

/// 数にしておくと後が速い値（もう数の式なら、書いた形のまま）
fn slow_value(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => false,
        Expr::Neg(a) => slow_value(a),
        Expr::Bin(BinOp::Div, a, b) => slow_value(a) || slow_value(b),
        _ => true,
    }
}
