//! 文書 21 の RD14（D19〜D23）で意味を付けた記号の展開: 行列のクロネッカー積 ⊗・直和 ⊕（ブロック対角）・⨁・⨂・
//! クロネッカー積の累乗、部分集合を動く和・積、多項式の全次数 deg、ダランベール演算子 □、上極限・下極限。
//! 1 行にそれだけを書く極限の主張（漸近等価・一様収束・収束の矢印）は `claim::limits` が読む

use super::linalg::{self, Mat};
use super::{balanced, current, is_polynomial_in, note_param, polynomial_coefficients, Expander, Val, CURRENT};
use crate::diff::mul;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};
use std::rc::Rc;

/// この段が受け持つ演算子の名前（`Expr::Op`）
pub(super) fn is_op(op: &str) -> bool {
    use crate::parser::{DIRECT_SUM, KRONECKER, KRONECKER_POWER, SUBSET_PRODUCT, SUBSET_SUM};
    matches!(op, DIRECT_SUM | KRONECKER | KRONECKER_POWER | SUBSET_SUM | SUBSET_PRODUCT | "deg" | "dalembert" | "wedgepow" | "asymp" | "unif" | "tends")
}

/// この段が受け持つ束縛の名前（`Expr::Binder`）
pub(super) fn is_binder(op: &str) -> bool {
    matches!(op, "limsup" | "liminf" | "bigoplus" | "bigotimes")
}

/// 部分集合を動く和の集合の要素の数の上限（2¹⁶ 個の部分集合）
const MAX_SUBSET_ELEMENTS: usize = 16;
/// 上極限の数列の項を調べる添字の上限（窓 N〜4N の N は `limit::sequence` の 4096 まで）
const LIMSUP_LAST: usize = 16_384;
/// 関数の上極限で、窓の上限を探す格子の点の数
const SUP_GRID: usize = 1_024;

impl Expander<'_> {
    /// [`is_op`] の演算子の値
    pub(super) fn symbol_op(&mut self, op: &str, args: &[Expr]) -> Result<Expr, String> {
        use crate::parser::{DIRECT_SUM, KRONECKER, KRONECKER_POWER, SUBSET_SUM};
        match op {
            KRONECKER | DIRECT_SUM => {
                let [a, b] = args else { return Err("内部エラー: ⊗・⊕ の形".into()) };
                let (a, b) = (self.scalar(a)?, self.scalar(b)?);
                if op == KRONECKER { kronecker(&a, &b) } else { direct_sum(&a, &b) }
            }
            KRONECKER_POWER => {
                let [a, n] = args else { return Err("内部エラー: ⊗ の累乗の形".into()) };
                let n = self.integer(n, "⊗ の累乗の指数")?;
                if n < 1 {
                    return Err(format!("⊗ の累乗の指数は 1 以上の整数にしてください（今は {n}）"));
                }
                let a = self.scalar(a)?;
                if Mat::of(&a).is_none() {
                    return Err(KRONECKER_SCALARS.into());
                }
                let mut out = a.clone();
                for _ in 1..n {
                    out = kronecker(&out, &a)?;
                }
                Ok(out)
            }
            "deg" => {
                let [p] = args else { return Err(format!("deg の引数は 1 個です（{} 個あります）", args.len())) };
                self.degree(p)
            }
            "dalembert" => {
                let [u] = args else { return Err("内部エラー: □ の形".into()) };
                self.dalembert(u)
            }
            "wedgepow" => Err("⋀^k（外冪）は抽象のベクトル空間の記号で、計算できません（行列の ⊗・⊕ は、成分を書いた行列に使えます）".into()),
            "asymp" | "unif" | "tends" => {
                Err("∼（x → a）・⇉・→ の主張は、1 行にそれだけを書いてください（⇔ で 2 つを結ぶのはよい）".into())
            }
            _ => self.subset_total(op == SUBSET_SUM, args),
        }
    }

    /// [`is_binder`] の束縛の値
    pub(super) fn symbol_binder(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        match op {
            "limsup" | "liminf" => self.limsup_value(op == "limsup", var, args, body),
            _ => self.big_matrix(op == "bigoplus", var, args, body),
        }
    }

    /// 添字で重ねた直和・クロネッカー積 `⨁_{i=a}^{b} A_i`・`⨂_{i=a}^{b} A_i`
    fn big_matrix(&mut self, oplus: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let sym = if oplus { "⨁" } else { "⨂" };
        // 抽象の V_i（定義の無い添字の付いた名前）は、定義が無いと言う（315）
        self.undefined_terms(body)?;
        let [lo, hi] = args else { return Err(format!("{sym} の下と上に、i=1 と 3 のように添字の範囲を書いてください")) };
        let (lo, hi) = (self.integer(lo, &format!("{sym} の範囲"))?, self.integer(hi, &format!("{sym} の範囲"))?);
        if hi < lo {
            return Err(format!("{sym} の範囲が空です（{lo} から {hi}）"));
        }
        if hi - lo >= linalg::MAX_SIZE as i64 {
            return Err(format!("{sym} は {} 個までにしてください（{} 個あります）", linalg::MAX_SIZE, hi - lo + 1));
        }
        let mut out: Option<Expr> = None;
        for i in lo..=hi {
            let term = self.scalar(&body.substitute(&|n| (n == var).then_some(Expr::Num(i as f64))))?;
            out = Some(match out {
                None => term,
                Some(acc) if oplus => direct_sum(&acc, &term)?,
                Some(acc) => kronecker(&acc, &term)?,
            });
        }
        let out = out.unwrap_or(Expr::Num(0.0));
        if !oplus && Mat::of(&out).is_none() {
            return Err(KRONECKER_SCALARS.into());
        }
        Ok(out)
    }

    /// 部分集合を動く和・積 `Σ_{J ⊆ S} 項`（[`crate::parser::SUBSET_SUM`]）。S は要素を並べた有限集合（16 個まで）。
    /// 項の中の |J| は J の要素の数、集合の位置の J（`⋂_{j ∈ J}`）は、その部分集合
    fn subset_total(&mut self, sum: bool, args: &[Expr]) -> Result<Expr, String> {
        let sym = if sum { "Σ" } else { "Π" };
        let [Expr::Var(j), Expr::Cond(cond), Expr::Num(flags), body] = args else { return Err("内部エラー: 部分集合を動く和の形".into()) };
        let Formula::Set(set) = &**cond else { return Err("内部エラー: 部分集合を動く和の集合".into()) };
        let nonempty = *flags as u8 & 1 == 1;
        let proper = *flags as u8 & 2 == 2;
        if let SetE::Named(n) = set {
            if !super::is_set_name(n) {
                return Err(undefined_set(n));
            }
        }
        let Some(elements) = crate::relation::enumerate(set, self.params) else {
            return Err(format!("{sym}_{{{j} ⊆ S}} の S は、要素を並べた有限集合（⦃1, 2, 3⦄）か、その名前にしてください"));
        };
        let n = elements.len();
        if n > MAX_SUBSET_ELEMENTS {
            return Err(format!("{sym}_{{{j} ⊆ S}} は、要素が {MAX_SUBSET_ELEMENTS} 個までの集合で使えます（{n} 個あります）"));
        }
        // |J| を要素の数 k にした項
        let card = |k: usize| {
            body.rewrite(&|x| match x {
                Expr::Call(Func::Abs, a) if matches!(a.as_slice(), [Expr::Var(v)] if v == j) => Some(Expr::Num(k as f64)),
                _ => None,
            })
        };
        let skip = |k: usize| (nonempty && k == 0) || (proper && k == n);
        let probe = card(0);
        let uses_set = probe.uses_var(j) || format!("{probe:?}").contains(&format!("Named({j:?})"));
        let mut terms = Vec::new();
        if !uses_set {
            // 項が |J| だけで決まる: 要素の数 k ごとに、C(n, k) 個の同じ項
            let mut binom = 1.0;
            for k in 0..=n {
                if k > 0 {
                    binom = binom * (n + 1 - k) as f64 / k as f64;
                }
                if skip(k) {
                    continue;
                }
                let t = self.scalar(&card(k))?;
                terms.push(if sum { mul(Expr::Num(binom), t) } else { Expr::Bin(BinOp::Pow, Box::new(t), Box::new(Expr::Num(binom))) });
            }
        } else {
            let base = current();
            for mask in 0u32..(1u32 << n) {
                let k = mask.count_ones() as usize;
                if skip(k) {
                    continue;
                }
                let items: Vec<Expr> = (0..n)
                    .filter(|b| mask & (1 << b) != 0)
                    .map(|b| match elements[b].as_slice() {
                        [v] => Expr::Num(*v),
                        vs => Expr::Tuple(vs.iter().map(|v| Expr::Num(*v)).collect()),
                    })
                    .collect();
                let mut defs = (*base).clone();
                defs.lists.insert(j.clone(), SetE::Finite(items));
                let previous = CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), Rc::new(defs)));
                // 前の部分集合の max J を、名前だけ見て使い回さない（検算 qa6: Σ_{J ≠ ∅} max J が 2ⁿ − 1 になった）
                crate::relation::order::clear();
                let t = self.scalar(&card(k));
                CURRENT.with(|c| *c.borrow_mut() = previous);
                crate::relation::order::clear();
                terms.push(t?);
            }
        }
        if terms.is_empty() {
            return Ok(Expr::Num(if sum { 0.0 } else { 1.0 }));
        }
        if let Some(values) = self.real_values(&terms) {
            return Ok(Expr::Num(if sum { crate::accurate::sum(&values) } else { crate::accurate::product(&values) }));
        }
        Ok(balanced(terms, if sum { BinOp::Add } else { BinOp::Mul }))
    }

    /// 多項式の全次数 `deg p`（座標などの変数すべてについて。係数のパラメータは数として見る）。多項式でなければ誤り
    fn degree(&mut self, p: &Expr) -> Result<Expr, String> {
        const NOT_POLYNOMIAL: &str = "deg は多項式だけに使えます";
        if let Expr::Var(name) = p {
            if self.def_value(name)?.is_none() && crate::equation::coord_index(name).is_none() && !self.params.contains_key(name) {
                return Err(format!("{name} の定義がありません（{name}(x) = … の行で多項式を定義してください）"));
            }
        }
        // 関数の名前 p（p(x) = … の定義）は、座標の変数に入れた値
        let e = match self.val(p)? {
            super::Val::S(e) => e,
            super::Val::Fn { arity, body } if arity <= 3 => {
                super::apply_body(&body, &["x", "y", "z"][..arity].iter().map(|c| Expr::Var((*c).into())).collect::<Vec<_>>())
            }
            super::Val::Fn { .. } => return Err(NOT_POLYNOMIAL.into()),
        };
        if Mat::of(&e).is_some() {
            return Err(NOT_POLYNOMIAL.into());
        }
        let vars = self.free_names(&e, "");
        let t = "#deg";
        let scaled = e.substitute(&|n| vars.iter().any(|v| v == n).then(|| mul(Expr::Var(t.into()), Expr::Var(n.to_string()))));
        if !is_polynomial_in(&scaled, t) {
            return Err(NOT_POLYNOMIAL.into());
        }
        let coefficients = polynomial_coefficients(&scaled, t).ok_or_else(|| NOT_POLYNOMIAL.to_string())?;
        // 係数（変数の式）が恒等的に 0 でない、いちばん上の次数。変数の値を変えた数か所で確かめる
        let points: [[f64; 4]; 4] = [[0.731, -1.237, 0.519, 1.913], [-0.443, 0.877, -1.611, 0.293], [1.389, 0.157, 1.047, -0.761], [-1.123, -0.619, 0.383, 1.271]];
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        for (k, c) in coefficients.iter().enumerate().rev() {
            let prog = crate::eval::Program::compile_with(c, &names, self.params).map_err(|_| NOT_POLYNOMIAL.to_string())?;
            prog.used_params().iter().for_each(|p| note_param(p));
            let cols: Vec<Vec<f64>> = (0..names.len()).map(|i| points.iter().map(|p| p[i % 4] * (1.0 + i as f64 / 7.0)).collect()).collect();
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut out = vec![num_complex::Complex64::default(); points.len()];
            prog.eval_batch(&refs, &mut out);
            let scale = out.iter().map(|v| v.norm()).fold(0.0, f64::max);
            if out.iter().any(|v| !v.re.is_finite() || !v.im.is_finite()) {
                return Err(NOT_POLYNOMIAL.into());
            }
            if scale > 1e-9 {
                return Ok(Expr::Num(k as f64));
            }
        }
        Err("0 の多項式の次数は決まりません".into())
    }

    /// ダランベール演算子 `□u = (1/c²) ∂²u/∂t² − ∇²u`（c は名前 c。定義が無ければスライダー）
    fn dalembert(&mut self, u: &Expr) -> Result<Expr, String> {
        // 名前だけの中身: 媒介変数 u・定義の無い名前は定数と見ると □u = 0 で「真」になってしまう（201）ので誤り。
        // 定義した関数は引数を付けて書く（□f(x, y, t)）
        if let Expr::Var(name) = u {
            if !self.params.contains_key(name) && crate::equation::coord_index(name).is_none() {
                if !super::definable(name) {
                    return Err(format!("□{name} の {name} は媒介変数の名前です（波の式は f(x, y, t) = … と定義して □f(x, y, t) と書いてください）"));
                }
                match self.def_value(name)? {
                    None => return Err(format!("{name} の定義がありません（{name}(x, y, t) = … と定義して □{name}(x, y, t) と書いてください）")),
                    Some(super::Val::Fn { .. }) => return Err(format!("□{name} は □{name}(x, y, t) のように引数を付けて書いてください")),
                    Some(_) => {}
                }
            }
        }
        crate::ellipsis::record_note(r"\Box u\ \text{を}\ \frac{1}{c^2}\frac{\partial^2 u}{\partial t^2}-\nabla^2 u\ \text{と読みました}".into());
        let c2 = Expr::Bin(BinOp::Pow, Box::new(Expr::Var("c".into())), Box::new(Expr::Num(2.0)));
        let dtt = Expr::Binder { op: "diff".into(), var: "t".into(), args: vec![Expr::Num(2.0)], body: Box::new(u.clone()) };
        let lap = Expr::Op { op: "lap".into(), args: vec![u.clone()] };
        let e = Expr::Bin(
            BinOp::Sub,
            Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(c2))), Box::new(dtt))),
            Box::new(lap),
        );
        self.scalar(&e)
    }

    /// 上極限・下極限 `@limsup(n, ∞) a_n`・`@limsup(x, a) f(x)`（D22）。
    /// 数列は末尾の窓の上限 $s_N = \sup_{N \le k \le 4N} a_k$ を、関数は近づく先の側の窓（a と x の間、∞ なら x〜4x）の上限 $s(x)$ を、
    /// 今の `@lim` と同じ標本と外挿（`limit::sequence`・`limit::analyze`）で極限にする。下極限は符号を変えた上極限
    fn limsup_value(&mut self, sup: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        use crate::limit;
        super::mark_numeric();
        let what = if sup { "上極限" } else { "下極限" };
        let (target, side) = match args {
            [target] => (target, 0i8),
            [target, Expr::Num(1.0)] => (target, 1),
            [target, s] if s.is_minus_one() => (target, -1),
            _ => return Err(format!("{what}の近づく先と向きを確かめてください（n → ∞、x → a、x → a⁺）")),
        };
        let target = match self.scalar(target)? {
            t if t.infinity_sign().is_some() => f64::from(t.infinity_sign().unwrap_or(1)) * f64::INFINITY,
            t => self.number(&t, &format!("{what}の近づく先"))?,
        };
        let mut local = "#limsup".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        // 番号の式で決まる数列の項は、右辺の式で（文書 33 の TS4）
        let opened = crate::views::disc::read::open_terms(body, var);
        let renamed = opened.as_ref().unwrap_or(body).substitute(&|n| (n == var).then(|| Expr::Var(local.clone())));
        self.undefined_terms(&renamed)?;
        // 番号 10⁶ で変わる場合分けは、行き先での場合に
        let expanded = self.limit_body(&renamed).map(|e| limit::settled::pieces(&e, &local, target, self.params));
        if let Ok(e) = &expanded {
            let free = self.free_names(e, &local);
            if let Some(name) = free.first() {
                return Err(format!("{what}の中身に {name} が残っています（{what}は、数列・関数の値が数になる式で求めます）"));
            }
            if Mat::of(e).is_some() {
                return Err(format!("{what}は、値が数になる式で使えます"));
            }
        }
        let prog = expanded.as_ref().ok().and_then(|e| crate::eval::Program::compile_with(e, &[&local], self.params).ok());
        if let Some(p) = &prog {
            p.used_params().iter().for_each(|p| note_param(p));
        }
        let sign = if sup { 1.0 } else { -1.0 };
        let sequence = target == f64::INFINITY && super::ends::numbered(var);
        if sequence {
            // n 乗根 |a_n|^{1/n} は、式の増え方から正確に（数で見ると、1/n の n 乗根は 1.0006 ほどまでしか近づかない。文書 33 の TS4）
            if sup {
                if let Some(v) = crate::views::disc::read::root_value(self, &renamed, &local) {
                    return Ok(Expr::Num(v));
                }
            }
            crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::TAIL);
            let ks: Vec<f64> = (1..=LIMSUP_LAST).map(|k| k as f64).collect();
            let values = match &prog {
                Some(p) => limit::program_samples(p, &ks),
                None => {
                    // 漸化式の数列の項は、番号ごとに計算する
                    if let Err(e) = expanded {
                        if e != super::LIMIT_INDEX_SAMPLE {
                            return Err(e);
                        }
                    }
                    self.limit_samples(&renamed, &local, &ks)?
                }
            };
            let a: Vec<f64> = values.iter().map(|v| sign * v).collect();
            let value = sequence_limsup(&a, var).map_err(|e| format!("{what}: {e}"))?;
            return Ok(Expr::Num(sign * value));
        }
        let Some(prog) = prog else {
            return Err(expanded.err().unwrap_or_else(|| format!("{what}は、値が数になる式で使えます")));
        };
        let f = |xs: &[f64]| -> Vec<f64> { limit::program_samples(&prog, xs).into_iter().map(|v| sign * v).collect() };
        crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::TAIL);
        let mut window = |xs: &[f64]| -> Result<Vec<f64>, String> {
            Ok(xs.iter().map(|&x| {
                if !x.is_finite() {
                    return f64::NAN;
                }
                let (lo, hi) = if target.is_infinite() {
                    let (a, b) = (x, 4.0 * x);
                    (a.min(b), a.max(b))
                } else {
                    (target.min(x), target.max(x))
                };
                window_sup(&f, lo, hi, target.is_finite().then_some(target))
            }).collect())
        };
        let sides: Vec<i8> = if target.is_infinite() { vec![if target > 0.0 { 1 } else { -1 }] } else if side == 0 { vec![-1, 1] } else { vec![side] };
        let mut best = f64::NEG_INFINITY;
        for s in sides {
            let report = limit::analyze(&mut window, var, target, if target.is_infinite() { 0 } else { s }, None, false)
                .map_err(|e| format!("{what}: {e}"))?;
            let v = report.value().map_err(|e| format!("{what}: {e}"))?;
            best = best.max(v);
        }
        Ok(Expr::Num(sign * best))
    }

    /// 中身の中の、定義の無い添字の付いた名前 `a_(n)`（数列・行列・集合の名前でないもの）を誤り「a_n の定義がありません」にする
    pub(super) fn undefined_terms(&self, e: &Expr) -> Result<(), String> {
        let mut names = Vec::new();
        collect_index_names(e, &mut names);
        match names.into_iter().find(|(n, _)| missing_index_name(self.defs, n)) {
            Some((n, sub)) => Err(undefined_index(&n, &sub)),
            None => Ok(()),
        }
    }
}

/// 式の中の、定義の無い添字の付いた名前（[`Expander::undefined_terms`] と同じ）を、今の定義で調べる（極限の主張の行。`claim::limits`）
pub(crate) fn undefined_terms_in(e: &Expr) -> Result<(), String> {
    let mut names = Vec::new();
    collect_index_names(e, &mut names);
    let defs = current();
    match names.into_iter().find(|(n, _)| missing_index_name(&defs, n) && !super::is_set_name(n)) {
        Some((n, sub)) => Err(undefined_index(&n, &sub)),
        None => Ok(()),
    }
}

/// 数どうしの ⊗ の誤り
const KRONECKER_SCALARS: &str = "⊗ は行列どうしで使えます（数どうしの積は · で書いてください）";

/// 定義の無い集合の名前の誤り（`cal_O` は 𝒪 のように、書いた形に近い名前で）
pub(crate) fn undefined_set(name: &str) -> String {
    format!("集合 {} の定義がありません", pretty_name(name))
}

/// 定義の無い添字の付いた名前の誤り（添字 `sub` は書いた文字 1 つ。式なら n）
fn undefined_index(name: &str, sub: &str) -> String {
    let n = pretty_name(name);
    format!("{n}_{sub} の定義がありません（{n}_{sub} = … の行で定義してください）")
}

/// 内部の名前 `{cal_O_X}`・`cal_O`・`I1` を、書いた形に近い `O_X`・`I_1` にする
pub(crate) fn pretty_name(name: &str) -> String {
    // 逆関数の名前（文書 36 の RG9）
    if let Some(f) = name.trim_start_matches('{').trim_end_matches('}').strip_suffix(crate::implicit_maps::INVERSE) {
        return format!("{}⁻¹", pretty_name(f));
    }
    // 座標と同じ文字の列ベクトル
    if let Some(x) = crate::textbook::column_letters::shown(name.trim_start_matches('{').trim_end_matches('}')) {
        return x.into();
    }
    let n = crate::generic::shown(name.trim_start_matches('{').trim_end_matches('}'));
    // 飾りの付いた英字 1 字 $\bar X$・$\hat p$・$\tilde x$ は、飾りも（元の文字 X とは別の名前）
    let marked = [("bar_", '\u{304}'), ("hat_", '\u{302}'), ("tilde_", '\u{303}')].into_iter().find_map(|(p, mark)| Some((n.strip_prefix(p)?, mark)));
    if let Some((letter, mark)) = marked.filter(|(l, _)| l.len() == 1 && l.chars().all(|c| c.is_ascii_alphabetic())) {
        return format!("{letter}{mark}");
    }
    let n = ["cal_", "scr_", "frak_", "bb_", "vec_", "bm_", "hat_", "bar_", "tilde_"].iter().fold(n.to_string(), |acc, p| acc.strip_prefix(p).map_or(acc.clone(), str::to_string));
    // 添字の ∞
    let n = n.strip_suffix("_infty").map_or(n.clone(), |h| format!("{h}_∞"));
    // 負の番号 c_neg1 → c_{-1}
    if let Some((h, k)) = n.split_once(super::NEGATIVE).filter(|(_, k)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit())) {
        return format!("{h}_{{-{k}}}");
    }
    // 末尾の数字の添字 I1 → I_1
    let digits = n.len() - n.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && digits < n.len() && !n.contains('_') {
        let (h, d) = n.split_at(n.len() - digits);
        return format!("{h}_{d}");
    }
    n
}

/// 画面に出す名前: [`pretty_name`] に、ギリシャ文字は文字そのもので（`varepsilon` → ε、`delta0` → δ_0）
pub(crate) fn screen_name(name: &str) -> String {
    const GREEK: [(&str, &str); 24] = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"),
        ("theta", "θ"), ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"),
        ("sigma", "σ"), ("tau", "τ"), ("phi", "φ"), ("varphi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("pi", "π"),
    ];
    let n = pretty_name(name);
    let (head, rest) = n.split_at(n.find('_').unwrap_or(n.len()));
    GREEK.iter().find(|(g, _)| *g == head).map_or(n.clone(), |(_, c)| format!("{c}{rest}"))
}

/// 添字の付いた名前が、どこにも定義されていないか（数列・定義・集合の名前・座標の成分でない）
fn missing_index_name(defs: &super::Defs, name: &str) -> bool {
    defs.seq(name).is_none() && defs.get(name).is_none() && !defs.lists.contains_key(name) && crate::equation::coord_index(name).is_none()
}

/// 添字の付いた名前と、その添字（文字 1 つならその文字、ほかは n）
fn collect_index_names(e: &Expr, out: &mut Vec<(String, String)>) {
    let cell = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Index { name, index } = x {
            let sub = match index.as_ref() {
                Expr::Var(v) if v.chars().count() == 1 && v.chars().all(char::is_alphabetic) => v.clone(),
                _ => "n".to_string(),
            };
            cell.borrow_mut().push((name.clone(), sub));
        }
        None
    });
    out.extend(cell.into_inner());
}

impl Expander<'_> {
    /// ベクトルの積 $u\otimes v$（とその和・数倍・名前を付けたもの）の、行列 $uv^{\mathsf T}$ の形での大きさ
    fn tensor_shape(&mut self, e: &Expr, depth: usize) -> Option<(usize, usize)> {
        if depth > 8 {
            return None;
        }
        let vector = |x: &mut Self, e: &Expr| match x.val(e).ok()? {
            Val::S(v) => Mat::of(&v).filter(|m| m.cols == 1 && m.rows > 1).map(|m| m.rows),
            _ => None,
        };
        match e {
            Expr::Op { op, args } if op == crate::parser::KRONECKER => {
                let [a, b] = args.as_slice() else { return None };
                Some((vector(self, a)?, vector(self, b)?))
            }
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                let one = self.tensor_shape(a, depth + 1)?;
                (self.tensor_shape(b, depth + 1)? == one).then_some(one)
            }
            Expr::Bin(BinOp::Mul, a, b) => self.tensor_shape(b, depth + 1).or_else(|| self.tensor_shape(a, depth + 1)),
            Expr::Bin(BinOp::Div, a, _) | Expr::Neg(a) => self.tensor_shape(a, depth + 1),
            Expr::Var(n) => match self.defs.get(n).cloned()? {
                super::Def::Value(body) => self.tensor_shape(&body, depth + 1),
                _ => None,
            },
            _ => None,
        }
    }

    /// 和・差・等式の片方が $u\otimes v$ で、もう片方が同じ大きさの行列なら、$u\otimes v$ を行列 $(u_iv_j)$ の形に並べる（$u\otimes v=uv^{\mathsf T}$）
    pub(super) fn tensor_sides(&mut self, op: BinOp, whole: &Expr, a: &Expr, b: &Expr) -> Option<(Expr, Expr)> {
        let (BinOp::Add | BinOp::Sub, Expr::Bin(_, ea, eb)) = (op, whole) else { return None };
        let (ma, mb) = (Mat::of(a)?, Mat::of(b)?);
        let table = |m: &Mat, (rows, cols): (usize, usize)| Mat { rows, cols, items: m.items.clone() }.into_expr();
        if ma.cols == 1 && mb.cols > 1 && ma.rows == mb.rows * mb.cols {
            return self.tensor_shape(ea, 0).filter(|s| *s == (mb.rows, mb.cols)).map(|s| (table(&ma, s), b.clone()));
        }
        if mb.cols == 1 && ma.cols > 1 && mb.rows == ma.rows * ma.cols {
            return self.tensor_shape(eb, 0).filter(|s| *s == (ma.rows, ma.cols)).map(|s| (a.clone(), table(&mb, s)));
        }
        None
    }
}

/// クロネッカー積（片方が数なら、その数倍）
fn kronecker(a: &Expr, b: &Expr) -> Result<Expr, String> {
    let (ma, mb) = (Mat::of(a), Mat::of(b));
    let (ma, mb) = match (ma, mb) {
        (Some(x), Some(y)) => (x, y),
        (None, None) => return Err(KRONECKER_SCALARS.into()),
        (Some(m), None) => return Ok(scaled(&m, b)),
        (None, Some(m)) => return Ok(scaled(&m, a)),
    };
    let (rows, cols) = (ma.rows * mb.rows, ma.cols * mb.cols);
    linalg::check_numbers(rows, cols)?;
    let mut items = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        for j in 0..cols {
            items.push(mul(ma.at(i / mb.rows, j / mb.cols).clone(), mb.at(i % mb.rows, j % mb.cols).clone()));
        }
    }
    Ok(Mat { rows, cols, items }.checked()?.into_expr())
}

fn scaled(m: &Mat, s: &Expr) -> Expr {
    Mat { rows: m.rows, cols: m.cols, items: m.items.iter().map(|x| mul(s.clone(), x.clone())).collect() }.into_expr()
}

/// 直和（ブロック対角）。数は 1×1 のブロック
fn direct_sum(a: &Expr, b: &Expr) -> Result<Expr, String> {
    let one = |e: &Expr| Mat::of(e).unwrap_or(Mat { rows: 1, cols: 1, items: vec![e.clone()] });
    let (ma, mb) = (one(a), one(b));
    // 列ベクトル（組）は n × 1 のブロック
    let (rows, cols) = (ma.rows + mb.rows, ma.cols + mb.cols);
    linalg::check_numbers(rows, cols)?;
    let mut items = vec![Expr::Num(0.0); rows * cols];
    for i in 0..ma.rows {
        for j in 0..ma.cols {
            items[i * cols + j] = ma.at(i, j).clone();
        }
    }
    for i in 0..mb.rows {
        for j in 0..mb.cols {
            items[(ma.rows + i) * cols + ma.cols + j] = mb.at(i, j).clone();
        }
    }
    let m = Mat { rows, cols, items }.checked()?;
    // n × 1 になっても行列のまま（組に戻すと、直和がベクトルに見える）
    Ok(Expr::Matrix { rows: m.rows, cols: m.cols, items: m.items })
}

/// 数列 $a_1, \dots, a_{16384}$（`a[k-1]` が $a_k$）の上極限。窓の上限 $s_N = \max_{N \le k \le 4N} a_k$ を `limit::sequence`（`@lim` の $n \to \infty$ と同じ標本・外挿）にかけ、
/// 窓の上限が段のように動いて外挿がそろわない（$\sin n$）ときは、末尾の上限 $\max_{N \le k \le 16384} a_k$ で調べ直す
fn sequence_limsup(a: &[f64], var: &str) -> Result<f64, String> {
    let last = a.len().min(LIMSUP_LAST);
    let window_max = |from: usize, to: usize| a[(from - 1).min(last)..to.min(last)].iter().copied().filter(|v| !v.is_nan()).fold(f64::NEG_INFINITY, f64::max);
    let mut windowed = |xs: &[f64]| Ok(xs.iter().map(|&x| { let n = x as usize; if n < 1 { f64::NAN } else { window_max(n, 4 * n) } }).collect());
    match crate::limit::sequence(&mut windowed, var, false, 1.0).and_then(|(_, r)| r.value()) {
        Ok(v) => Ok(v),
        Err(e) => {
            let mut tail = |xs: &[f64]| Ok(xs.iter().map(|&x| { let n = x as usize; if n < 1 { f64::NAN } else { window_max(n, last) } }).collect());
            crate::limit::sequence(&mut tail, var, false, 1.0).and_then(|(_, r)| r.value()).map_err(|_| e)
        }
    }
}

/// 区間 [lo, hi] の上の f の上限（近づく先 `near` の側へ対数で細かくした格子と等間隔の格子、上位の点のまわりを黄金分割で詰める）。
/// `near` そのものは入れない（穴あきの近傍）
fn window_sup(f: &dyn Fn(&[f64]) -> Vec<f64>, lo: f64, hi: f64, near: Option<f64>) -> f64 {
    if !(hi > lo) {
        return f64::NAN;
    }
    let width = hi - lo;
    let mut xs: Vec<f64> = (0..=SUP_GRID).map(|j| lo + width * j as f64 / SUP_GRID as f64).collect();
    if let Some(a) = near {
        let toward = if (a - lo).abs() <= (a - hi).abs() { 1.0 } else { -1.0 };
        let from = if toward > 0.0 { lo } else { hi };
        xs.extend((1..=200).map(|k| from + toward * width * 2f64.powf(-(k as f64) * 0.25)));
        xs.retain(|&x| x != a);
    }
    let ys = f(&xs);
    let mut order: Vec<usize> = (0..xs.len()).filter(|&i| !ys[i].is_nan()).collect();
    if order.is_empty() {
        return f64::NAN;
    }
    order.sort_by(|&i, &j| ys[j].total_cmp(&ys[i]));
    let mut best = ys[order[0]];
    if best.is_infinite() {
        return best;
    }
    let step = width / SUP_GRID as f64;
    for &i in order.iter().take(4) {
        let x = xs[i];
        // 対数の格子の点は間隔が狭いので、x の近くの間隔で詰める
        let h = if let Some(a) = near { step.min((x - a).abs() * 0.2) } else { step };
        let (mut l, mut r) = ((x - h).max(lo), (x + h).min(hi));
        let g = 0.618_033_988_749_894_9;
        for _ in 0..80 {
            let (c, d) = (r - g * (r - l), l + g * (r - l));
            let v = f(&[c, d]);
            let ok = |p: f64| near != Some(p);
            if ok(c) && !v[0].is_nan() {
                best = best.max(v[0]);
            }
            if ok(d) && !v[1].is_nan() {
                best = best.max(v[1]);
            }
            if v[0].is_nan() || v[1].is_nan() {
                break;
            }
            if v[0] > v[1] {
                r = d;
            } else {
                l = c;
            }
            if r - l <= f64::EPSILON * x.abs().max(1e-300) {
                break;
            }
        }
    }
    best
}
