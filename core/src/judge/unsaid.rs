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

/// 省いた ∀ を補った文。試す順
pub(crate) fn read(source: &str, params: &Params) -> Vec<Full> {
    // 番号の文・条件を後ろに並べた文（unsaid_index.rs）
    let mut out = super::unsaid_index::read(source, params);
    out.extend(full(source, params).unwrap_or_default());
    out
}

fn full(source: &str, params: &Params) -> Option<Vec<Full>> {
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
        let natural = |n: &str| gcd || lcm || moduli.iter().any(|m| *m == n);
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
        if free.iter().any(|n| coordinate(n)) {
            return None;
        }
        let index = |n: &str| matches!(n, "i" | "j" | "k" | "l" | "m" | "n");
        let (whole, positive): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| index(n));
        // 底の文字は 1 でない
        let bases: Vec<String> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Op("logbase".into()))).filter_map(|k| s.close(k + 1).map(|end| s.chars(s.start(k + 2), s.start(end)))).flat_map(|t| Scan::new(&t).map(|s| s.names()).unwrap_or_default()).collect();
        let what = [(positive, "正の数"), (whole, "自然数")].into_iter().filter(|(v, _)| !v.is_empty()).map(|(v, k)| format!("どの{k} {} でも", list(&v))).collect::<Vec<_>>().join("、");
        let what = if bases.is_empty() { what } else { format!("{what}。底は 1 でない") };
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|n| if index(n) { "ℕ" } else if bases.iter().any(|b| b == n) { "(0,∞)∖⦃1⦄" } else { "(0,∞)" })), note: format!("∀ が省かれていると読みました（{what}）"), both: false, integers: false }]);
    }

    // 最大・最小・絶対値・床の等式 $\max(a,b)=\frac{a+b+|a-b|}2$・$\lfloor x+n\rfloor=\lfloor x\rfloor+n$。床の中の番号の文字は整数
    if equal && !order && !logic && ["max", "min", "abs(", "floor(", "ceil("].iter().any(|w| source.contains(w)) && free.iter().any(|n| !coordinate(n)) {
        let round = source.contains("floor(") || source.contains("ceil(");
        let (whole, real): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| round && matches!(n.as_str(), "k" | "l" | "m" | "n"));
        let what = [(&real, "実数"), (&whole, "整数")].into_iter().filter(|(v, _)| !v.is_empty()).map(|(v, k)| format!("どの{k} {} でも", list(v))).collect::<Vec<_>>().join("、");
        return Some(vec![Full { text: format!("{}({source})", heads(&free, &|n| if whole.iter().any(|w| *w == n) { "ℤ" } else { "ℝ" })), note: format!("∀ が省かれていると読みました（{what}）"), both: false, integers: false }]);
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
    let claim = logic || stated(&source, &free);
    // 根号のある $\frac{a+b}2\ge\sqrt{ab}$ の文字は正の数なので、負の数の反例は言わない
    let signed = logic || claim && !["sqrt(", "surd(", "ln", "log"].iter().any(|w| source.contains(w));
    let mut out = vec![Full { text: format!("{}({source})", heads(&free, &|_| "ℝ")), note: format!("∀ が省かれていると読みました（どの実数 {names} でも）"), both: signed, integers: false }];
    // $\frac ab=\frac cd\Rightarrow\frac{a+c}{b+d}=\frac ab$ の分母は 0 でない
    if let Some(text) = divided(&source).filter(|_| logic) {
        out.push(Full { text: format!("{}({text})", heads(&free, &|_| "ℝ")), note: format!("∀ が省かれていると読みました（どの実数 {names} でも。分母が 0 になる値は除きます）"), both: true, integers: false });
    }
    // 根号・対数のある $\frac{a+b}2\ge\sqrt{ab}$・$\ln a\le a-1$ の文字は、正の数
    if ["sqrt(", "surd(", "ln", "log"].iter().any(|w| source.contains(w)) {
        out.push(Full { text: format!("{}({source})", heads(&free, &|_| "(0,∞)")), note: format!("文字は正の数と読みました（どの正の数 {names} でも）"), both: claim, integers: false });
    }
    Some(out)
}
