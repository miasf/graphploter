//! 式が「どの関数の、どの向きの差分か」を見分ける。記号で書いても、定義のまま書いても、同じ [`Change`] になる
//! （短い名前と教科書の定義が、同じ絵になるように。文書 32 の 2.5）。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | $\frac{\partial f}{\partial x}$・$D_xf$・$D_xD_yf$ | 変数の組 |
//! | $D_{(1,1,0)}f$ | 向き |
//! | $f(0,y)\oplus f(1,y)$ | 残りの座標に無い変数の組。0・1 の全部の入れ方が 1 回ずつあるときだけ |
//! | $f(x,y)\oplus f(x\oplus1,y)$・$f(\lnot x,y)$・$f(1-x,y)$ | 反転した変数の向き。4 つ・8 つなら、反転の全部の組が 1 回ずつあるときだけ |
//!
//! 番号のビットは、座標の並び `coords` の番号（`fieldnum::cube::bit`）

use fieldnum::cube::bit;

use crate::expand::{Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    /// 1 の変数を同時に反転する差分 D_v f（1 変数の微分も）
    Along(usize),
    /// 2 つ以上の変数の高階の差分 D_S f
    Group(usize),
}

impl Change {
    fn group(mask: usize) -> Change {
        if mask.count_ones() == 1 { Change::Along(mask) } else { Change::Group(mask) }
    }
}

/// 引数 1 つの形
#[derive(Debug, Clone, PartialEq)]
enum Slot {
    Bit(bool),
    /// 座標か式と、反転しているか
    Item(Expr, bool),
}

fn slot(e: &Expr) -> Slot {
    let bit_of = |e: &Expr| match e {
        Expr::Num(v) if *v == 0.0 => Some(false),
        Expr::Num(v) if *v == 1.0 => Some(true),
        _ => None,
    };
    if let Some(b) = bit_of(e) {
        return Slot::Bit(b);
    }
    let flip = |inner: &Expr, by: bool| match slot(inner) {
        Slot::Bit(b) => Slot::Bit(b ^ by),
        Slot::Item(e, f) => Slot::Item(e, f ^ by),
    };
    match e {
        Expr::Call(Func::BNot, a) => flip(&a[0], true),
        Expr::Bin(BinOp::Sub, a, b) if **a == Expr::Num(1.0) => flip(b, true),
        Expr::Call(Func::BXor, a) => match (bit_of(&a[0]), bit_of(&a[1])) {
            (_, Some(b)) => flip(&a[0], b),
            (Some(b), _) => flip(&a[1], b),
            _ => Slot::Item(e.clone(), false),
        },
        _ => Slot::Item(e.clone(), false),
    }
}

/// ⊕ でつないだ項
fn terms<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Call(Func::BXor, args) => args.iter().for_each(|a| terms(a, out)),
        e => out.push(e),
    }
}

/// 式の中の、差分を取る関数の変数の数（$f(0,y)\oplus f(1,y)$ は f の 2）
pub(super) fn arity(x: &mut Expander, e: &Expr) -> Option<usize> {
    match e {
        Expr::Binder { op, body, .. } if op == "diff" => arity(x, body),
        Expr::Op { op, args } if op == "ddir" || op == "dirv" => arity(x, args.get(1)?),
        Expr::Call(Func::BXor, _) => {
            let mut list = Vec::new();
            terms(e, &mut list);
            arity(x, list[0]).filter(|_| list.len() > 1)
        }
        Expr::Apply { name, primes: 0, args } if matches!(x.defs.get(name), Some(Def::Function { .. })) => Some(args.len()),
        Expr::Var(name) => match x.defs.get(name) {
            Some(Def::Function { args, .. }) => Some(args.len()),
            _ => None,
        },
        _ => None,
    }
}

/// 座標 `coords` の式 `e`（展開する前）の差分の向き。差分の形でなければ None
pub(super) fn find(x: &mut Expander, e: &Expr, coords: &[String]) -> Option<Change> {
    let n = coords.len();
    let at = |v: &str| coords.iter().position(|c| c == v).map(|k| bit(n, k));
    match e {
        Expr::Binder { op, .. } if op == "diff" => {
            let (mut mask, mut e) = (0, e);
            while let Expr::Binder { op, var, args, body } = e {
                let b = at(var).filter(|b| op == "diff" && args.is_empty() && mask & b == 0)?;
                mask |= b;
                e = body;
            }
            // 中身がさらに差分なら、向きは 1 つに決まらない
            if matches!(e, Expr::Op { op, .. } if op == "ddir" || op == "dirv") || !own_order(x, e, coords) {
                return None;
            }
            Some(Change::group(mask))
        }
        Expr::Op { op, args } if op == "ddir" || op == "dirv" => {
            let [u, body] = args.as_slice() else { return None };
            if matches!(body, Expr::Binder { .. } | Expr::Op { .. }) || !own_order(x, body, coords) {
                return None;
            }
            let u = x.basis_vector(u, n).unwrap_or_else(|| u.clone());
            let Ok(Val::S(Expr::Tuple(v))) = x.val(&u) else { return None };
            let v = crate::expand::numbers(&v, x.params).filter(|v| v.len() == n)?;
            let mask = (0..n).filter(|&k| v[k] == 1.0).map(|k| bit(n, k)).sum();
            Some(Change::Along(mask))
        }
        Expr::Call(Func::BXor, _) => written(x, e, coords),
        _ => None,
    }
}

/// 差分の中身 f・f(x,y)・x∧y が、座標の順のままか（f(y,x) の向きは、座標の名前で書いた偏の差分だけが正しい）
fn own_order(x: &Expander, e: &Expr, coords: &[String]) -> bool {
    match e {
        // ∂f/∂p（引数の名前が座標と違う）は、値の式の側で座標に直せない
        Expr::Var(name) => matches!(x.defs.get(name), Some(Def::Function { args, .. }) if args.len() == coords.len()),
        _ => true,
    }
}

/// 引数の並び。組どうしの反転 `f((x,y,z) ⊕ e_1)`・`f((x,y,z) ⊕ (1,1,0))` は、成分ごとの引数に直す
fn spread(x: &Expander, args: &[Expr]) -> Vec<Expr> {
    match args {
        [Expr::Tuple(v)] => v.clone(),
        [Expr::Call(Func::BXor, pair)] => {
            let Some(n) = pair.iter().find_map(|a| if let Expr::Tuple(v) = a { Some(v.len()) } else { None }) else { return args.to_vec() };
            let side = |a: &Expr| match a {
                Expr::Tuple(v) if v.len() == n => Some(v.clone()),
                a => x.basis_vector(a, n).and_then(|e| if let Expr::Tuple(v) = e { Some(v) } else { None }),
            };
            match (side(&pair[0]), side(&pair[1])) {
                (Some(a), Some(b)) => a.into_iter().zip(b).map(|(a, b)| Expr::Call(Func::BXor, vec![a, b])).collect(),
                _ => args.to_vec(),
            }
        }
        _ => args.to_vec(),
    }
}

/// 定義のまま書いた差分: 同じ関数の 2^k 個の値の ⊕
fn written(x: &Expander, e: &Expr, coords: &[String]) -> Option<Change> {
    let n = coords.len();
    let mut list = Vec::new();
    terms(e, &mut list);
    if !list.len().is_power_of_two() || list.len() < 2 {
        return None;
    }
    let Expr::Apply { name, .. } = list[0] else { return None };
    let rows: Vec<Vec<Slot>> = list
        .iter()
        .map(|t| match t {
            Expr::Apply { name: m, primes: 0, args } if m == name => Some(spread(x, args).iter().map(slot).collect()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let width = rows[0].len();
    if rows.iter().any(|r| r.len() != width) {
        return None;
    }
    // 位置ごとに、変わる 0・1（項の順のビットの列）と、反転する座標
    let mut constant: Vec<Vec<bool>> = Vec::new();
    let mut flipped: Vec<(Vec<bool>, usize)> = Vec::new();
    let mut seen: Vec<&Expr> = Vec::new();
    for k in 0..width {
        let first = &rows[0][k];
        let bits: Vec<bool> = rows
            .iter()
            .map(|r| match (&r[k], first) {
                (Slot::Bit(b), Slot::Bit(_)) => Some(*b),
                (Slot::Item(e, f), Slot::Item(e0, _)) if e == e0 => Some(*f),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let moves = bits.iter().any(|b| *b != bits[0]);
        match first {
            Slot::Bit(_) if moves => constant.push(bits),
            Slot::Bit(_) => {}
            Slot::Item(e, _) => {
                if moves {
                    let Expr::Var(v) = e else { return None };
                    flipped.push((bits, bit(n, coords.iter().position(|c| c == v)?)));
                }
                seen.push(e);
            }
        }
    }
    // 0・1 の全部の入れ方が 1 回ずつ
    let all = |columns: &[&Vec<bool>]| {
        let mut codes: Vec<usize> = (0..list.len()).map(|i| columns.iter().fold(0, |c, b| 2 * c + usize::from(b[i]))).collect();
        codes.sort_unstable();
        codes.dedup();
        codes.len() == list.len() && list.len() == 1 << columns.len()
    };
    let mask = flipped.iter().map(|f| f.1).fold(0, |m, b| m | b);
    if constant.is_empty() {
        // 同じ座標が 2 か所にある f(x,x) は、位置の数と変数の数が違う
        let distinct = mask.count_ones() as usize == flipped.len();
        return match list.len() {
            2 if mask != 0 => Some(Change::Along(mask)),
            _ => (distinct && all(&flipped.iter().map(|f| &f.0).collect::<Vec<_>>())).then(|| Change::group(mask)),
        };
    }
    if !flipped.is_empty() || !all(&constant.iter().collect::<Vec<_>>()) {
        return None;
    }
    // 残りの引数に出てこない座標が、値を入れた変数
    let mut used = Vec::new();
    seen.iter().for_each(|e| e.collect_vars(&mut used));
    let missing: Vec<usize> = (0..n).filter(|k| !used.contains(&coords[*k])).collect();
    (missing.len() == constant.len() && width == n).then(|| Change::group(missing.iter().map(|k| bit(n, *k)).sum()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    fn way(defs: &str, e: &str) -> Option<Change> {
        let params = Params::new();
        let _d = crate::expand::install(crate::expand::Defs::parse(defs, &params));
        let now = crate::expand::current_defs();
        let e = crate::parser::parse_with(e, &crate::expand::names()).unwrap();
        find(&mut Expander::new(&now, &params), &e, &["x", "y", "z"].map(String::from))
    }

    #[test]
    fn every_way_of_writing() {
        let f = "f(x,y,z)=(x∧¬y)∨z";
        for (e, want) in [
            ("@diff(x) f(x,y,z)", Some(Change::Along(0b100))),
            ("@bxor(f(0,y,z),f(1,y,z))", Some(Change::Along(0b100))),
            ("@bxor(f(1,y,z),f(0,y,z))", Some(Change::Along(0b100))),
            ("@bxor(f(x,y,z),f(@bxor(x,1),y,z))", Some(Change::Along(0b100))),
            ("@bxor(f(x,y,z),f(@bnot(x),y,z))", Some(Change::Along(0b100))),
            ("@bxor(f(x,y,1-z),f(x,y,z))", Some(Change::Along(0b001))),
            ("@bxor(f(x,y,z),f(@bxor(x,1),@bxor(y,1),z))", Some(Change::Along(0b110))),
            ("@ddir((1,1,0)) f", Some(Change::Along(0b110))),
            ("@ddir((0,1,0)) f", Some(Change::Along(0b010))),
            ("@diff(x) @diff(y) f(x,y,z)", Some(Change::Group(0b110))),
            ("@bxor(@bxor(@bxor(f(0,0,z),f(0,1,z)),f(1,0,z)),f(1,1,z))", Some(Change::Group(0b110))),
            ("@bxor(@bxor(f(x,y,z),f(@bnot(x),y,z)),@bxor(f(x,@bnot(y),z),f(@bnot(x),@bnot(y),z)))", Some(Change::Group(0b110))),
            ("@bxor(f(x,y,z),f(@bxor((x,y,z),(1,0,1))))", Some(Change::Along(0b101))),
            ("@bxor(f(x,y,z),f(@bxor((x,y,z),e_2)))", Some(Change::Along(0b010))),
            ("@ddir(e_3) f", Some(Change::Along(0b001))),
            ("@ddir((0,0,0)) f", Some(Change::Along(0))),
            // 引数を入れ替えた f(z,y,x) でも、反転する座標
            ("@bxor(f(z,y,x),f(z,y,@bnot(x)))", Some(Change::Along(0b100))),
            // 差分でないもの: 同じ値が 2 回・組が足りない・別の関数・x と x∧y・同じ変数で 2 回
            ("@bxor(f(x,y,z),f(x,y,z))", None),
            ("@bxor(f(0,0,z),f(1,1,z))", None),
            ("@bxor(@bxor(@bxor(f(0,0,z),f(0,1,z)),f(1,0,z)),f(1,0,z))", None),
            ("@bxor(f(x,y,z),@band(x,y))", None),
            ("@bxor(f(x,y,z),f(@band(x,y),y,z))", None),
            ("@diff(x) @diff(x) f(x,y,z)", None),
            ("@bxor(@bxor(f(0,y,z),f(1,y,z)),z)", None),
            ("f(x,y,z)", None),
        ] {
            assert_eq!(way(f, e), want, "{e}");
        }
    }
}
