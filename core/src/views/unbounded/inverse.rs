//! 逆極限 $\varprojlim\mathbb Z/m^n\mathbb Z$ の行（文書 42 の ST9）。図は `tree.rs`。
//!
//! 元は、つじつまの合う列 $(a_1,a_2,\dots)$（$a_n\in\mathbb Z/m^n\mathbb Z$、$a_{n+1}\equiv a_n\pmod{m^n}$）。
//!
//! - 整数・分母が $m$ と素な分数は、余りの列として入る。番号の式で書いた列 $(2^n-1)$ は、差 $a_{n+1}-a_n$ がいつも $m^n$ で割れると示せるか、
//!   破れる番号が見つかるかで決める。初めの数個だけ書いた列は、書いた所にずれがあれば偽、無ければ「決められません」
//! - $m=p$ が素数なら $\mathbb Z_p$（$p$ 進の整数）と同じ。$\mathbb Z_2$ とだけ書いた行は、$\mathbb Z/2\mathbb Z$ の意味で使う本もあるので、どちらかを聞く

use super::tree::{Path, Tree};
use super::{open, truth};
use crate::exact::num::{as_int, gcd, is_prime, modulo, Int, Rat};
use crate::padic;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Scene};
use crate::textbook::padic::{exponential, parsed, slider, value, Value};
use crate::views::recursion::limit::shown;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};
use crate::views::{Row, Shaped};

/// `@invlim(n) ℤ/2^(n)ℤ` の法の底の文
fn base(text: &str) -> Option<&str> {
    let t = bare(text);
    let (n, rest) = t.strip_prefix("@invlim(")?.split_once(')')?;
    rest.trim().strip_prefix("ℤ/")?.strip_suffix(&format!("^({n})ℤ"))
}

fn settled(row: &Row, text: &str) -> Result<Int, String> {
    let of = |n: &str| slider(row.params, n).inspect(|_| crate::expand::note_params(&[n.to_string()]));
    let q = parsed(text).map(|e| value(&e, &of)).transpose()?.flatten().and_then(Value::number);
    let Some(q) = q else { return Err(format!("変数 '{text}' はここでは使えません（法の底は、2 以上の整数かスライダーにしてください）")) };
    as_int(&q).filter(|m| *m >= Int::from(2)).ok_or_else(|| format!("法の底 {} は、2 以上の整数にしてください", shown(&q)))
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if text.contains("@adic(") {
        return adic(row);
    }
    if !text.contains("@invlim(") {
        return Ok(Shaped::No);
    }
    let marks = outside(text, |c| "=≠∈∉⊆∧∨⇒⇔<>".contains(c));
    match marks[..] {
        [] => {
            let m = settled(row, base(text).ok_or("逆極限は、\\varprojlim_n ℤ/pⁿℤ の形だけ読めます")?)?;
            let mut s = Scene::new(format!("逆極限 lim ℤ/{m}ⁿℤ（整合する列 (a₁, a₂, …) の全体）"));
            s.note(format!("aₙ は mod {m}ⁿ の類で、aₙ₊₁ を {m}ⁿ で割った余りが aₙ。木を上から下へ、枝を 1 本ずつ選ぶ道と同じです"));
            identity(&mut s, &m);
            let tree = Tree::of(row, &m, 0);
            if let Some(tree) = tree {
                let leaf = super::tree::held(row, &tree, "uba").unwrap_or_else(|| tree.leaves() / 3 + 1).min(tree.leaves() - 1);
                let list: Vec<String> = (1..=tree.depth).map(|k| (leaf % tree.p.pow(k)).to_string()).collect();
                s.note(format!("選んだ道の列: ({}, …)。葉の点をつかんで横に動かすと、列が変わります", list.join(", ")));
                if row.draw {
                    tree.draw(row, &mut s, &[Path { leaf, name: "a".into() }], true);
                }
            }
            Ok(Shaped::Scene(s))
        }
        [(k, sign @ ('∈' | '∉'))] => {
            let m = settled(row, base(&text[k + sign.len_utf8()..]).ok_or("逆極限は、\\varprojlim_n ℤ/pⁿℤ の形だけ読めます")?)?;
            let mut s = member(row, text[..k].trim(), sign == '∈', &m)?;
            s.note(format!("元の条件: どの番号 n でも、aₙ₊₁ と aₙ の差が {m}ⁿ で割れること（aₙ₊₁ を {m}ⁿ で割った余りが aₙ）"));
            Ok(Shaped::Scene(s))
        }
        _ => Err("逆極限の行に書けるのは、その集合だけか、元の所属（(1, 3, 3, 11, …) ∈ …・−1 ∈ …）です".into()),
    }
}

fn identity(s: &mut Scene, m: &Int) {
    if is_prime(m) {
        s.note(format!("{m} 進の整数の環 ℤ_{m}（|x|_{m} ≤ 1 の {m} 進数の全体）と同じものです"));
    } else {
        s.note(format!("{m} は素数でないので、この環には 0 でない 2 つの元の積が 0 になるものがあることもあります（素数の法の逆極限の直積と同じ）"));
    }
}

/// 元の所属
fn member(row: &Row, left: &str, want: bool, m: &Int) -> Result<Scene, String> {
    let of = |n: &str| slider(row.params, n).inspect(|_| crate::expand::note_params(&[n.to_string()]));
    let inner = left.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|_| matching(left) == Some(left.len() - 1));
    // 書き並べた列
    if let Some(items) = inner.map(|i| split(i, |c| c == ',')).filter(|v| v.len() > 1) {
        let [head @ .., "…"] = items.as_slice() else { return Err("元は限りなく続く列です。(1, 3, 3, 11, …) のように … を付けてください".into()) };
        let v: Vec<Int> = head.iter().map(|t| parsed(t).and_then(|e| value(&e, &of).ok()?).and_then(Value::number).and_then(|q| as_int(&q))).collect::<Option<_>>().ok_or("列の項は、整数にしてください")?;
        for (k, w) in v.windows(2).enumerate() {
            let p = m.pow(k + 1);
            if !(&(&w[1] - &w[0]) % &p).is_zero() {
                let mut s = truth(!want, &format!("{} 番の項 {} を {p} で割った余りは {} で、{} 番の項 {} と合いません", k + 2, w[1], modulo(&w[1], &p), k + 1, w[0]));
                broken(row, &mut s, m, &w[0], &w[1]);
                return Ok(s);
            }
        }
        // 1 つの規則に決まる並び (1,1,1,…)・(1,3,7,15,…) は、その番号の式で
        if let Some((rule, shown)) = regular(&v) {
            let mut s = member(row, &if rule.contains('^') { format!("@seqof(n) ({rule})") } else { rule }, want, m)?;
            s.note(format!("「…」の先は {shown} と読みました"));
            return Ok(s);
        }
        let mut s = open(&format!("書いた {} 個までは整合していますが、… の先の規則が決まっていません", v.len()));
        s.note("番号の式 (2ⁿ − 1)_n か、整数・分数 1 つで書くと決まります");
        path(row, &mut s, m, v.last().cloned().unwrap_or(Int::ZERO), v.len() as u32);
        return Ok(s);
    }
    // 番号の式の列
    let (n, body) = match left.strip_prefix("@seqof(").and_then(|t| t.split_once(')')) {
        Some((n, b)) => (Some(n.trim().to_string()), b.trim().to_string()),
        None => (None, bare(left).to_string()),
    };
    let defined = name_of(&body).and_then(|a| {
        crate::expand::current_defs().views.lines().iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            let n = h.trim().strip_prefix(&a)?.strip_prefix("_(")?.strip_suffix(')')?;
            crate::expand::note_used(&a);
            Some((n.trim().to_string(), r.trim().to_string()))
        })
    });
    let (n, body) = defined.map_or((n, body), |(n, r)| (Some(n), r));
    let e = parsed(&body).ok_or("元の式を読めません")?;
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let n = n.or_else(|| vars.iter().find(|v| ["n", "k", "m", "j"].contains(&v.as_str()) && !row.params.contains_key(*v)).cloned());
    match n.filter(|n| e.uses_var(n)) {
        None => {
            let x = value(&e, &of)?.and_then(Value::number).ok_or("元は、整数・分数か、番号 n の式の列で書いてください")?;
            let fits = gcd(&Int::from(x.denominator().clone()), m) == Int::ONE;
            let mut s = if fits {
                let list: Vec<String> = (1..=5).filter_map(|k| padic::residue(&x, m, k)).map(|r| r.to_string()).collect();
                truth(want, &format!("{} の余りの列 ({}, …) は、整合します", shown(&x), list.join(", ")))
            } else {
                truth(!want, &format!("{} の分母が {m} と素でないので、mod {m}ⁿ の余りがありません", shown(&x)))
            };
            if fits {
                if let Some(tree) = Tree::of(row, m, 0) {
                    if let Some(r) = padic::residue(&x, m, tree.depth) {
                        path(row, &mut s, m, r, tree.depth);
                    }
                }
            }
            Ok(s)
        }
        Some(n) => {
            let shadow = |v: &str| if v == n { None } else { of(v) };
            let at = |k: i64| value(&e, &|v| if v == n { Some(Rat::from(k)) } else { of(v) }).ok().flatten().and_then(Value::number).and_then(|q| as_int(&q));
            // 破れる番号を探す
            for k in 1..=40i64 {
                let (Some(a), Some(b)) = (at(k), at(k + 1)) else { return Err(format!("{k} 番の項が整数になりません")) };
                let p = m.pow(k as usize);
                if !(&(&b - &a) % &p).is_zero() {
                    return Ok(truth(!want, &format!("{} 番の項 {b} と {k} 番の項 {a} の差が、{m}^{k} = {p} で割れません", k + 1)));
                }
            }
            if steady(&e, &n, m, &shadow) {
                let mut s = truth(want, &format!("{} 番と {n} 番の項の差は、いつも {m}ⁿ で割れます", format_args!("{n}+1")));
                if let Some(tree) = Tree::of(row, m, 0) {
                    if let Some(a) = at(i64::from(tree.depth)) {
                        path(row, &mut s, m, modulo(&a, &m.pow(tree.depth as usize)), tree.depth);
                    }
                }
                return Ok(s);
            }
            Ok(open("40 番までは合っていますが、いつも合うとは示せていません"))
        }
    }
}

/// 書いてある整数の並びに合う規則（どれも同じ数（3 個から）・$cr^n+d$（4 個から））の、計算エンジンの文と見せる文
fn regular(v: &[Int]) -> Option<(String, String)> {
    if v.len() >= 3 && v.windows(2).all(|w| w[0] == w[1]) {
        return Some((v[0].to_string(), format!("どの項も {}", v[0])));
    }
    if v.len() < 4 {
        return None;
    }
    let d: Vec<Int> = v.windows(2).map(|w| &w[1] - &w[0]).collect();
    if d.iter().any(|d| d.is_zero()) || !(&d[1] % &d[0]).is_zero() {
        return None;
    }
    let r = &d[1] / &d[0];
    if r < Int::from(2) || !d.windows(2).all(|w| w[1] == &w[0] * &r) {
        return None;
    }
    // a_1 = cr + d、差 d_1 = cr(r − 1)。c・d は分数でもよい（1, 6, 31, 156 は (5ⁿ − 1)/4）
    let q = &r * (&r - Int::ONE);
    let g = gcd(&d[0], &q);
    let (top, under) = (&d[0] / &g, &q / &g);
    // (top·rⁿ + rest)/under
    let rest = &v[0] * &under - &top * &r;
    let text = format!("(({top})/({under}))*{r}^(n)+(({rest})/({under}))");
    let sum = format!("{}{r}ⁿ{}", if top == Int::ONE { String::new() } else { format!("{top}·") }, if rest.is_zero() { String::new() } else if rest > Int::ZERO { format!(" + {rest}") } else { format!(" − {}", -rest) });
    let show = if under == Int::ONE { sum } else { format!("({sum})/{under}") };
    Some((text, show))
}

/// 差 $a_{n+1}-a_n$ がいつも $m^n$ で割れるか（和の項ごとに $cr^n$ と見て、$r=1$ か、$m\mid r$ で $c(r-1)$ が整数）
fn steady(e: &Expr, n: &str, m: &Int, of: &dyn Fn(&str) -> Option<Rat>) -> bool {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => steady(a, n, m, of) && steady(b, n, m, of),
        Expr::Neg(a) => steady(a, n, m, of),
        e => exponential(e, n, of).is_some_and(|(c, r)| r == Rat::ONE || as_int(&r).is_some_and(|r| (&r % m).is_zero()) && as_int(&(c * (r - Rat::ONE))).is_some()),
    }
}

/// 元の道を木に
fn path(row: &Row, s: &mut Scene, m: &Int, a: Int, need: u32) {
    let Some(tree) = Tree::of(row, m, need.min(6)).filter(|_| row.draw) else { return };
    if let Ok(leaf) = u64::try_from(modulo(&a, &m.pow(tree.depth as usize))) {
        tree.draw(row, s, &[Path { leaf, name: "a".into() }], false);
    }
}

fn broken(row: &Row, s: &mut Scene, m: &Int, a: &Int, b: &Int) {
    let Some(tree) = Tree::of(row, m, 0).filter(|_| row.draw) else { return };
    let leaf = |x: &Int| u64::try_from(modulo(x, &m.pow(tree.depth as usize))).ok();
    if let (Some(i), Some(j)) = (leaf(a), leaf(b)) {
        tree.draw(row, s, &[Path { leaf: i, name: a.to_string() }, Path { leaf: j, name: b.to_string() }], false);
    }
}

/// $\mathbb Z_p$・$\mathbb Q_p$ の行
fn adic(row: &Row) -> Result<Shaped, String> {
    let text = row.source.trim();
    let read = |t: &str| {
        let (k, p) = t.trim().strip_prefix("@adic(")?.strip_suffix(')')?.split_once(',')?;
        Some((k.to_string(), p.trim().to_string()))
    };
    if let Some((k, p)) = read(text) {
        if k == "ℤ" {
            let mut s = Scene::new(format!("ℤ_{p} は 2 通りの意味で使われます。どちらかを選んでください"));
            s.note(format!("{p} 進の整数の環（ℤ/{p}ⁿℤ の逆極限）か、{p} で割った余りの集合 ℤ/{p}ℤ か"));
            s.actions.push(Action { label: format!("{p} 進の整数（逆極限）"), what: Act::Replace(format!("\\varprojlim_{{n}}\\mathbb{{Z}}/{p}^{{n}}\\mathbb{{Z}}")) });
            s.actions.push(Action { label: format!("ℤ/{p}ℤ（{p} で割った余り）"), what: Act::Replace(format!("\\mathbb{{Z}}/{p}\\mathbb{{Z}}")) });
            return Ok(Shaped::Scene(s));
        }
        let mut s = Scene::new(format!("ℚ_{p}（{p} 進数の体）"));
        s.note("有理数を p 進の距離で完備化したもの。図は、p 進の整数の木（\\varprojlim_n ℤ/pⁿℤ の行）で見てください");
        return Ok(Shaped::Scene(s));
    }
    let [(k, sign @ ('∈' | '∉'))] = outside(text, |c| "=≠∈∉⊆∧∨⇒⇔<>".contains(c))[..] else {
        return Err("ℤ_p・ℚ_p を使える行は、名前だけの行と、有理数の所属（1/3 ∈ ℤ_2）です".into());
    };
    let (kind, p) = read(&text[k + sign.len_utf8()..]).ok_or("ℤ_p・ℚ_p の書き方が読めません")?;
    let m = settled(row, &p)?;
    let m = padic::prime(&Rat::from(m))?;
    let of = |n: &str| slider(row.params, n).inspect(|_| crate::expand::note_params(&[n.to_string()]));
    let x = parsed(&text[..k]).map(|e| value(&e, &of)).transpose()?.flatten().and_then(Value::number);
    let Some(x) = x else { return Ok(Shaped::Scene(open("p 進数の中にあるかを決められるのは、有理数だけです"))) };
    let n = padic::norm(&x, &m);
    let inside = kind == "ℚ" || n <= Rat::ONE;
    let mut s = truth(inside == (sign == '∈'), &if kind == "ℚ" { "有理数は、どの ℚ_p にも入ります".to_string() } else { format!("|{}|_{m} = {} なので、1 以下{}", shown(&x), shown(&n), if inside { "です" } else { "でありません" }) });
    s.note(format!("{kind}_{m} は {m} 進の{}と読みました", if kind == "ℚ" { "数" } else { "整数（ℤ/pℤ でなく）" }));
    Ok(Shaped::Scene(s))
}
