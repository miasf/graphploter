//! 多項式の根の全部を動く和と積 $\sum_{x\in\{z\in\mathbb C\mid z^2-2z+5=0\}}x^2$・$\prod_{\zeta\in\{z\in\mathbb C\mid z^5=1\}}(2-\zeta)$ を、
//! 根を求めずに正確な分数で（検算 qa9）。
//!
//! 集合は同じ根を 1 度しか数えないので、重なりを除いた多項式 $g=P/\gcd(P,P')$ をとる。$\mathbb Q[t]/(g)$ の中で、中身の式の表す元を掛ける写像の
//! 対角の和が $\sum$、行列式が $\prod$（根と係数の関係）。中身は、根の四則と整数のべき（分母が根で 0 になれば断る）。
//!
//! $\mathbb R$・$\mathbb Q$ の根の集合は、複素数の根が全部そこに入るときだけ（数えて確かめる）。
//!
//! 集合を書かない $\sum_{x^2=2}x^2$・$\sum_{f(x)=0}x$ は、文字が $x,y,z,w,t,u,v$ かギリシャ文字なら、方程式の複素数の根の全部を動く
//! （前は整数の番号と読んで、整数の根が無い $x^2=2$ の和を 0 と答えた）。$i$〜$n$ などの文字は、今までどおり整数の番号

use super::eval::Stop;
use super::numbers::{divrem, Field, Poly, Reader, Q};
use super::roots::Roots;
use super::syntax::{parse, Node};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, braced, matching, outside};

fn slope(a: &[Q]) -> Option<Poly> {
    a.iter().enumerate().skip(1).map(|(k, c)| c.mul(Q(k as i128, 1))).collect()
}

/// 重なりを除いて、先頭の係数を 1 に
fn simple(p: &[Q]) -> Option<Poly> {
    let monic = |a: &[Q]| -> Option<Poly> { let c = a.last()?.inv()?; a.iter().map(|x| x.mul(c)).collect() };
    let (mut a, mut b) = (monic(p)?, monic(&slope(p)?)?);
    while !b.is_empty() {
        let r = divrem(&a, &b)?.1;
        a = b;
        b = if r.is_empty() { r } else { monic(&r)? };
    }
    monic(&divrem(p, &a)?.0)
}

/// `⦃z∣(z∈ℂ)∧(P=Q)⦄` の、文字・体・左辺・右辺
fn root_set(text: &str) -> Option<(String, char, String, String)> {
    let inner = braced(bare(text))?;
    let (bar, _) = *outside(inner, |c| c == '∣').first()?;
    let (z, cond) = (inner[..bar].trim(), inner[bar + '∣'.len_utf8()..].trim());
    let cond = cond.strip_prefix('(')?;
    let end = cond.find(")∧(")?;
    let (v, field) = cond[..end].split_once('∈')?;
    let field = field.trim().chars().next().filter(|c| matches!(c, 'ℂ' | 'ℝ' | 'ℚ') && field.trim().chars().count() == 1)?;
    let equation = cond[end + ")∧(".len()..].strip_suffix(')')?;
    let [(at, '=')] = outside(equation, |c| "=≠<>≤≥∈∧∨,".contains(c))[..] else { return None };
    (v.trim() == z).then(|| (crate::views::unwritten(z), field, equation[..at].to_string(), equation[at + 1..].to_string()))
}

/// 条件が方程式 1 つだけの `x; x^(2)=2`・`(f,x); f(x)=0` の、文字・左辺・右辺
fn equation(head: &str, sheet: &Sheet) -> Option<(String, String, String)> {
    let (vars, cond) = head.split_once(';')?;
    let functions = sheet.functions();
    // f(x)=0 の f は、決めた関数の名前
    let vars: Vec<&str> = vars.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(str::trim).filter(|v| !functions.contains_key(*v)).collect();
    let [v] = vars[..] else { return None };
    let greek = v.starts_with('{') && v.trim_matches(['{', '}']).chars().all(char::is_alphabetic) || ["alpha", "beta", "gamma", "zeta", "xi", "omega", "lambda", "rho"].contains(&v);
    if !greek && !matches!(v, "x" | "y" | "z" | "w" | "t" | "u" | "v") {
        return None;
    }
    let [(at, '=')] = outside(cond, |c| "=≠<>≤≥∈∧∨,∣".contains(c))[..] else { return None };
    // \sum_{z^n=1} の n がスライダーなら、番号の道（`discrete/complex_index.rs`）が「n ∣ k なら n、ほかは 0」と答える
    let power = cond[..at].trim().strip_prefix(v).and_then(|r| r.trim().strip_prefix("^(")?.strip_suffix(')'));
    if power.is_some_and(|n| sheet.params.contains_key(n.trim())) {
        return None;
    }
    // 決めた関数の値 f(x) だけの辺は、その式
    let side = |t: &str| {
        let t = t.trim();
        let call = t.split_once('(').and_then(|(f, a)| Some((functions.get(f.trim())?, a.strip_suffix(')')?.trim())));
        match call {
            Some(((args, body), a)) if a == v && args.len() == 1 => crate::textbook::index_rows::renamed(body, &args[0], v).unwrap_or_else(|| body.clone()),
            _ => t.to_string(),
        }
    };
    Some((v.to_string(), side(&cond[..at]), side(&cond[at + 1..])))
}

/// 行の中の、根の全部を動く和・積を、分数の文に。使ったスライダーの名前も
pub(crate) fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<(String, Vec<String>)>, String> {
    let params = sheet.params;
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    let reader = Reader { params, defs: &[], used: Default::default() };
    while let Some((k, sum)) = [("@sumset(", true), ("@prodset(", false)].iter().filter_map(|(w, s)| out[from..].find(w).map(|k| (from + k, *s))).min() {
        let open = k + if sum { "@sumset".len() } else { "@prodset".len() };
        from = open;
        let Some(end) = matching(&out[open..]).map(|e| open + e) else { break };
        let head = &out[open + 1..end];
        let mut without: Vec<Q> = Vec::new();
        let listed = head.split_once(';').and_then(|(v, r)| Some((v.trim(), r.trim().strip_prefix(v.trim())?.trim_start().strip_prefix('∈')?)));
        let (v, z, field, left, right) = match listed {
            Some((v, range)) => {
                // 1 を除いた 1 の 5 乗根 {z ∣ z^5=1}∖{1}
                let (set, less) = match outside(bare(range), |c| c == '∖')[..] {
                    [(at, _)] => {
                        let t = bare(range);
                        let less = braced(bare(&t[at + '∖'.len_utf8()..])).and_then(|l| l.split(',').map(|v| v.trim().replace('−', "-").parse::<i128>().ok().map(|v| Q(v, 1))).collect::<Option<Vec<_>>>());
                        let Some(less) = less else { continue };
                        (&t[..at], less)
                    }
                    _ => (range, Vec::new()),
                };
                let Some((z, field, left, right)) = root_set(set) else { continue };
                without = less;
                (v.to_string(), z, field, left, right)
            }
            None => {
                let Some((v, left, right)) = equation(head, sheet) else { continue };
                (v.clone(), crate::views::unwritten(&v), 'ℂ', left, right)
            }
        };
        // 中身は、1 つの積まで（和なら括弧が要る）。和の全体を包む括弧 `(Σ x)+1` の閉じ括弧も越えない
        let rest = &out[end + 1..];
        let mut depth = 0i32;
        let rest = &rest[..rest.char_indices().find(|(_, c)| {
            depth += i32::from("([⦃⟦{".contains(*c)) - i32::from(")]⦄⟧}".contains(*c));
            depth < 0
        }).map_or(rest.len(), |p| p.0)];
        let stop = outside(rest, |c| "=≠<>≤≥+-,∧∨⇒⇔".contains(c)).into_iter().find(|(k, c)| !(matches!(c, '-' | '+') && rest[..*k].trim().is_empty())).map_or(rest.len(), |p| p.0);
        let value = value(&reader, &z, field, (&left, &right), &crate::views::unwritten(&v), rest[..stop].trim(), sum, &without);
        match value {
            Ok(q) => {
                notes.push("複素数の根すべてについて、根と係数の関係から正確に計算しました（同じ根は 1 度だけ）".into());
                let new = format!("({})", q.written());
                let next = end + 1 + stop;
                out.replace_range(k..next, &new);
                from = k + new.len();
                hit = true;
            }
            Err(Stop::Say(e)) => return Err(e),
            Err(Stop::Not) => {}
        }
    }
    Ok(hit.then(|| (out, reader.used.take())))
}

fn value(r: &Reader, z: &str, field: char, sides: (&str, &str), v: &str, body: &str, sum: bool, without: &[Q]) -> Result<Q, Stop> {
    let none = || Stop::Not;
    let (a, b) = (r.coefficients(sides.0, z)?, r.coefficients(sides.1, z)?);
    let minus: Poly = b.iter().map(|c| c.neg()).collect();
    let p = super::numbers::add(&a, &minus).ok_or_else(none)?;
    if p.len() < 2 {
        return Err(Stop::Not);
    }
    let mut g = simple(&p).ok_or_else(none)?;
    for a in without {
        let (q, r) = divrem(&g, &[a.neg(), Q(1, 1)]).ok_or_else(none)?;
        // 根でない数は、除いても同じ
        if r.is_empty() {
            g = q;
        }
    }
    if g.len() < 2 {
        return Err(Stop::Not);
    }
    let n = g.len() - 1;
    if field != 'ℂ' {
        let roots = Roots::new(&g, String::new(), 'ℂ', 13).map_err(Stop::Say)?;
        if (if field == 'ℝ' { roots.real.len() } else { roots.rational.len() }) != n {
            return Err(Stop::Not);
        }
    }
    let k = Field { f: g, root: Err(v.into()), base: 'ℚ' };
    let node: Node = parse(body).ok_or_else(none)?;
    let e = r.polynomial(&node, &k)?;
    let (trace, norm) = k.trace_norm(&e)?;
    Ok(if sum { trace } else { norm })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> String {
        let params = crate::eval::Params::new();
        let lines = ["f(t)=t^(2)-t-1".to_string()];
        opened(line, &Sheet::new(&params, &lines, &[line.to_string()]), &mut Vec::new()).unwrap().map_or_else(|| line.into(), |t| t.0)
    }

    #[test]
    fn equations_without_a_set() {
        assert_eq!(read("@sumset(x; x^(2)=2) x^(2)"), "(4)");
        assert_eq!(read("@prodset(z; z^(2)=2) z"), "(-2)");
        // 根の 2 乗の和 1² − 2·(−1)
        assert_eq!(read("@sumset((f,x); f(x)=0) x^(2)"), "(3)");
        assert_eq!(read("@sumset(x; f(x)=0) x"), "(1)");
        // 括弧で包んだ和（前は中身を読めずに、整数の番号の和 0 になった）
        assert_eq!(read("(@sumset(x; x^(2)-x-1=0) x)+1"), "((1))+1");
        assert_eq!(read("((@sumset(x; x^(2)-2=0) x^(2))/(2))=2"), "(((4))/(2))=2");
        assert_eq!(read("abs(@prodset(x; x^(2)-x-1=0) x)"), "abs((-1))");
        // 整数の番号・不等式・合同は、今までどおり
        for l in ["@sumset(k; k^(2)=2) k^(2)", "@sumset(x; x^(2)<=2) x^(2)", "@sumset(x; mod((x)-(1),3)=0,1<=x<=9) x", "@sumset(n; 2n=6) n"] {
            assert_eq!(read(l), l);
        }
    }

    #[test]
    fn sums_and_products_over_all_roots() {
        // 根は 1 ± 2i: (1+2i)² + (1−2i)² = −6
        assert_eq!(read("@sumset(x; x∈ ⦃z∣(z∈ℂ)∧(z^(2)-2z+5=0)⦄) x^(2)"), "(-6)");
        assert_eq!(read("@sumset(x; x∈ ⦃z∣(z∈ℂ)∧(z^(2)-2z+5=0)⦄) ((1)/(x))=((2)/(5))"), "(((2)/(5)))=((2)/(5))");
        // Π(2 − ζ) = 2⁵ − 1
        assert_eq!(read("@prodset({zeta}; {zeta} ∈ ⦃z∣(z∈ℂ)∧(z^(5)=1)⦄) (2- {zeta})"), "(31)");
        // 重なった根は 1 度: {1, −2}
        assert_eq!(read("@sumset(x; x∈ ⦃t∣(t∈ℝ)∧((t-1)^(2)(t+2)=0)⦄) x"), "(-1)");
        // 実数でない根のある式の、実数の根だけの和
        let l = "@sumset(x; x∈ ⦃t∣(t∈ℝ)∧(t^(3)=1)⦄) x";
        assert_eq!(read(l), l);
    }
}
