//! 文字のまま計算した式は両辺で同じでも、とびとびの番号でだけ違う等式の、例外の番号を探す（文書 44）。
//! $\int_0^{2\pi}\cos((n-3)x)\,dx$ の原始関数は $n-3$ で割るので、式の計算は $n=3$ を見落とす。割る式は、式に出てくる番号と整数の和か差なので、
//! 例外の番号は、式の中の整数の絶対値の和 $S$ までにある（文字が 2 つなら $m=\pm kn+c$、$|c|\le S$）

use super::letters::value;
use super::shown;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 例外の番号と、そこでの両辺の値
pub(super) struct Stray {
    pub at: Vec<(String, f64)>,
    pub left: C,
    pub right: C,
}

impl Stray {
    /// `n = 3`・`m = 2、n = 1`
    pub fn when(&self) -> String {
        self.at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))).collect::<Vec<_>>().join("、")
    }

    pub fn values(&self) -> String {
        both(self.left, self.right)
    }
}

/// `左辺 2πi の値・右辺 0`（相手より十分に小さい端数は 0 と書く）
pub(super) fn both(l: C, r: C) -> String {
    let small = 1e-9 * l.norm().max(r.norm());
    // 整数は端数でない（左辺 1・右辺 2³² − 1 の 1 を 0 と書かない）
    let tidy = |v: f64| if v.abs() <= small && v.fract() != 0.0 { 0.0 } else { v };
    let text = |v: C| match (tidy(v.re), tidy(v.im)) {
        (re, 0.0) => shown(re),
        (0.0, im) => format!("{} i", shown(im)),
        (re, im) => format!("{} {} {} i", shown(re), if im < 0.0 { "−" } else { "+" }, shown(im.abs())),
    };
    format!("左辺 {}・右辺 {}", text(l), text(r))
}

/// 数を入れた両辺が違うか（数値の積分などを通った値は、その誤差より十分に大きく違うときだけ）
/// 積分の誤差が目標に届かなかった値もあるので、書き出すと同じ字になる差は、違いと言わない（「左辺 2.921195・右辺 2.921195」の反例を出さない）
pub(super) fn differ(l: (C, bool), r: (C, bool)) -> bool {
    if (l.0 - r.0).norm() < 1e-6 * l.0.norm().max(r.0.norm()) && shown(l.0.re) == shown(r.0.re) && shown(l.0.im) == shown(r.0.im) {
        return false;
    }
    (l.0 - r.0).norm() > if l.1 || r.1 { 1e-4 } else { 1e-8 } * l.0.norm().max(r.0.norm()).max(1.0)
}

/// 式の中の整数の、絶対値の和
fn numbers(e: &Expr) -> f64 {
    let sum = std::cell::Cell::new(0.0);
    let _ = e.rewrite(&|x| {
        if let Expr::Num(v) = x {
            sum.set(sum.get() + v.abs().ceil());
        }
        None
    });
    sum.get()
}

/// 波の番号 $n$ のずれの大きさの上限: $\cos(3x)\cos((n-2)x)$ なら 5、$\sin^3x\cos nx$ なら 4
fn reach(e: &Expr, whole: &[String]) -> f64 {
    let lettered = |e: &Expr| whole.iter().any(|n| e.uses_var(n));
    match e {
        Expr::Num(_) | Expr::Var(_) | Expr::Const(_) => 0.0,
        Expr::Neg(a) => reach(a, whole),
        Expr::Bin(BinOp::Pow, b, p) => match (&**b, &**p) {
            (b, Expr::Num(p)) => reach(b, whole) * p.abs().ceil(),
            (Expr::Const(_) | Expr::Num(_), p) => numbers(p).max(1.0),
            (b, p) => reach(b, whole) + numbers(p).max(1.0),
        },
        Expr::Bin(_, a, b) => reach(a, whole) + reach(b, whole),
        Expr::Call(Func::Sign, a) => a.iter().map(numbers).sum(),
        Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Conj, a) => a.iter().map(|a| reach(a, whole)).sum(),
        Expr::Call(_, a) => a.iter().map(|a| numbers(a).max(1.0)).sum(),
        Expr::Binder { args, body, .. } => args.iter().filter(|a| lettered(a)).map(numbers).sum::<f64>() + reach(body, whole),
        e => numbers(e),
    }
}

/// 番号に掛かる整数（$m-2n$ の 2）
fn multiples(e: &Expr, whole: &[String], out: &mut Vec<f64>) {
    let found = std::cell::RefCell::new(out);
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Mul, a, b) = x {
            for (v, n) in [(a, b), (b, a)] {
                if let (Expr::Num(v), true) = (&**v, whole.iter().any(|w| n.uses_var(w))) {
                    found.borrow_mut().push(v.abs());
                }
            }
        }
        None
    });
}

/// 調べた結果: 例外（無ければ None）・候補を全部調べたか・時間が足りずに飛ばした番号が無いか
pub(super) fn find(sides: [&Expr; 2], free: &[String], whole: &[String], params: &Params) -> (Option<Stray>, bool, bool) {
    if whole.is_empty() {
        return (None, true, true);
    }
    let sum = sides.iter().map(|e| reach(e, whole)).sum::<f64>() + 1.0;
    let mut sizes = Vec::new();
    sides.iter().for_each(|e| multiples(e, whole, &mut sizes));
    let most = if whole.len() == 1 { 60.0 } else { 12.0 };
    let reach = sum.min(most) as i64;
    let mut all = sum <= most && whole.len() <= 2;
    let mut tries: Vec<Vec<i64>> = Vec::new();
    // 0 に近い番号から（反例を小さい番号で言う）
    let near = || (0..=reach).flat_map(|c| if c == 0 { vec![0] } else { vec![c, -c] });
    let far = |k: usize| reach + 3 + 2 * k as i64;
    match whole.len() {
        1 => tries.extend(near().map(|c| vec![c])),
        n => {
            let mut steps: Vec<i64> = sizes.iter().map(|v| *v as i64).filter(|v| (2..=4).contains(v)).chain([1]).collect();
            steps.sort_unstable();
            steps.dedup();
            let start: Vec<i64> = (0..n).map(far).collect();
            for (a, b) in (0..n).flat_map(|a| (0..n).filter(move |b| *b != a).map(move |b| (a, b))) {
                for c in near() {
                    let with = |v: i64, base: i64| {
                        let mut at = start.clone();
                        at[b] = base;
                        at[a] = v;
                        at
                    };
                    tries.push(with(c, far(b)));
                    for k in &steps {
                        tries.push(with(k * 2 + c, 2));
                        tries.push(with(-k * 2 + c, 2));
                    }
                }
            }
            tries.sort_by_key(|t| t.iter().map(|v| v.abs()).sum::<i64>());
            tries.dedup();
        }
    }
    let started = crate::timing::now_ms();
    let mut timely = true;
    for at in tries {
        let now = crate::timing::now_ms();
        if now - started > 1500.0 {
            (all, timely) = (false, false);
            break;
        }
        let mut p = params.clone();
        for (k, n) in free.iter().enumerate() {
            let v = whole.iter().position(|w| w == n).map_or(0.7 + 0.6 * k as f64, |i| at[i] as f64);
            p.insert(n.clone(), num_complex::Complex64::new(v, 0.0));
        }
        if !crate::textbook::letter_conditions::allows(&p) {
            continue;
        }
        let (Some(l), Some(r)) = (value(sides[0], &p), value(sides[1], &p)) else {
            // 値の無い番号でなく、時間のかかる積分を途中でやめた番号
            if crate::timing::now_ms() - now > 200.0 {
                (all, timely) = (false, false);
            }
            continue;
        };
        if differ(l, r) {
            let at = whole.iter().zip(&at).map(|(n, v)| (n.clone(), *v as f64)).collect();
            return (Some(Stray { at, left: l.0, right: r.0 }), all, timely);
        }
    }
    (None, all, timely)
}
