//! 文字（スライダー）の入った行列の、文字の値による場合の表（文書 37 の LN3）。計算の芯は `fieldnum::elimination::letters`。
//!
//! 成分は、スライダーの文字の多項式の分数（$\frac{1}{a-1}$ なら、初めから $a\ne1$）。√ や sin の中に文字があれば、表は出さない

use fieldnum::elimination::letters::{cases, ratio, Leaf, Poly, Trouble};

use super::plan::{Problem, Right};
use crate::eval::Params;
use crate::parser::{BinOp, Expr};

/// 場合 1 つの文
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Case {
    /// 「a = 1」「b ≠ 0」
    pub conditions: Vec<String>,
    /// たどった枝: 調べた式と、0 でないとしたか
    pub path: Vec<(String, bool)>,
    pub rank: usize,
    /// 「解は 1 つ: x = (…)」
    pub verdict: String,
    /// 簡約した階段形
    pub result: Vec<String>,
    /// 今のスライダーの値が、この場合か
    pub now: bool,
}

/// 場合の表。文字が無ければ None、作れなければ理由
pub(super) fn table(p: &Problem, params: &Params) -> Option<Result<Vec<Case>, String>> {
    let mut names = Vec::new();
    p.items.iter().for_each(|e| e.collect_vars(&mut names));
    names.sort();
    names.dedup();
    if names.is_empty() {
        return None;
    }
    let n = names.len();
    let all: Result<Vec<(Poly, Poly)>, Option<Trouble>> = p.items.iter().map(|e| read(e, &names).map_err(Some)?.ok_or(None)).collect();
    let told = |t: Trouble| match t {
        Trouble::Big => "場合の表は作れません（計算が大きすぎます）",
        Trouble::Tangled => "場合の表は作れません（文字の条件が絡み合って、1 つずつに分けきれません）",
        Trouble::Many => "場合の表は作れません（場合が多すぎます）",
    };
    let all = match all {
        Ok(v) => v,
        Err(None) => return Some(Err("成分が文字の多項式の分数でないので、場合の表は出せません".into())),
        Err(Some(t)) => return Some(Err(told(t).into())),
    };
    let leaves = (|| {
        let mut rows = Vec::with_capacity(p.rows);
        let mut apart: Vec<Poly> = Vec::new();
        for i in 0..p.rows {
            let line = &all[i * p.cols..(i + 1) * p.cols];
            let mut dens: Vec<&Poly> = Vec::new();
            for (_, d) in line {
                if !dens.contains(&d) {
                    dens.push(d);
                }
            }
            let mut common = Poly::constant(n, 1);
            for d in &dens {
                common = common.mul(d)?;
                if d.as_constant().is_none() && !apart.contains(d) {
                    apart.push((*d).clone());
                }
            }
            rows.push(line.iter().map(|(a, d)| Ok(ratio(&a.mul(&common)?, d)?.0)).collect::<Result<Vec<_>, Trouble>>()?);
        }
        cases(rows, p.lead, &apart)
    })();
    let leaves = match leaves {
        Ok(v) => v,
        Err(t) => return Some(Err(told(t).into())),
    };
    let shown: Vec<&str> = names.iter().map(|n| letter(n)).collect();
    let at: Vec<f64> = names.iter().map(|n| params.get(n).map_or(f64::NAN, |c| c.re)).collect();
    // 条件の境目にちょうど乗っているか（スライダーの値は小数なので、丸めの分だけ見る）
    let now = leaves.iter().position(|l| l.holds(&at, 0.0)).or_else(|| leaves.iter().position(|l| l.holds(&at, 1e-12)));
    Some(Ok(leaves.iter().enumerate().map(|(k, l)| told_case(p, l, &shown, now == Some(k))).collect()))
}

/// 見せる文字（`alpha` → α など）
fn letter(name: &str) -> &str {
    const GREEK: [(&str, &str); 14] = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("lambda", "λ"),
        ("mu", "μ"), ("nu", "ν"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("omega", "ω"), ("theta", "θ"),
    ];
    GREEK.iter().find(|g| g.0 == name).map_or(name, |g| g.1)
}

fn read(e: &Expr, names: &[String]) -> Result<Option<(Poly, Poly)>, Trouble> {
    let n = names.len();
    let one = || Poly::constant(n, 1);
    Ok(match e {
        Expr::Num(v) => crate::linalg::literal_rat(*v).and_then(|r| {
            let (p, q) = (r.0.numerator().to_string().parse().ok()?, r.0.denominator().to_string().parse().ok()?);
            Some((Poly::constant(n, p), Poly::constant(n, q)))
        }),
        Expr::Var(v) => names.iter().position(|m| m == v).map(|k| (Poly::var(n, k), one())),
        Expr::Neg(x) => read(x, names)?.map(|(a, b)| (a.neg(), b)),
        Expr::Bin(op, x, y) => {
            let (Some((a, b)), Some((c, d))) = (read(x, names)?, read(y, names)?) else { return Ok(None) };
            match op {
                BinOp::Add => Some(fraction(a.mul(&d)?.add(&c.mul(&b)?)?, b.mul(&d)?)),
                BinOp::Sub => Some(fraction(a.mul(&d)?.sub(&c.mul(&b)?)?, b.mul(&d)?)),
                BinOp::Mul => Some(fraction(a.mul(&c)?, b.mul(&d)?)),
                // 約すと、分母が 0 になる値が消えるので、文字の入った分母は約さない
                BinOp::Div if !c.is_zero() => Some(fraction(a.mul(&d)?, b.mul(&c)?)),
                BinOp::Div => None,
                BinOp::Pow => {
                    let (Some(k), Some(1)) = (c.as_constant(), d.as_constant()) else { return Ok(None) };
                    if k.abs() > 12 {
                        return Ok(None);
                    }
                    let (mut p, mut q) = (one(), one());
                    for _ in 0..k.abs() {
                        (p, q) = (p.mul(&a)?, q.mul(&b)?);
                    }
                    if k >= 0 { Some((p, q)) } else if p.is_zero() { None } else { Some((q, p)) }
                }
            }
        }
        _ => None,
    })
}

fn fraction(a: Poly, b: Poly) -> (Poly, Poly) {
    if b.as_constant().is_some() { ratio(&a, &b).unwrap_or((a, b)) } else { (a, b) }
}

/// 分数の文
fn text((a, b): &(Poly, Poly), names: &[&str]) -> String {
    if b.as_constant() == Some(1) {
        return a.text(names);
    }
    let group = |p: &Poly| {
        let t = p.text(names);
        if p.terms().len() > 1 { format!("({t})") } else { t }
    };
    let below = if b.terms().len() == 1 && b.terms()[0].0.iter().sum::<u16>() > 1 { format!("({})", b.text(names)) } else { group(b) };
    format!("{}/{below}", group(a))
}

/// $p\ne0$ の文。1 次で係数が ±1 の文字があれば「a ≠ −1」
fn apart(p: &Poly, names: &[&str]) -> String {
    for (k, name) in names.iter().enumerate() {
        let lead = p.terms().iter().find_map(|(e, c)| (e[k] == 1 && e.iter().sum::<u16>() == 1).then_some(*c));
        let alone = p.terms().iter().filter(|(e, _)| e[k] > 0).count() == 1;
        if let (Some(c), true) = (lead, alone) {
            let own = Poly::var(names.len(), k).mul(&Poly::constant(names.len(), c)).and_then(|t| t.sub(p));
            if let Ok(r) = own.and_then(|r| ratio(&r, &Poly::constant(names.len(), c))) {
                return format!("{name} ≠ {}", text(&r, names));
            }
        }
    }
    format!("{} ≠ 0", p.text(names))
}

fn told_case(p: &Problem, l: &Leaf, names: &[&str], now: bool) -> Case {
    let mut conditions: Vec<String> = l.solved.iter().map(|(v, a, b)| format!("{} = {}", names[*v], text(&(a.clone(), b.clone()), names))).collect();
    conditions.extend(l.zero.iter().map(|p| format!("{} = 0", p.text(names))));
    conditions.extend(l.nonzero.iter().map(|p| apart(p, names)));
    let rank = l.pivots.len();
    let at = |i: usize, j: usize| text(&l.entries[i][j], names);
    let verdict = match p.right {
        Right::Vector if l.contradiction => "解なし".to_string(),
        Right::Vector => {
            let free: Vec<usize> = (0..p.lead).filter(|j| !l.pivots.contains(j)).collect();
            let line = |f: &dyn Fn(usize) -> String| {
                format!("({})", (0..p.lead).map(|j| match l.pivots.iter().position(|c| *c == j) { Some(i) => f(i), None => String::new() }).collect::<Vec<_>>().join(", "))
            };
            if free.is_empty() {
                format!("解は 1 つ: x = {}", line(&|i| at(i, p.lead)))
            } else {
                let part = |j: usize, f: &dyn Fn(usize) -> String, own: &str| match l.pivots.iter().position(|c| *c == j) {
                    Some(i) => f(i),
                    None => own.into(),
                };
                let mut out = format!("({})", (0..p.lead).map(|j| part(j, &|i| at(i, p.lead), "0")).collect::<Vec<_>>().join(", "));
                for (k, &c) in free.iter().enumerate() {
                    let minus = |i: usize| { let (a, b) = &l.entries[i][c]; text(&(a.neg(), b.clone()), names) };
                    let v = (0..p.lead).map(|j| part(j, &minus, if j == c { "1" } else { "0" })).collect::<Vec<_>>().join(", ");
                    out += &format!(" + {}({v})", ["s", "t", "u", "v"].get(k).unwrap_or(&"w"));
                }
                format!("解は無数: x = {out}")
            }
        }
        Right::Identity if p.lead == p.rows => if rank == p.rows { "逆行列がある".into() } else { "逆行列はない".to_string() },
        _ => String::new(),
    };
    let result = if l.contradiction { Vec::new() } else { (0..p.rows).flat_map(|i| (0..p.cols).map(move |j| (i, j))).map(|(i, j)| at(i, j)).collect() };
    Case { conditions, path: l.asked.iter().map(|(p, yes)| (p.text(names), *yes)).collect(), rank, verdict, result, now }
}
