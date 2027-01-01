//! 1 つの変数だけを何度も変えて計算する式の、その変数によらない重い部分を先に 1 回だけ計算する（`docs/perf/frames.md`）。
//!
//! 二分法で $t$ を詰める所（[`crate::sweep`]）は、同じ点の列で $t$ だけを 50 回変える。$t$ によらない根・べき・関数の値も
//! そのたびに計算し直していた。命令の列を 2 つに分ける: 先に計算する値の組と、それを変数として受け取る残り。
//! 命令の順は変えないので、先の値が全部有限な実数なら、残りの値はもとの式を実数で計算した値と同じ。

use super::{BinOp, Builder, Code, Op, Program, ProgramSet};

/// 1 つの命令が、先に計算する価値のある重さか（四則と小さい整数べきは、列の受け渡しと変わらない）
fn heavy(ops: &[Op], op: &Op) -> bool {
    match op {
        Op::Const(_) | Op::Var(_) | Op::Neg(_) => false,
        Op::Bin(BinOp::Pow, _, b) => !matches!(ops[*b], Op::Const(e) if e.im == 0.0 && e.re.fract() == 0.0 && e.re.abs() <= 1024.0),
        Op::Bin(..) => false,
        _ => true,
    }
}

fn arguments(op: &Op) -> Vec<usize> {
    match op {
        Op::Const(_) | Op::Var(_) => Vec::new(),
        Op::Neg(a) | Op::Call1(_, a) => vec![*a],
        Op::Bin(_, a, b) | Op::Call2(_, a, b) => vec![*a, *b],
        Op::CallN(_, v) | Op::Limit(_, v) | Op::Sweep(_, v) | Op::Root(_, v) => v.clone(),
    }
}

impl Program {
    /// 変数 `k` によらない重い値の組と、その値を後ろの変数に受け取る残りの式。重い部分が無い式・特殊関数の代理のある式・
    /// 複素数でだけ計算する式は None
    pub(crate) fn split_early(&self, k: usize) -> Option<(ProgramSet, Program)> {
        let c = &self.code;
        if !c.try_real || !c.proxies.is_empty() {
            return None;
        }
        let n = c.ops.len();
        let (mut moves, mut weight) = (vec![false; n], vec![false; n]);
        for (i, op) in c.ops.iter().enumerate() {
            let args = arguments(op);
            moves[i] = matches!(op, Op::Var(v) if *v == k) || args.iter().any(|&a| moves[a]);
            weight[i] = heavy(&c.ops, op) || args.iter().any(|&a| weight[a]);
        }
        let mut wanted = vec![false; n];
        for (i, op) in c.ops.iter().enumerate().filter(|(i, _)| moves[*i]) {
            debug_assert!(moves[i]);
            arguments(op).into_iter().filter(|&a| !moves[a] && weight[a]).for_each(|a| wanted[a] = true);
        }
        let first: Vec<usize> = (0..n).filter(|&i| wanted[i]).collect();
        if first.is_empty() {
            return None;
        }
        let mut b = Builder::like(c);
        let at = b.append_code(c, &Op::Var);
        let early = ProgramSet { code: Code::new(b, first.iter().map(|&i| at[i]).collect()), nvars: self.vars.len() };
        let mut ops = c.ops.clone();
        let mut vars = self.vars.clone();
        for (j, &i) in first.iter().enumerate() {
            ops[i] = Op::Var(self.vars.len() + j);
            vars.push(format!("#early{j}"));
        }
        let mut b = Builder::like(c);
        let at = b.append(&ops, &Op::Var);
        let rest = Program { code: Code::new(b, c.outs.iter().map(|&o| at[o]).collect()), vars, used_params: self.used_params.clone() };
        Some((early, rest))
    }
}

/// 値の組を、点ごとの並びから値ごとの列に。有限でない値があれば None
pub(crate) fn columns(set: &ProgramSet, inputs: &[&[f64]], n: usize) -> Option<Vec<Vec<f64>>> {
    let mut points = Vec::new();
    set.eval_points(inputs, n, &mut points);
    let d = set.len();
    points.iter().all(|v| v.is_finite()).then(|| (0..d).map(|k| points.iter().skip(k).step_by(d).copied().collect()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn same_bits_when_split() {
        let xs: Vec<f64> = (0..700).map(|i| 0.01 + 0.013 * f64::from(i)).collect();
        for (src, split) in [
            ("(x^(1/3) a)^3 - 2 x^(1/3) a - x", true),
            ("sin(x) a^2 + exp(x) cos(a)", true),
            ("sqrt(x) + a", true),
            ("x^2 a - x", false),
            ("sin(x a)", false),
            ("a^3 - a", false),
        ] {
            let p = Program::compile(&parse(src).unwrap(), &["x", "a"]).unwrap();
            let Some((early, rest)) = p.split_early(1) else {
                assert!(!split, "{src}");
                continue;
            };
            assert!(split, "{src}");
            let known = columns(&early, &[&xs, &[]], xs.len()).unwrap();
            for a in [-0.7, 0.0, 0.31, 2.5] {
                let a = vec![a; xs.len()];
                let mut inputs: Vec<&[f64]> = vec![&xs, &a];
                let (mut whole, mut parts) = (vec![0.0; xs.len()], vec![0.0; xs.len()]);
                p.eval_batch_real(&inputs, &mut whole);
                inputs.extend(known.iter().map(Vec::as_slice));
                rest.eval_batch_real(&inputs, &mut parts);
                assert!(whole.iter().zip(&parts).all(|(a, b)| a.to_bits() == b.to_bits()), "{src}");
            }
        }
    }
}
