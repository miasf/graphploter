//! ∀ を書かない公式の、省いた「どの値でも」。
//!
//! | 行 | 読み |
//! |---|---|
//! | $\gcd(a,b)\operatorname{lcm}(a,b)=ab$・$a\mid b,\ b\mid c\Rightarrow a\mid c$・$n^3-n\equiv0\pmod6$ | どの整数でも（$\gcd$・$\operatorname{lcm}$ の文字と法は自然数） |
//! | $\lvert\vec a+\vec b\rvert^2=\lvert\vec a\rvert^2+2\vec a\cdot\vec b+\lvert\vec b\rvert^2$ | どのベクトルでも（$\times$ があれば 3 次元） |
//! | $\log_aMN=\log_aM+\log_aN$・$(ab)^n=a^nb^n$ | どの正の数でも・どの自然数 $n$ でも |
//! | $a^2+b^2\ge2ab$・$ax^2+bx+c=0\Leftrightarrow\dots$ | どの実数でも |
//!
//! 今までの読みが、誤り・「決められません」のときと、整数の文に実数の反例を出したときだけに使う。
//! 実数の不等式は、真と示せたときだけ答える（$a^2+b^2<1$ は、a と b の値を決めれば意味のある式）

use super::Params;
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::Tok;

/// 補った文
pub(crate) struct Full {
    pub text: String,
    pub note: String,
    /// 偽と決まっても答えるか
    pub both: bool,
    /// 実数の反例の「偽」を置き換えるか（決められないときも）
    pub integers: bool,
}

fn coordinate(n: &str) -> bool {
    matches!(n, "x" | "y" | "z")
}

/// 条件の並び $a\mid b,\ b\mid c\Rightarrow a\mid c$ の、矢印の前のカンマを「かつ」に。ほかの所のカンマがあれば None
fn joined(source: &str) -> Option<String> {
    use crate::views::set_of_sets::split;
    if split(source, |c| c == ',').len() < 2 {
        return Some(source.to_string());
    }
    let parts = split(source, |c| c == '⇒');
    let [given, claim] = parts.as_slice() else { return None };
    if split(claim, |c| c == ',').len() > 1 {
        return None;
    }
    let given: Vec<String> = split(given, |c| c == ',').iter().map(|p| format!("({})", p.trim())).collect();
    Some(format!("{}⇒{}", given.join("∧"), claim))
}

/// 定理の形の不等式 $\lvert a+b\rvert\ge\lvert a\rvert+\lvert b\rvert$・$\frac{a+b}2\le\sqrt{ab}$ か: 2 つ以上の文字がどの辺にもあり、絶対値・根号があるか、
/// どの辺も 2 次以上。$b^2<4ac$・$a+b>c$ のような、文字についての条件は受けない（偽と言わない）
fn stated(source: &str, free: &[String]) -> bool {
    use crate::views::set_of_sets::split;
    let sides: Vec<&str> = split(source, |c| "=<>≤≥".contains(c)).into_iter().filter(|s| !s.trim().is_empty()).collect();
    let all = |t: &str| Scan::new(t).is_some_and(|s| free.iter().all(|n| s.names().contains(n)));
    let rooted = ["sqrt(", "surd(", "abs("].iter().any(|w| source.contains(w));
    // 2 次以上の多項式か
    let curved = |t: &str| {
        let leaf = |n: &str| Some(crate::textbook::chance::poly::Frac::of(crate::textbook::chance::poly::Poly::var(n)));
        t.contains("^(") || crate::parser::parse(t.trim_start_matches('=').trim()).ok().and_then(|e| crate::textbook::chance::poly::read(&e, &leaf)).is_some_and(|f| f.0 .0.keys().any(|k| k.values().sum::<u32>() > 1))
    };
    // 座標 x・y・z・w は、複素数の行を成分に開いたときの名前でもある。その行は、ほかの道が元の名前で答える
    let own = !free.iter().all(|n| coordinate(n) || n == "w");
    own && free.len() > 1 && sides.len() > 1 && sides.iter().all(|s| all(s)) && (rooted || sides.iter().all(|s| curved(s)))
}

/// 条件に、文字のある分母が 0 でないことを足した文
fn divided(source: &str) -> Option<String> {
    let parts = crate::views::set_of_sets::split(source, |c| c == '⇒');
    let [given, claim] = parts.as_slice() else { return None };
    let s = Scan::new(source)?;
    let mut dens: Vec<String> = Vec::new();
    for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Slash)) {
        let d = match s.tok(k + 1)? {
            Tok::LParen => s.chars(s.start(k + 2), s.start(s.close(k + 1)?)),
            Tok::Var(v) => written(v),
            _ => continue,
        };
        let d = d.trim().to_string();
        if Scan::new(&d).is_some_and(|s| !s.names().is_empty()) && !dens.contains(&d) {
            dens.push(d);
        }
    }
    (!dens.is_empty() && !source.contains('⇔')).then(|| format!("({given}){}⇒{claim}", dens.iter().map(|d| format!("∧({d}≠0)")).collect::<String>()))
}

/// 対数の底に書いた文字
fn bases(s: &Scan) -> Vec<String> {
    (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Op("logbase".into()))).filter_map(|k| s.close(k + 1).map(|end| s.chars(s.start(k + 2), s.start(end)))).flat_map(|t| Scan::new(&t).map(|s| s.names()).unwrap_or_default()).collect()
}

/// 大小の文 $\lvert x\rvert^p+\lvert y\rvert^p<1$ が、わかりやすい点で成り立たないことを区間演算で示せるか。
/// 「どの値でも真」はありえないので、真偽の判定を全部流さずに、値の無い文字の案内を出せる
pub(crate) fn refuted(source: &str, params: &Params) -> bool {
    use crate::interval::{Dec, Interval};
    use crate::parser::{Formula, Rel};
    if source.contains(['@', '⇒', '⇔', '∣', '{', ',']) || !source.contains(['<', '>', '≤', '≥']) {
        return false;
    }
    let Some(names) = Scan::new(source).map(|s| s.names()) else { return false };
    let Ok(Formula::Chain(c)) = crate::parser::parse_formula(source, &crate::expand::names()) else { return false };
    let mut free: Vec<&str> = names.iter().map(String::as_str).filter(|n| !params.contains_key(*n)).collect();
    free.sort_unstable();
    free.dedup();
    let ready = |e: &crate::parser::Expr| {
        let e = crate::expand::isolated(|| crate::expand::expand(e, params)).ok().filter(super::literal::faithful)?;
        crate::eval::Program::compile_with(&e, &free, params).ok().filter(crate::eval::Program::supports_interval)
    };
    let Some(sides) = c.exprs.iter().map(ready).collect::<Option<Vec<_>>>() else { return false };
    [[2.0, 2.0], [1.0, 2.0], [3.0, 0.5], [0.5, 3.0]].iter().any(|at| {
        let point: Vec<Interval> = (0..free.len()).map(|k| Interval::point(at[k % 2])).collect();
        let v: Vec<_> = sides.iter().map(|p| p.eval_interval_dec(&point)).collect();
        v.iter().all(|v| v.dec >= Dec::Def && !v.is_empty() && v.bounded()) && c.rels.iter().enumerate().any(|(k, r)| match r {
            Rel::Lt | Rel::Le => v[k].lo > v[k + 1].hi,
            Rel::Gt | Rel::Ge => v[k].hi < v[k + 1].lo,
            Rel::Eq => false,
        })
    })
}

/// 省いた ∀ を補った文。試す順
pub(crate) fn read(source: &str, params: &Params) -> Vec<Full> {
    // 番号の文・条件を後ろに並べた文（unsaid_index.rs）
    let mut out = super::unsaid_index::read(source, params);
    out.extend(full(source, params).unwrap_or_default());
    out
}

/// 決めてある数列の番号の文字 $F_{n+1}F_{n-1}-F_n^2=(-1)^n$ は、どの番号でも。ほかの文字（$a_n=a+(n-1)d$ の $a,d$）は、どの実数でも
fn indexed(source: &str, params: &Params) -> Option<Vec<Full>> {
    use crate::parser::{Expr, Formula};
    if !source.contains("_(") || source.contains(['⦃', ';', '∈', '∉', '…', '\'', 'ʹ', '∞']) || source.contains("@lim") || source.contains("@forall(") || source.contains("@exists(") {
        return None;
    }
    let defs = crate::expand::current_defs();
    // 一般項で決めた数列の a_1 は、値の無い名前でなく、1 番の項
    let source = &terms_by_number(source, &|n| defs.seq(n).is_some(), params);
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    // 数列を決める行 a_n = a_{n−1} + d そのものは、主張ではない（値の無い d は、誤りの文で知らせる）
    if matches!(&f, Formula::Chain(c) if matches!(c.exprs.as_slice(), [l, r] if crate::discrete::lettered_terms::defining(l, r))) {
        return None;
    }
    // 名前を決める行 c = det K_n も
    if matches!(&f, Formula::Chain(c) if matches!(c.exprs.as_slice(), [Expr::Var(v), r] if c.rels == [crate::parser::Rel::Eq] && !params.contains_key(v) && !r.uses_var(v))) {
        return None;
    }
    let (low, bad) = (std::cell::RefCell::new(std::collections::BTreeMap::<String, i64>::new()), std::cell::Cell::new(false));
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            if let Expr::Index { name, index } = x {
                let Some(seq) = defs.seq(name) else {
                    bad.set(true);
                    return None;
                };
                let mut own = Vec::new();
                index.collect_vars(&mut own);
                // W_t の t は時刻
                bad.set(bad.get() || own.iter().any(|n| n == "t"));
                // 始めの番号: 書いた初項の番号か、番号の式で決まる数列なら 1
                let first = defs.first_known_term(name, params).unwrap_or(if seq.explicit().is_some() { 1 } else { 0 });
                let mut low = low.borrow_mut();
                for n in &own {
                    let at = match (own.len(), super::index_form(index, n)) {
                        (1, Some((1, d))) => first - d,
                        _ => 1,
                    };
                    let old = low.entry(n.clone()).or_insert(1);
                    *old = (*old).max(at);
                }
            }
            None
        });
        None
    });
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    // 一般項の式 a + (n − 1)d の文字も
    let more = std::cell::RefCell::new(Vec::new());
    let _ = f.rewrite_exprs(&|e| {
        super::opened_terms(e).collect_vars(&mut more.borrow_mut());
        None
    });
    free.extend(more.into_inner());
    free.sort();
    free.dedup();
    free.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n));
    let low = low.into_inner();
    let letter = |n: &String| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !coordinate(n) && n != "e" || ["alpha", "beta", "gamma", "lambda", "mu", "theta"].contains(&n.as_str());
    let (whole, real): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| low.contains_key(*n) || crate::letter_kinds::whole_or(n, matches!(n.as_str(), "n" | "m" | "k")));
    if bad.get() || whole.is_empty() || free.len() > 5 || !free.iter().all(letter) || !matches!(f, Formula::Chain(_) | Formula::Implies(..) | Formula::Iff(..) | Formula::Ne(..) | Formula::And(_) | Formula::Or(_)) {
        return None;
    }
    let range = |n: &String| match low.get(n) {
        Some(k) if *k > 1 => format!("(ℤ∩[{k},∞))"),
        _ => "ℕ".to_string(),
    };
    let heads: String = whole.iter().map(|n| format!("@forall({n}∈{}) ", range(n))).chain(real.iter().map(|n| format!("@forall({}∈ℝ) ", written(n)))).collect();
    let list = |v: &[&String]| v.iter().map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、");
    let more = if real.is_empty() { String::new() } else { format!("、どの実数 {} でも", list(&real)) };
    let note = format!("∀ が省かれていると読みました（どの番号 {} でも{more}", list(&whole));
    // 文字のある分母は 0 でない
    let apart = if real.is_empty() { None } else { nonzero(source) };
    let text = match &apart {
        Some(c) => format!("{heads}(({c})⇒({source}))"),
        None => format!("{heads}({source})"),
    };
    Some(vec![Full { text, note: format!("{note}{}", if apart.is_some() { "。分母が 0 になる値は除きます）" } else { "）" }), both: !free.iter().any(|n| crate::textbook::letter_rows::has_row(n)), integers: true }])
}

/// 数の添字の項 `a_1` を、数列の項 `a_(1)` に（初項の値を決めてあれば、そのまま）
fn terms_by_number(source: &str, sequence: &dyn Fn(&str) -> bool, params: &Params) -> String {
    let c: Vec<char> = source.chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    while k < c.len() {
        let digits = c[(k + 2).min(c.len())..].iter().take_while(|d| d.is_ascii_digit()).count();
        let name = c[k].to_string();
        let alone = k == 0 || !c[k - 1].is_alphanumeric() && c[k - 1] != '{' && c[k - 1] != '_';
        if c[k].is_ascii_alphabetic() && alone && c.get(k + 1) == Some(&'_') && digits > 0 && sequence(&name) {
            let n: String = c[k + 2..k + 2 + digits].iter().collect();
            if !params.contains_key(&format!("{name}{n}")) {
                out += &format!("{name}_({n})");
                k += 2 + digits;
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

/// 文字のある分母が、どれも 0 でないという条件
fn nonzero(source: &str) -> Option<String> {
    let s = Scan::new(source)?;
    let mut dens: Vec<String> = Vec::new();
    for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Slash)) {
        let d = match s.tok(k + 1)? {
            Tok::LParen => s.chars(s.start(k + 2), s.start(s.close(k + 1)?)),
            Tok::Var(v) => written(v),
            _ => continue,
        };
        let d = d.trim().to_string();
        if Scan::new(&d).is_some_and(|s| !s.names().is_empty()) && !dens.contains(&d) {
            dens.push(d);
        }
    }
    (!dens.is_empty()).then(|| dens.iter().map(|d| format!("({d}≠0)")).collect::<Vec<_>>().join("∧"))
}

fn full(source: &str, params: &Params) -> Option<Vec<Full>> {
    if let Some(all) = indexed(source, params) {
        return Some(all);
    }
    // 合同式の a′・b′ は、別の文字
    let mut own = [source.to_string()];
    let primes = crate::textbook::omitted_all::unprimed(&mut own);
    if !primes.is_empty() {
        let mut out = full(&own[0], params)?;
        out.iter_mut().for_each(|f| f.note = format!("{}。{}", f.note, crate::textbook::omitted_all::primes_note(&primes)));
        return Some(out);
    }
    if source.replace("@logbase(", "").contains(['@', '⦃', ';', '∈', '∉', '…', '\'', 'ʹ']) {
        return None;
    }
    let s = Scan::new(source)?;
    let logic = s.outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')));
    let order = s.outside(|t| matches!(t, Tok::Rel(r) if *r != crate::parser::Rel::Eq));
    let equal = s.outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)));
    let divides = source.contains('∣');
    if !(logic || order || equal || divides || source.contains("mod(")) {
        return None;
    }
    let mut free: Vec<String> = s.names().into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !crate::textbook::letter_rows::has_row(n)).collect();
    free.sort();
    free.dedup();
    // 複素数と決まる文字を「どの実数でも」と読まない（複素数の文は complex_given.rs が答える）
    if free.iter().any(|n| crate::letter_kinds::is_complex(n)) {
        return None;
    }
    let called = |n: &String| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen));
    // 約数・合同式の文の φ(n)・σ(n)・τ(n)・μ(n) は、整数論の関数
    if divides || ["gcd", "lcm", "mod("].iter().any(|w| source.contains(w)) {
        free.retain(|n| !(matches!(n.as_str(), "phi" | "sigma" | "tau" | "mu") && called(n)));
    }
    if free.is_empty() || free.len() > 6 {
        return None;
    }
    let source = joined(source)?;
    let heads = |names: &[String], of: &dyn Fn(&str) -> &'static str| names.iter().map(|n| format!("@forall({}∈{}) ", written(n), of(n))).collect::<String>();
    let list = |names: &[&String]| names.iter().map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、");

    // ベクトル
    let vector = |n: &String| n.starts_with("vec_") && n.len() == 5 && n.ends_with(|c: char| c.is_ascii_lowercase());
    if free.iter().any(vector) {
        // 番号の付いた $\vec e_1,\vec e_2$ を、同じ $\vec e$ と読まない
        if source.contains("}_") {
            return None;
        }
        // 数の文字は実数
        let number = |n: &String| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !coordinate(n);
        if !free.iter().all(|n| vector(n) || number(n)) {
            return None;
        }
        let same = || {
            let at = s.find_outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)))?;
            let of = |a: usize, b: usize| free.iter().filter(|n| (a..b).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == *n))).count();
            (equal && !logic && !order && free.len() > 1).then_some(of(0, at) == free.len() && of(at, s.len_tokens()) == free.len())
        };
        let both = logic || same().unwrap_or(false);
        let names: Vec<&String> = free.iter().filter(|n| vector(n)).collect();
        let said = names.iter().map(|n| n.trim_start_matches("vec_")).collect::<Vec<_>>().join("、");
        let spaces: &[(&str, &str)] = if source.contains('×') { &[("ℝ^(3)", " 3 次元の")] } else { &[("ℝ^(n)", ""), ("ℝ^(3)", " 3 次元の")] };
        return Some(
            spaces
                .iter()
                .map(|(space, what)| Full {
                    text: format!("{}({source})", free.iter().map(|n| format!("@forall({}∈{}) ", written(n), if vector(n) { space } else { "ℝ" })).collect::<String>()),
                    note: format!("∀ が省かれていると読みました（どの{what}ベクトル {said} でも）"),
                    both,
                    integers: false,
                })
                .collect(),
        );
    }

    // 数の文字: 小文字 1 つか、ギリシャ文字
    let letter = |n: &String| (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "e") || ["alpha", "beta", "gamma", "delta", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau", "omega", "varepsilon", "epsilon"].contains(&n.as_str());
    // 対数・累乗の公式 $\log_aMN=\log_aM+\log_aN$ の M・N は数
    let powers = equal && !logic && !order && !divides && ["sqrt(", "surd(", "ln", "log", "^("].iter().any(|w| source.contains(w));
    let inside_log = |n: &String| powers && source.contains("log") && matches!(n.as_str(), "M" | "N" | "P" | "Q");
    if !free.iter().all(|n| letter(n) || inside_log(n)) {
        return None;
    }
    // 括弧の前の f・g・u などは、決めていない関数
    if free.iter().any(|n| !matches!(n.as_str(), "a" | "b" | "c" | "d" | "k" | "m" | "n" | "x" | "y" | "z") && called(n)) {
        return None;
    }

    // 整数の文
    let calls = |w: &str| source.contains(&format!("{w} (")) || source.contains(&format!("{w}("));
    let (gcd, lcm) = (calls("gcd"), calls("lcm"));
    if gcd || lcm || divides || source.contains("mod(") || source.contains("%%") {
        if free.iter().any(|n| coordinate(n)) {
            return None;
        }
        // 法に書いた文字
        let moduli: Vec<&String> = free.iter().filter(|n| source.contains(&format!("%%{n}")) || source.contains(&format!(",{n})=0")) && source.contains("mod(")).collect();
        let raised = crate::parser::parse_formula(&source, &[]).map(|f| crate::textbook::whole_claims::naturals(&f)).unwrap_or_default();
        let natural = |n: &str| gcd || lcm || moduli.iter().any(|m| *m == n) || raised.iter().any(|m| m == n);
        let sides = || {
            let at = s.find_outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)))?;
            let all = |a: usize, b: usize| free.iter().all(|n| (a..b).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n)));
            Some(equal && !source.contains("mod(") && free.len() > 1 && all(0, at) && all(at, s.len_tokens()))
        };
        let (n, z): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| natural(n));
        let what = [(z, "整数"), (n, "自然数")].into_iter().filter(|(v, _)| !v.is_empty()).map(|(v, k)| format!("どの{k} {} でも", list(&v))).collect::<Vec<_>>().join("、");
        let both = logic || sides().unwrap_or(false);
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|n| if natural(n) { "ℕ" } else { "ℤ" })), note: format!("∀ が省かれていると読みました（{what}）"), both, integers: true }]);
    }

    // 文字の累乗・対数の公式は、底と真数が正、根号と累乗の番号の文字が自然数
    if powers {
        // 底が決めていない文字の log_a xy=log_a x+log_a y は、座標の図にならない
        let based = bases(&s).iter().any(|b| free.contains(b) && !coordinate(b));
        if free.iter().any(|n| coordinate(n)) && !based {
            return None;
        }
        let index = |n: &str| crate::letter_kinds::whole_or(n, matches!(n, "i" | "j" | "k" | "l" | "m" | "n"));
        let (whole, positive): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| index(n));
        // 底の文字は 1 でない
        let bases = bases(&s);
        let what = [(positive, "正の数"), (whole, "自然数")].into_iter().filter(|(v, _)| !v.is_empty()).map(|(v, k)| format!("どの{k} {} でも", list(&v))).collect::<Vec<_>>().join("、");
        let what = if bases.is_empty() { what } else { format!("{what}。底は 1 でない") };
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|n| if index(n) { "ℕ" } else if bases.iter().any(|b| b == n) { "(0,∞)∖⦃1⦄" } else { "(0,∞)" })), note: format!("∀ が省かれていると読みました（{what}）"), both: false, integers: false }]);
    }

    // 最大・最小・絶対値・床の等式 $\max(a,b)=\frac{a+b+|a-b|}2$・$\lfloor x+n\rfloor=\lfloor x\rfloor+n$。床の中の番号の文字は整数
    if equal && !order && !logic && ["max", "min", "abs(", "floor(", "ceil("].iter().any(|w| source.contains(w)) && free.iter().any(|n| !coordinate(n)) {
        let round = source.contains("floor(") || source.contains("ceil(");
        let (whole, real): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| crate::letter_kinds::whole_or(n, round && matches!(n.as_str(), "k" | "l" | "m" | "n")));
        let what = [(&real, "実数"), (&whole, "整数")].into_iter().filter(|(v, _)| !v.is_empty()).map(|(v, k)| format!("どの{k} {} でも", list(v))).collect::<Vec<_>>().join("、");
        // ⌊⌊x⌋/n⌋ = ⌊x/n⌋ の分母の n は自然数
        let below = nonzero(&source).unwrap_or_default();
        let natural = |n: &String| crate::generic::uses(&below, n);
        let what = if whole.iter().any(|n| natural(n)) { what.replace("どの整数", "どの自然数") } else { what };
        // どの文字も両辺にある等式なら、偽とも言う
        let at = s.find_outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)));
        let both = round && !whole.is_empty() && at.is_some_and(|at| free.iter().all(|n| [(0, at), (at, s.len_tokens())].iter().all(|(a, b)| (*a..*b).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n)))));
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|n| if whole.iter().any(|w| *w == n) { if natural(&n.to_string()) { "ℕ" } else { "ℤ" } } else { "ℝ" })), note: format!("∀ が省かれていると読みました（{what}）"), both, integers: false }]);
    }

    // 二項係数・階乗の等式の文字は自然数
    if equal && !order && !logic && ["nCr(", "nPr(", "!"].iter().any(|w| source.contains(w)) && free.iter().all(|n| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n" | "r")) {
        let at = s.find_outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)))?;
        let both = free.iter().all(|n| [(0, at), (at, s.len_tokens())].iter().all(|(a, b)| (*a..*b).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n))));
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|_| "ℕ")), note: format!("∀ が省かれていると読みました（どの自然数 {} でも）", list(&free.iter().collect::<Vec<_>>())), both, integers: true }]);
    }

    // 二項係数・階乗の等式 $\binom n2=\frac{n(n-1)}2$ の番号は自然数
    if equal && !order && !logic && source.contains("nCr(") && free.iter().all(|n| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n" | "r" | "p" | "q")) {
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|_| "ℕ")), note: format!("∀ が省かれていると読みました（どの自然数 {} でも）", list(&free.iter().collect::<Vec<_>>())), both: false, integers: false }]);
    }

    // 実数の不等式と同値
    if !(order || logic) {
        return None;
    }
    let (points, rest): (Vec<String>, Vec<String>) = free.iter().cloned().partition(|n| coordinate(n));
    if rest.is_empty() {
        return None;
    }
    // 座標があれば、残りの文字は「どの値でも」を補う段（constants.rs）が読む
    if !points.is_empty() {
        let note = format!("∀ が省かれていると読みました（どの実数 {} でも）", list(&points.iter().collect::<Vec<_>>()));
        // 両辺に同じ文字のある $(a^2+b^2)(x^2+y^2)\le(ax+by)^2$ は、どの文字でも
        if !logic && stated(&source, &free) {
            let all = format!("∀ が省かれていると読みました（どの実数 {} でも）", list(&free.iter().collect::<Vec<_>>()));
            return Some(vec![Full { text: format!("{}({source})", heads(&free, &|_| "ℝ")), note: all, both: true, integers: false }, Full { text: format!("{}({source})", heads(&points, &|_| "ℝ")), note, both: logic, integers: false }]);
        }
        return Some(vec![Full { text: format!("{}({source})", heads(&points, &|_| "ℝ")), note, both: logic, integers: false }]);
    }
    let names = list(&free.iter().collect::<Vec<_>>());
    // $\varepsilon$ は正の数、$\lfloor\ \rfloor$ のある文の番号の文字は整数
    let round = calls("floor") || calls("ceil");
    // $4n+3=a^2+b^2\Rightarrow n=0$: 番号の文字とほかの文字の、四則と累乗だけの等式の「ならば」は、整数の文
    let diophantine = logic && equal && !order && !source.contains(['/', '@', '.', '∈']) && free.len() > 1
        && free.iter().any(|n| matches!(n.as_str(), "k" | "m" | "n"))
        && free.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()))
        && (0..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Func(_))));
    let whole = |n: &str| crate::letter_kinds::whole_or(n, diophantine || round && matches!(n, "k" | "l" | "m" | "n"));
    let small = |n: &str| matches!(n, "varepsilon" | "epsilon");
    // $a\ge b\Rightarrow\sqrt a\ge\sqrt b$ の、根号・対数の中に 1 文字だけで入る文字は、値のある範囲
    let inside = |n: &str, heads: &[&str]| {
        let w = written(n);
        heads.iter().any(|h| [format!("{h}({w})"), format!("{h}( {w} )"), format!("{h} {w}"), format!("{h} ({w})")].iter().any(|p| source.match_indices(p.as_str()).any(|(k, _)| !source[k + p.len()..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '^')))))
    };
    // $0<a<b\Rightarrow\dots$ の a・b は、条件がもう正の数と言っている（文をそのまま判定に渡す）
    let above_zero = |n: &str| logic && source.split(['(', ')', '∧', '⇒', '⇔']).any(|p| p.trim().strip_prefix("0<").is_some_and(|r| r.split('<').any(|x| x.trim() == n)));
    let range = |n: &str| {
        if small(n) || logic && inside(n, &["ln", "log"]) && !above_zero(n) {
            "(0,∞)"
        } else if whole(n) {
            "ℤ"
        } else if logic && inside(n, &["sqrt"]) {
            "[0,∞)"
        } else {
            "ℝ"
        }
    };
    let what = [("正の数", free.iter().filter(|n| range(n) == "(0,∞)").collect::<Vec<_>>()), ("整数", free.iter().filter(|n| range(n) == "ℤ").collect()), ("0 以上の数", free.iter().filter(|n| range(n) == "[0,∞)").collect()), ("実数", free.iter().filter(|n| range(n) == "ℝ").collect())].into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("どの{k} {} でも", list(&v))).collect::<Vec<_>>().join("、");
    // 2 つ以上の文字がどれも両辺にある不等式 $e^{\frac{a+b}2}\ge\frac{e^a+e^b}2$ は、範囲を描く式でなく公式の主張
    let shared = || {
        let at = s.find_outside(|t| matches!(t, Tok::Rel(_)))?;
        let after = (at + 1..s.len_tokens()).find(|k| !matches!(s.tok(*k), Some(Tok::Rel(_))))?;
        let all = |a: usize, b: usize| free.iter().all(|n| (a..b).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n)));
        // 1 次式どうし $a+b<2a-b$ は、範囲の条件かもしれない
        let curved = ["^", "sqrt(", "surd(", "ln", "log", "abs(", "exp", "sin", "cos", "/"].iter().any(|w| source.contains(w));
        Some(order && !equal && free.len() >= 2 && curved && all(0, at) && all(after, s.len_tokens()))
    };
    let claim = logic || stated(&source, &free) || shared().unwrap_or(false);
    // 根号・対数のある公式の反例は、正の数の中で探す（$a=-1,\ b=0$ は $\sqrt{ab}\le\frac{a+b}2$ の反例でない）
    let rooted = ["sqrt(", "surd(", "ln", "log"].iter().any(|w| source.contains(w));
    let mut out = vec![Full { text: format!("{}({source})", heads(&free, &range)), note: format!("∀ が省かれていると読みました（{what}）"), both: if rooted { logic } else { claim }, integers: false }];
    // $\frac ab=\frac cd\Rightarrow\frac{a+c}{b+d}=\frac ab$ の分母は 0 でない
    if let Some(text) = divided(&source).filter(|_| logic) {
        out.push(Full { text: format!("{}({text})", heads(&free, &|_| "ℝ")), note: format!("∀ が省かれていると読みました（どの実数 {names} でも。分母が 0 になる値は除きます）"), both: true, integers: false });
    }
    // 根号・対数のある $\frac{a+b}2\ge\sqrt{ab}$・$\ln a\le a-1$ の文字は、正の数
    if rooted {
        let positive = Full { text: format!("{}({source})", heads(&free, &|_| "(0,∞)")), note: format!("文字は正の数と読みました（どの正の数 {names} でも）"), both: claim, integers: false };
        out.insert(if logic { out.len() } else { 0 }, positive);
    }
    Some(out)
}
