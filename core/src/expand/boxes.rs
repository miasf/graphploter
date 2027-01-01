//! 次元が文字の箱の上の積分 $\int_{[a,b]^n}f(x)\,dx$（$x=(x_1,\dots,x_n)$。`@boxint(x;a;b;n)(中身)`）。
//!
//! 中身の Σ・Π を番号ごとに開いてから、1 変数ずつの積分の式に分ける（[`Splitter`]）:
//! - 使う変数の重ならない因子は、別々の積分の積（$\prod_i(1+x_i)$ は $\left(\int_0^1(1+v)\,dv\right)^n$）。指数の和は積に
//! - 和は項ごと。使わない変数の分は幅 $b-a$（$\sum_ix_i^2$ は $n\int_0^1v^2dv$）
//! - 1 変数ずつの和のべき $\left(\sum_ig(x_i)\right)^k$ は、$\int g^j$（$j\le k$）の多項式。因子 $\prod_iw(x_i)$ が掛かっていてもよい
//! - ほかの積は、和を開いてから。どうしても残る 2 変数以上の因子は、その変数だけの重積分（[`super::many`]）
//!
//! 同じ積分は 1 つにまとめるので、$n=100$ でも 1 変数の積分 1 つ。できた式は、数値の道も厳密値の道もそのまま計算する。
//! $n$ に上限は無い

use std::collections::BTreeSet;

use super::*;
use crate::diff::{add, div, mul, pow, sub};

/// 命令の名前
pub(crate) const BOX: &str = "boxint";
/// 中身の成分 $x_i$（`boxat:x` の引数は [番号, 次元]）
const PART: &str = "boxat:";
/// 和を開く手数の目安（超えたら、残りは重積分のまま）
const STEPS: usize = 20_000;

/// 格子の点で積む次元（これより多い、分かれない積分は乱数の点で）
const GRID_DIMS: usize = 6;

const ENDLESS: &str = "限りなく広がる範囲で、中身に出てこない変数があるので、積分は有限になりません";

/// 成分 $x_i$ の値（変数 `#x1` など）。`op` がこの節の名前でなければ `None`
pub(super) fn part(x: &mut Expander, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    let var = op.strip_prefix(PART)?;
    let [index, Expr::Num(n)] = args else { return Some(Err("内部エラー: 箱の積分の成分".into())) };
    Some(x.integer(index, &format!("{var} の番号")).and_then(|k| {
        // 0 次元の箱は 1 点で、成分は無い（数列 I_n の n = 0 の項だけが無くなる）
        if *n == 0.0 {
            return Ok(Expr::Num(f64::NAN));
        }
        if k < 1 || k as f64 > *n {
            return Err(format!("{var}_{k} はありません（{var} の成分は {var}_1 から {var}_{n} までです）"));
        }
        Ok(Expr::Var(format!("#{var}{k}")))
    }))
}

/// 箱の上の積分を、1 変数の積分の式に（`exact` なら、途中を数にしない）
pub(crate) fn separated(x: &mut Expander, var: &str, args: &[Expr], body: &Expr, exact: bool) -> Result<Expr, String> {
    let [lo, hi, n, written @ ..] = args else { return Err("内部エラー: 箱の積分の形".into()) };
    let n = x.integer(n, "積分する次元")?;
    if n < 0 {
        return Err(format!("積分する次元は 0 以上の整数にしてください（今は {n}）"));
    }
    let (lo, hi) = (x.scalar(lo)?, x.scalar(hi)?);
    // 次元を書いた文字（数列 I_n の番号のときも、名前が残っている）
    let size = written.first().and_then(|t| if let Expr::Text(t) = t { Some((t.as_str(), n as f64)) } else { None });
    let body = opened(x.defs, body, var, size, 0);
    if let Some(e) = alike(x, var, &body, n, &lo, &hi)? {
        return Ok(e);
    }
    let whole = || match n {
        1 => Expr::Var(format!("#{var}1")),
        n => Expr::Tuple((1..=n).map(|k| Expr::Var(format!("#{var}{k}"))).collect()),
    };
    let put = |e: &Expr| match e {
        Expr::Index { name, index } if name == var => Some(Expr::Op { op: format!("{PART}{var}"), args: vec![(**index).clone(), Expr::Num(n as f64)] }),
        // x そのもの（|x|^2・a·x）は、成分を並べたベクトル
        Expr::Var(v) if v == var => Some(whole()),
        _ => None,
    };
    let e = x.scalar(&body.rewrite(&put))?;
    if matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) {
        return Err(format!("箱の上の積分の中身は、数にしてください（{var}_i や Σ・Π・|{var}| を使います）"));
    }
    let v = letter(x, &[&e, &lo, &hi]);
    let endless = lo.infinity_sign().is_some() || hi.infinity_sign().is_some();
    let width = if endless { Expr::Num(f64::INFINITY) } else { sub(hi.clone(), lo.clone()) };
    let mut s = Splitter { x, prefix: format!("#{var}"), v, lo, hi, width, endless, exact, steps: STEPS };
    let (value, used) = s.go(&e)?;
    s.widened(value, n as usize - used.len())
}

/// 全部の番号に同じ式の並ぶ積 $\prod_{i=1}^ng(x_i)$・和 $\sum_{i=1}^ng(x_i)$ は、開かずに $\left(\int g\right)^n$・$n\int g\cdot(b-a)^{n-1}$（項の数によらない）。
/// 番号が $g$ のほかの所にも出る・範囲が違うなら `None`（1 つずつ開く道へ）
fn alike(x: &mut Expander, var: &str, body: &Expr, n: i64, lo: &Expr, hi: &Expr) -> Result<Option<Expr>, String> {
    let Expr::Binder { op, var: i, args, body } = body else { return Ok(None) };
    let ([from, to], true, true) = (args.as_slice(), matches!(op.as_str(), "sum" | "prod"), n > 0) else { return Ok(None) };
    let infinite = lo.infinity_sign().or(hi.infinity_sign()).is_some();
    if x.integer(from, "番号の範囲の初め")? != 1 || x.integer(to, "番号の範囲の終わり")? != n || (op == "sum" && infinite && n > 1) {
        return Ok(None);
    }
    // 番号の文字 i は、虚数単位の i と読まれていることがある
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == i) || (i == "i" && matches!(e, Expr::Const(crate::parser::Constant::I)));
    let v = format!("#{var}");
    let g = body.rewrite(&|e| match e {
        Expr::Index { name, index } if name == var && own(index) => Some(Expr::Var(v.clone())),
        _ => None,
    });
    let left = std::cell::Cell::new(false);
    let _ = g.rewrite(&|e| {
        left.set(left.get() || own(e) || matches!(e, Expr::Index { name, .. } | Expr::Var(name) if name == var));
        None
    });
    if left.get() || crate::parser::uses_i(&g) {
        return Ok(None);
    }
    let g = x.scalar(&g)?;
    let name = letter(x, &[&g, lo, hi]);
    let g = g.substitute(&|n| (n == v).then(|| Expr::Var(name.clone())));
    let one = Expr::Binder { op: "int".into(), var: name, args: vec![lo.clone(), hi.clone()], body: Box::new(g) };
    let n = n as usize;
    Ok(Some(if op == "prod" { power(one, n) } else { mul(Expr::Num(n as f64), mul(one, power(sub(hi.clone(), lo.clone()), n - 1))) }))
}

/// 1 変数の積分の文字（式・スライダーに出てこないもの）
fn letter(x: &Expander, used: &[&Expr]) -> String {
    let free = |name: &str| !used.iter().any(|e| e.uses_var(name)) && !x.params.contains_key(name);
    ["v", "w", "s", "u", "q"].into_iter().find(|v| free(v)).unwrap_or("#v").to_string()
}

/// 成分を使う自分の関数 $f(x)=\prod_i(1+x_i)$ に `var` をそのまま渡した所を、右辺に開く（`x` の成分は、箱の上の積分だけが知っている）。
/// 右辺の文字 $n$ が次元の文字と同じなら、この積分の次元（$I_n=\int_{[0,1]^n}f(x)\,dx$ の $f$ は、番号ごとに $n$ 個の成分の関数）
fn opened(defs: &Defs, e: &Expr, var: &str, size: Option<(&str, f64)>, depth: usize) -> Expr {
    if depth > 32 {
        return e.clone();
    }
    e.rewrite(&|e| {
        let Expr::Apply { name, primes: 0, args } = e else { return None };
        let Some(Def::Function { args: params, body }) = defs.get(name).filter(|_| !defs.returns(name)) else { return None };
        if params.len() != args.len() {
            return None;
        }
        // x_i の x に渡した仮引数
        let whole: Vec<&String> = params.iter().zip(args).filter(|(_, a)| matches!(a, Expr::Var(v) if v == var)).map(|p| p.0).collect();
        let used = std::cell::Cell::new(false);
        let body = body.rewrite(&|b| match b {
            Expr::Index { name, index } if whole.contains(&name) => {
                used.set(true);
                Some(Expr::Index { name: var.into(), index: index.clone() })
            }
            // x_1 は 1 つの名前で届く
            Expr::Var(v) => {
                let (head, digits) = split_subscript(v)?;
                let k: f64 = digits.parse().ok().filter(|_| whole.iter().any(|w| *w == head))?;
                used.set(true);
                Some(Expr::Index { name: var.into(), index: Box::new(Expr::Num(k)) })
            }
            _ => None,
        });
        let deeper = opened(defs, &body, var, size, depth + 1);
        let put = |n: &str| match params.iter().position(|p| p == n) {
            Some(k) => Some(args[k].clone()),
            None => size.filter(|s| s.0 == n).map(|s| Expr::Num(s.1)),
        };
        (used.get() || deeper != body).then(|| deeper.substitute(&put))
    })
}

type Used = BTreeSet<usize>;

struct Splitter<'a, 'b> {
    x: &'a mut Expander<'b>,
    prefix: String,
    /// 1 変数の積分の文字
    v: String,
    lo: Expr,
    hi: Expr,
    width: Expr,
    endless: bool,
    exact: bool,
    steps: usize,
}

/// 同じ 1 変数の因子・項の組: (和の中身 g, 重み w, 個数)
type Class = (Expr, Expr, usize);

impl Splitter<'_, '_> {
    /// 式の使う成分の番号
    fn used(&self, e: &Expr) -> Used {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().filter_map(|n| n.strip_prefix(&self.prefix)?.parse().ok()).collect()
    }

    /// 使わない変数 `k` 個の分の幅を掛ける
    fn widened(&self, value: Expr, k: usize) -> Result<Expr, String> {
        if k == 0 || value == Expr::Num(0.0) {
            return Ok(value);
        }
        if self.endless {
            return Err(ENDLESS.into());
        }
        Ok(mul(value, power(self.width.clone(), k)))
    }

    /// 使う変数だけで積分した値と、使った変数
    fn go(&mut self, e: &Expr) -> Result<(Expr, Used), String> {
        let used = self.used(e);
        match used.len() {
            0 => return Ok((e.clone(), used)),
            1 => return Ok((self.single(e), used)),
            _ => {}
        }
        let mut terms = Vec::new();
        summands(e, 1.0, &mut terms);
        if terms.len() > 1 {
            return Ok((self.sum(&terms, &used)?, used));
        }
        let (sign, e) = terms.remove(0);
        let mut all = Vec::new();
        factors(&e, &mut all);
        let value = self.product(all)?;
        Ok((mul(Expr::Num(sign), value), used))
    }

    /// 項ごとの積分の和（`used` の変数の全部で）
    fn sum(&mut self, terms: &[(f64, Expr)], used: &Used) -> Result<Expr, String> {
        // 同じ値・同じ残りの変数の数の項は、個数にまとめる
        let mut kinds: Vec<(Expr, usize, f64)> = Vec::new();
        for (sign, t) in terms {
            let (v, own) = self.go(t)?;
            let rest = used.len() - own.len();
            match kinds.iter_mut().find(|k| k.1 == rest && k.0 == v) {
                Some(k) => k.2 += sign,
                None => kinds.push((v, rest, *sign)),
            }
        }
        let mut out = Expr::Num(0.0);
        for (v, rest, count) in kinds {
            if count != 0.0 {
                out = add(out, mul(Expr::Num(count), self.widened(v, rest)?));
            }
        }
        Ok(out)
    }

    /// 因子の積の積分（因子の使う変数の全部で）
    fn product(&mut self, all: Vec<Expr>) -> Result<Expr, String> {
        // 変数を共有する因子どうしをまとめる
        let mut groups: Vec<(Used, Vec<Expr>)> = Vec::new();
        let mut out = Expr::Num(1.0);
        let mut home: BTreeMap<usize, usize> = BTreeMap::new();
        for f in all {
            let mut own = self.used(&f);
            if own.is_empty() {
                out = mul(out, f);
                continue;
            }
            let near: BTreeSet<usize> = own.iter().filter_map(|v| home.get(v).copied()).collect();
            let mut items = Vec::new();
            for g in near {
                let (u, i) = std::mem::take(&mut groups[g]);
                own.extend(u);
                items.extend(i);
            }
            items.push(f);
            own.iter().for_each(|v| {
                home.insert(*v, groups.len());
            });
            groups.push((own, items));
        }
        let mut kinds: Vec<(Expr, usize)> = Vec::new();
        for (used, items) in groups.into_iter().filter(|g| !g.1.is_empty()) {
            let v = self.group(&used, items)?;
            match kinds.iter_mut().find(|k| k.0 == v) {
                Some(k) => k.1 += 1,
                None => kinds.push((v, 1)),
            }
        }
        Ok(kinds.into_iter().fold(out, |out, (v, n)| mul(out, power(v, n))))
    }

    /// 変数でつながった因子の積の積分
    fn group(&mut self, used: &Used, items: Vec<Expr>) -> Result<Expr, String> {
        if used.len() == 1 {
            return Ok(self.single(&joined(items)));
        }
        let (own, wide): (Vec<Expr>, Vec<Expr>) = items.into_iter().partition(|f| self.used(f).len() == 1);
        // 1 変数ずつの和のべき × 1 変数ずつの重み
        if let [one] = wide.as_slice() {
            if let Some(v) = self.moment(used, one, &own)? {
                return Ok(v);
            }
        }
        // 和を 1 つ開く
        for (k, f) in wide.iter().enumerate() {
            let (base, more) = match f {
                Expr::Bin(BinOp::Pow, a, n) => match whole(n) {
                    Some(n) => (&**a, n - 1),
                    None => continue,
                },
                f => (f, 0),
            };
            let mut terms = Vec::new();
            summands(base, 1.0, &mut terms);
            if terms.len() < 2 || self.steps < terms.len() {
                continue;
            }
            self.steps -= terms.len();
            let mut rest: Vec<Expr> = own.iter().chain(wide[..k].iter()).chain(&wide[k + 1..]).cloned().collect();
            if more > 0 {
                rest.push(pow(base.clone(), Expr::Num(more as f64)));
            }
            let rest = joined(rest);
            let terms: Vec<(f64, Expr)> = terms.into_iter().map(|(s, t)| (s, mul(t, rest.clone()))).collect();
            return self.sum(&terms, used);
        }
        // 分けられない: 残った変数だけの重積分
        if used.len() > GRID_DIMS && !self.endless && !self.exact {
            if let Some(v) = self.scattered(used, &joined(own.iter().chain(&wide).cloned().collect()))? {
                return Ok(v);
            }
        }
        let names: Vec<Expr> = used.iter().map(|k| Expr::Var(format!("{}{k}", self.prefix))).collect();
        let mut args = vec![Expr::Tuple(names.clone())];
        args.extend(names.into_iter().map(|v| Expr::Op { op: "rel:≤≤".into(), args: vec![self.lo.clone(), v, self.hi.clone()] }));
        args.push(joined(own.into_iter().chain(wide).collect()));
        Ok(Expr::Op { op: "intset".into(), args })
    }

    /// 変数の多い、分かれない積分: 箱の中の乱数の点での平均（点の数は次元によらない。誤差の目安は、値の散らばりから標準誤差の 3 倍）。
    /// 座標などの文字が残る・端が数にならないなら `None`
    fn scattered(&mut self, used: &Used, f: &Expr) -> Result<Option<Expr>, String> {
        use crate::timing::{resume, save, Resumed};
        const POINTS: usize = 1 << 20;
        const BLOCK: usize = 1 << 13;
        let names: Vec<String> = used.iter().map(|k| format!("{}{k}", self.prefix)).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let (Ok(prog), Some([lo, hi])) = (crate::eval::Program::compile_with(f, &refs, self.x.params), numbers(&[self.lo.clone(), self.hi.clone()], self.x.params).and_then(|v| <[f64; 2]>::try_from(v).ok())) else { return Ok(None) };
        prog.used_params().iter().for_each(|p| note_param(p));
        let key = crate::timing::digest(&[&"box integral", f, &lo.to_bits(), &hi.to_bits(), &prog.used_params().iter().map(|p| self.x.params.get(p).map(|c| c.re.to_bits())).collect::<Vec<_>>()]);
        // (点の数, 値の和, 2 乗の和)。頼みの持ち時間を過ぎたら、続きは次の頼みで
        let (mut state, paused) = match resume::<(usize, f64, f64)>(&key) {
            Resumed::Done(s) => (s, false),
            Resumed::Paused(s) => (s, true),
            Resumed::Continue(s) => (s.unwrap_or((0, 0.0, 0.0)), false),
        };
        let time = crate::timing::job();
        while state.0 < POINTS && !paused {
            let cols: Vec<Vec<f64>> = (0..names.len()).map(|k| {
                (state.0..state.0 + BLOCK).map(|s| lo + (hi - lo) * fieldnum::dist::Draws::new(1, k as u64 + 1, 0, s as u64).next()).collect()
            }).collect();
            let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut out = vec![0.0; BLOCK];
            prog.eval_batch_real(&ins, &mut out);
            if out.iter().any(|v| !v.is_finite()) {
                return Err("積分する範囲の中に、中身の値が決まらない所があります".into());
            }
            state = (state.0 + BLOCK, state.1 + out.iter().sum::<f64>(), state.2 + out.iter().map(|v| v * v).sum::<f64>());
            save(&key, state, state.0 >= POINTS);
            if time.out_of_time() {
                break;
            }
        }
        let count = state.0 as f64;
        if state.0 < POINTS {
            crate::timing::note_unfinished(&format!("乱数の点 {} 個まで", crate::timing::count_text(count)));
        }
        let mean = state.1 / count;
        let volume = (hi - lo).powi(names.len() as i32);
        let error = 3.0 * ((state.2 / count - mean * mean).max(0.0) / count).sqrt() * volume.abs();
        add_note(&format!("1 変数ずつに分かれない {} 変数の積分なので、乱数の点 {} 個での近似。誤差の目安 ±{error:.1e}", names.len(), crate::timing::count_text(count)));
        Ok(Some(Expr::Num(mean * volume)))
    }

    /// 変数 1 つだけの式の積分
    fn single(&self, e: &Expr) -> Expr {
        self.over(self.renamed(e))
    }

    /// 成分の番号によらない式に（$x_1^2$ も $x_2^2$ も $v^2$）
    fn renamed(&self, e: &Expr) -> Expr {
        e.substitute(&|n| n.strip_prefix(&self.prefix).and_then(|k| k.parse::<usize>().ok()).map(|_| Expr::Var(self.v.clone())))
    }

    fn over(&self, body: Expr) -> Expr {
        if !self.endless && !body.uses_var(&self.v) {
            return mul(body, self.width.clone());
        }
        Expr::Binder { op: "int".into(), var: self.v.clone(), args: vec![self.lo.clone(), self.hi.clone()], body: Box::new(body) }
    }

    /// $\left(c+\sum_ig_i(x_i)\right)^k\prod_iw_i(x_i)$ の積分。この形でなければ `None`
    fn moment(&mut self, used: &Used, f: &Expr, weights: &[Expr]) -> Result<Option<Expr>, String> {
        let (base, k) = match f {
            Expr::Bin(BinOp::Pow, a, n) => match whole(n) {
                Some(n) => (&**a, n),
                None => return Ok(None),
            },
            f => (f, 1),
        };
        let mut terms = Vec::new();
        summands(base, 1.0, &mut terms);
        if terms.len() < 2 {
            return Ok(None);
        }
        let zero = || Expr::Num(0.0);
        let mut constant = zero();
        let mut by: BTreeMap<usize, (Expr, Expr)> = used.iter().map(|k| (*k, (zero(), Expr::Num(1.0)))).collect_tree();
        for (s, t) in terms {
            let own = self.used(&t);
            let t = mul(Expr::Num(s), t);
            match (own.len(), own.first()) {
                (0, _) => constant = add(constant, t),
                (1, Some(v)) => {
                    let g = &mut by.entry(*v).or_insert((zero(), Expr::Num(1.0))).0;
                    *g = add(std::mem::replace(g, zero()), self.renamed(&t));
                }
                _ => return Ok(None),
            }
        }
        for w in weights {
            let Some(v) = self.used(w).first().copied() else { continue };
            let g = &mut by.entry(v).or_insert((zero(), Expr::Num(1.0))).1;
            *g = mul(std::mem::replace(g, zero()), self.renamed(w));
        }
        let mut classes: Vec<Class> = Vec::new();
        for (g, w) in by.into_values() {
            match classes.iter_mut().find(|c| c.0 == g && c.1 == w) {
                Some(c) => c.2 += 1,
                None => classes.push((g, w, 1)),
            }
        }
        // 組が多いと、べきの式が大きくなるので、積分を先に数にする
        let settle = classes.len() > 3 && k > 1 || k > 8;
        if settle && self.exact {
            return Err("和のべきの項が多く、厳密値の式にできません".into());
        }
        // 初めは定数 c だけの和: c^j
        let mut sum: Vec<Expr> = (0..=k).map(|j| power(constant.clone(), j)).collect();
        if settle {
            sum = sum.iter().map(|e| self.x.scalar(e)).collect::<Result<_, _>>()?;
        }
        for (g, w, count) in classes {
            let mut ints = Vec::with_capacity(k + 1);
            for j in 0..=k {
                let e = self.over(mul(power(g.clone(), j), w.clone()));
                if self.endless && e.infinity_sign().is_some() {
                    return Err(ENDLESS.into());
                }
                ints.push(if settle { self.x.scalar(&e)? } else { e });
            }
            let own = copies(&ints, count);
            sum = (0..=k).map(|j| (0..=j).fold(zero(), |s, i| add(s, mul(Expr::Num(binomial(j, i)), mul(sum[j - i].clone(), own[i].clone()))))).collect();
        }
        Ok(sum.pop())
    }
}

/// $\int(\sum_{i\le m}g(x_i))^j$（$j=0,\dots,k$）を、$I_j=\int g^j$ の多項式に
fn copies(ints: &[Expr], m: usize) -> Vec<Expr> {
    fn walk(ints: &[Expr], j: usize, left: usize, room: usize, size: f64, e: Expr, out: &mut Expr) {
        if j == 0 {
            if left == 0 {
                let term = mul(Expr::Num(size), mul(e, power(ints[0].clone(), room)));
                *out = add(std::mem::replace(out, Expr::Num(0.0)), term);
            }
            return;
        }
        // j 乗の積分を c 回使う: 組の数は (room から c 個) × (left 個から j 個ずつ c 組)
        let (mut ways, mut left, mut room) = (size, left, room);
        for c in 0.. {
            walk(ints, j - 1, left, room, ways, mul(e.clone(), power(ints[j].clone(), c)), out);
            if left < j || room == 0 {
                break;
            }
            ways = ways * binomial(left, j) * room as f64 / (c + 1) as f64;
            left -= j;
            room -= 1;
        }
    }
    (0..ints.len()).map(|k| {
        let mut out = Expr::Num(0.0);
        walk(ints, k, k, m, 1.0, Expr::Num(1.0), &mut out);
        out
    }).collect()
}

fn binomial(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |c, j| c * (n - j) as f64 / (j + 1) as f64)
}

fn power(e: Expr, k: usize) -> Expr {
    match (&e, k) {
        (_, 0) => Expr::Num(1.0),
        (Expr::Num(v), _) if *v == 0.0 || *v == 1.0 => e,
        _ => pow(e, Expr::Num(k as f64)),
    }
}

/// 1 以上の整数の指数
fn whole(e: &Expr) -> Option<usize> {
    let Expr::Num(v) = e else { return None };
    (v.fract() == 0.0 && (1.0..=1e6).contains(v)).then_some(*v as usize)
}

fn joined(items: Vec<Expr>) -> Expr {
    items.into_iter().reduce(mul).unwrap_or(Expr::Num(1.0))
}

/// 和の項（符号・数の係数つき）
fn summands(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            summands(a, sign, out);
            summands(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            summands(a, sign, out);
            summands(b, -sign, out);
        }
        Expr::Neg(a) => summands(a, -sign, out),
        // 数の係数の掛かった和 2(x + y)
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(c), s) | (s, Expr::Num(c)) if matches!(s, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) => summands(s, sign * c, out),
            _ => out.push((sign, e.clone())),
        },
        e => out.push((sign, e.clone())),
    }
}

/// 積の因子。整数のべき・逆数・指数の和・絶対値も、因子ごとに
fn factors(e: &Expr, out: &mut Vec<Expr>) {
    let each = |a: &Expr, f: &dyn Fn(Expr) -> Expr, out: &mut Vec<Expr>| {
        let mut inner = Vec::new();
        factors(a, &mut inner);
        out.extend(inner.into_iter().map(f));
    };
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, out);
            each(b, &|f| div(Expr::Num(1.0), f), out);
        }
        Expr::Neg(a) => {
            out.push(Expr::Num(-1.0));
            factors(a, out);
        }
        Expr::Bin(BinOp::Pow, a, k) if whole(k).is_some() => each(a, &|f| pow(f, (**k).clone()), out),
        // c^{s + t} = c^s c^t（底が正の数のとき）
        Expr::Bin(BinOp::Pow, a, k) if matches!(&**a, Expr::Const(crate::parser::Constant::E)) || matches!(&**a, Expr::Num(c) if *c > 0.0) => {
            let mut terms = Vec::new();
            summands(k, 1.0, &mut terms);
            out.extend(terms.into_iter().map(|(s, t)| pow((**a).clone(), mul(Expr::Num(s), t))));
        }
        Expr::Call(crate::functions::Func::Exp, args) if args.len() == 1 => {
            let mut terms = Vec::new();
            summands(&args[0], 1.0, &mut terms);
            out.extend(terms.into_iter().map(|(s, t)| Expr::Call(crate::functions::Func::Exp, vec![mul(Expr::Num(s), t)])));
        }
        Expr::Call(crate::functions::Func::Abs, args) if args.len() == 1 => each(&args[0], &|f| Expr::Call(crate::functions::Func::Abs, vec![f]), out),
        e => out.push(e.clone()),
    }
}
