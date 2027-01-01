//! 行列・ベクトルを渡した自作の関数 $\kappa(M)=\lVert M\rVert\,\lVert M^{-1}\rVert$・$f(v)=Av$（文書 33 の TS3）。
//!
//! ふだんは、本体を仮引数 `#k` のまま展開してから値を入れる。それだと `#k` を数とみなす読み（$\lVert\#0\rVert=\lvert\#0\rvert$、
//! 行列 × 数）が先に決まり、行列を入れた後は $\lvert\det M\rvert$ や成分ごとの積になって、黙って違う値が出ていた。
//! 渡した値が行列・ベクトルなら、本体に入れてから展開する。

use super::linalg::Mat;
use super::{Def, Expander, Val};
use crate::parser::{BinOp, Expr, Formula, SetE, ORDER_VALUES};

/// 定義をたどる深さ
const DEEP: usize = 8;

/// 自作の関数に行列・ベクトルを渡した呼び出しの読み（[`Expander::given_vectors`]）
pub(super) enum Given {
    /// 入れた値
    Value(Val),
    /// 今までの道で読む。引数は展開してある
    Args(Vec<Expr>),
    /// 今までの道で読む
    Unread,
}

impl Expander<'_> {
    /// `name(args)` の値が、渡した行列・ベクトルを本体に入れて決まるなら、その値。ほかは None（今までの道へ）
    pub(super) fn given_vectors(&mut self, name: &str, args: &[Expr]) -> Result<Given, String> {
        let Some(Def::Function { body, args: formal }) = self.defs.get(name).cloned() else { return Ok(Given::Unread) };
        if args.len() != formal.len() || !args.iter().any(|a| self.pointy(a, 0)) {
            return Ok(Given::Unread);
        }
        let vals = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
        let table = |v: &Expr| matches!(v, Expr::Matrix { cols, .. } if *cols > 1);
        // 多項式 p(t) = det(tI − A)・t² − 3t + 2 に行列を入れた p(A)（文書 37 の LN4）
        if let ([t], Some(m)) = (formal.as_slice(), vals.first().filter(|v| table(v)).and_then(Mat::of)) {
            let depth = self.stack.len();
            let out = crate::views::matrix_functions::polynomial_at(self, name, &body, t, &m);
            self.stack.truncate(depth);
            if let Some(v) = out {
                return v.map(Given::Value);
            }
        }
        let matrix = vals.iter().any(table);
        if !matrix && !vals.iter().any(|v| matches!(v, Expr::Tuple(_) | Expr::Matrix { .. })) || catches(&body, &vals) {
            return Ok(Given::Args(vals));
        }
        // ベクトルは、行列に掛ける・長さの上限を取るなど、数と読むと変わる本体だけ
        if !matrix && !self.multiplies(&body, 0) {
            return Ok(Given::Args(vals));
        }
        let depth = self.stack.len();
        let out = self.apply_by_substitution(name, &vals);
        self.stack.truncate(depth);
        Ok(out?.map_or(Given::Args(vals), Given::Value))
    }

    /// 上限・下限 $\sup\{\dots\}$ の中に仮引数がある関数 $T(r)=\sup_{\lVert v\rVert=r}\lVert Av\rVert$ か（値を入れてからでないと決まらない）
    pub(super) fn takes_extent(&self, name: &str, depth: usize) -> bool {
        let Some(Def::Function { body, .. }) = self.defs.get(name) else { return false };
        any(body, &|e| match e {
            Expr::Op { op, .. } => ORDER_VALUES.contains(&op.as_str()),
            Expr::Apply { name, .. } => depth < DEEP && !self.defs.returns(name) && self.takes_extent(name, depth + 1),
            _ => false,
        })
    }

    /// 書き方だけで、組・行列になりうる式か（展開せずに早く決める）
    fn pointy(&self, e: &Expr, depth: usize) -> bool {
        any(e, &|e| match e {
            Expr::Tuple(_) | Expr::Matrix { .. } => true,
            Expr::Var(n) => depth < DEEP && matches!(self.defs.get(n), Some(Def::Value(v)) if self.pointy(v, depth + 1)),
            Expr::Apply { name, .. } => depth < DEEP && !self.defs.returns(name) && matches!(self.defs.get(name), Some(Def::Function { body, .. }) if self.pointy(body, depth + 1)),
            _ => false,
        })
    }

    /// 本体に、2 列以上の行列・ベクトルの積か、条件の上の上限・下限があるか
    fn multiplies(&self, body: &Expr, depth: usize) -> bool {
        any(body, &|e| match e {
            Expr::Matrix { cols, .. } => *cols > 1,
            Expr::Op { op, .. } => matches!(op.as_str(), "dot" | "cross" | "transpose") || ORDER_VALUES.contains(&op.as_str()),
            Expr::Var(n) => depth < DEEP && matches!(self.defs.get(n), Some(Def::Value(v)) if self.multiplies(v, depth + 1)),
            Expr::Apply { name, .. } => depth < DEEP && !self.defs.returns(name) && matches!(self.defs.get(name), Some(Def::Function { body, .. }) if self.multiplies(body, depth + 1)),
            _ => false,
        })
    }
}

/// 式のどこかの節が当てはまるか
fn any(e: &Expr, ok: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if found.get() || ok(e) {
            found.set(true);
            return Some(Expr::Num(0.0));
        }
        None
    });
    found.get()
}

/// $\lVert Av\rVert$ の $v$ が、まだ決めていない文字なら誤り。そのまま進むと、$v$ を数とみなした行列 $vA$ の作用素ノルム（$\lvert v\rvert\lVert A\rVert$）になり、
/// 上限・下限や「どの $v$ でも」の文が、黙って違う答えになる。数の倍は $tA$ と左に書く。`items` は開いた成分
pub(crate) fn not_a_scaled_matrix(e: &Expr, items: &[Expr], params: &crate::eval::Params) -> Result<(), String> {
    let open = |n: &str| !params.contains_key(n) && !super::is_defined(n);
    let mut held = Vec::new();
    items.iter().for_each(|i| i.collect_vars(&mut held));
    let vector = any(e, &|e| match e {
        Expr::Bin(BinOp::Mul, _, b) => matches!(&**b, Expr::Var(n) if open(n)),
        _ => false,
    });
    if vector || held.iter().any(|n| n.ends_with('′')) {
        return Err("‖Av‖ の v が、いくつの成分のベクトルか決まりません（v ∈ ℝ² のように書くか、ベクトルを渡してください）".into());
    }
    Ok(())
}

/// 同じ集合の「最大 ÷ 最小」で、最小が 0 のとき（条件数の定義 $\frac{\max_{\lVert v\rVert=1}\lVert Av\rVert}{\min_{\lVert v\rVert=1}\lVert Av\rVert}$ の、階数の落ちた行列）は ∞。
/// ほかの 0 での割り算は、今までどおり値なし
pub(super) fn endless_ratio(op: BinOp, (a, va): (&Expr, &Val), (b, vb): (&Expr, &Val)) -> Option<Expr> {
    let (Expr::Op { op: up, args: p }, Expr::Op { op: down, args: q }) = (a, b) else { return None };
    let (Val::S(Expr::Num(top)), Val::S(Expr::Num(low))) = (va, vb) else { return None };
    if op != BinOp::Div || !matches!(up.as_str(), "maxof" | "supof") || !matches!(down.as_str(), "minof" | "infof") || !same_sets(p, q) || *low != 0.0 || !(*top > 0.0) {
        return None;
    }
    super::add_note("最小が 0 なので、最大 ÷ 最小 は ∞ と読みました");
    Some(Expr::Num(f64::INFINITY))
}

/// 同じ集合か（行の中の位置は見ない）
fn same_sets(p: &[Expr], q: &[Expr]) -> bool {
    fn bare(f: &Formula) -> Formula {
        match f {
            Formula::Chain(c) => Formula::Chain(crate::parser::Chain { pos: Vec::new(), ..c.clone() }),
            Formula::And(v) => Formula::And(v.iter().map(bare).collect()),
            Formula::Set(SetE::Builder { point, cond }) => Formula::Set(SetE::Builder { point: point.clone(), cond: Box::new(bare(cond)) }),
            f => f.clone(),
        }
    }
    p.len() == q.len()
        && p.iter().zip(q).all(|(a, b)| match (a, b) {
            (Expr::Cond(f), Expr::Cond(g)) => bare(f) == bare(g),
            _ => a == b,
        })
}

/// 本体が束縛する文字（∫ … dx の x）が、渡す値の中にもあるか（入れると意味が変わる）
fn catches(body: &Expr, vals: &[Expr]) -> bool {
    let mut free = Vec::new();
    vals.iter().for_each(|v| v.collect_vars(&mut free));
    // 別の行で決めた名前（行列 A）は、動かす文字にならない
    free.retain(|v| !super::is_defined(v));
    !free.is_empty() && any(body, &|e| match e {
        Expr::Binder { var, .. } => free.contains(var),
        Expr::Cond(f) => match &**f {
            Formula::Set(SetE::Builder { point, .. }) => free.iter().any(|v| point.uses_var(v)),
            _ => false,
        },
        _ => false,
    })
}

/// 自作の関数の呼び出し `f(…)` を、本体に引数を入れた式に。関数の定義でなければ None
pub(crate) fn inlined(e: &Expr) -> Option<Expr> {
    let Expr::Apply { name, primes: 0, args } = e else { return None };
    let defs = super::current();
    let Some(Def::Function { args: formal, body }) = defs.get(name).filter(|_| !defs.returns(name)) else { return None };
    let args = match args.as_slice() {
        [Expr::Tuple(items)] if formal.len() > 1 && items.len() == formal.len() => items,
        _ => args,
    };
    if args.len() != formal.len() || catches(body, args) {
        return None;
    }
    // 引数の無い名前どうしがぶつからないよう、いったん #k に替えてから入れる
    let held = body.substitute(&|v: &str| formal.iter().position(|a| a == v).map(|k| Expr::Var(super::arg_name(k))));
    Some(super::apply_body(&held, args))
}

/// 引数の無い定義の名前なら、その中身の式
pub(crate) fn written_value(name: &str) -> Option<Expr> {
    match super::current().get(name) {
        Some(Def::Value(e)) => Some(e.clone()),
        _ => None,
    }
}
