//! 数論の行の書き方（検算 qa9）を、前からある道が読める文に直す。答えになるものは、どれも整数のまま正確に計算する:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\{3^k\bmod11\mid k\in\mathbb N\}$（番号で周期を持つ整数の式の像） | 値を並べた集合。周期 1 つ分で全部（[`crate::judge::residues::orbit`]） |
//! | $\{k\in\mathbb N\mid2^k\mid30!\}$ | $k\le v$（$v$ は、素因数の重複度の比の切り捨ての最小値） |
//! | $\{p\in\mathbb P\mid\cdots\}$・$97\in\mathbb P$（$\mathbb P$ を決めた行が無いとき） | 素数か（`isprime`） |
//! | $\operatorname{ord}_{35}(8)$（35 は素数でない） | $8^k\equiv1$ となるいちばん小さい $k\ge1$。素数の添字は、今までどおり $p$ で割り切れる回数 |
//! | $\sum_{a=1}^{16}\left(\frac a{17}\right)$・$\left(\frac{6}{7}\right)=\left(\frac27\right)\left(\frac37\right)$ | ルジャンドルの記号（下の [`symbols`]） |
//! | $[\overline{1,2}]$ | 循環する連分数の値（2 次方程式の正の根） |
//! | $\lvert GL_n(\mathbb F_q)\rvert$・$\lvert SL_n(\mathbb F_q)\rvert$・$\#\mathbb F_q$ | 個数（$q$ は素数の冪。$\lvert\mathbb F_q\rvert$ は環の行（`rings/eval.rs`）） |
//! | $\sum_{x\in\{z\in\mathbb C\mid P(z)=0\}}f(x)$・$\prod$ | 正確な分数（[`crate::rings::root_sums`]） |
//! | $\Phi_n(x)$（$n$ は数。$\Phi$ を決めた行が無いとき） | 円分多項式 |

use super::{Read, Sheet};
use crate::eval::Params;
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 整数の素因数と重複度（試し割り。約 $10^{12}$ までの数）
fn factors(mut n: i128) -> Option<Vec<(i128, i128)>> {
    if !(1..=1_000_000_000_000).contains(&n) {
        return None;
    }
    let mut out = Vec::new();
    let mut d = 2;
    while d * d <= n {
        let mut k = 0;
        while n % d == 0 {
            n /= d;
            k += 1;
        }
        if k > 0 {
            out.push((d, k));
        }
        d += 1;
    }
    if n > 1 {
        out.push((n, 1));
    }
    Some(out)
}

/// 決まった文字の値（整数のスライダー）を引く。使った名前は `used` に
struct Values<'a> {
    params: &'a Params,
    used: Vec<String>,
}

impl Values<'_> {
    /// 整数の式の値（i128 に入るとき）
    fn whole(&mut self, e: &crate::parser::Expr) -> Option<i128> {
        use crate::parser::{BinOp, Expr};
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 9e15 => *v as i128,
            Expr::Var(n) => {
                let v = self.params.get(n).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 9e15)?.re as i128;
                if !self.used.contains(n) {
                    self.used.push(n.clone());
                }
                v
            }
            Expr::Neg(a) => -self.whole(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.whole(a)?, self.whole(b)?);
                match op {
                    BinOp::Add => a.checked_add(b)?,
                    BinOp::Sub => a.checked_sub(b)?,
                    BinOp::Mul => a.checked_mul(b)?,
                    BinOp::Div => (b != 0 && a % b == 0).then(|| a / b)?,
                    BinOp::Pow => a.checked_pow(u32::try_from(b).ok()?)?,
                }
            }
            _ => return None,
        })
    }

    fn of(&mut self, text: &str) -> Option<i128> {
        let e = crate::parser::parse(text.trim()).ok()?;
        self.whole(&e)
    }

    /// 0 でない整数の式の、素数 p の重複度（階乗・べきは、値を作らずに）
    fn multiplicity(&mut self, e: &crate::parser::Expr, p: i128) -> Option<i128> {
        use crate::functions::Func;
        use crate::parser::{BinOp, Expr};
        let factorial = |n: i128| {
            let (mut out, mut n) = (0, n);
            while n > 0 {
                n /= p;
                out += n;
            }
            out
        };
        match e {
            Expr::Bin(BinOp::Mul, a, b) => return Some(self.multiplicity(a, p)? + self.multiplicity(b, p)?),
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = self.whole(k).filter(|k| *k >= 0)?;
                return self.multiplicity(a, p)?.checked_mul(k);
            }
            Expr::Neg(a) => return self.multiplicity(a, p),
            // n! は Γ(n + 1)
            Expr::Call(Func::Gamma, a) if a.len() == 1 => return Some(factorial(self.whole(&a[0]).filter(|n| *n >= 1)? - 1)),
            Expr::Call(Func::NCr, a) if a.len() == 2 => {
                let (n, k) = (self.whole(&a[0])?, self.whole(&a[1])?);
                return (0 <= k && k <= n).then(|| factorial(n) - factorial(k) - factorial(n - k));
            }
            _ => {}
        }
        let mut n = self.whole(e).filter(|n| *n != 0)?;
        let mut k = 0;
        while n % p == 0 {
            n /= p;
            k += 1;
        }
        Some(k)
    }
}

/// 文字の残らない整数の式の値
pub(super) fn whole(e: &crate::parser::Expr) -> Option<i128> {
    Values { params: &Params::new(), used: Vec::new() }.whole(e)
}

/// $\mathbb P$ を決めた行・スライダーがあるか
fn decided(sheet: &Sheet, names: &[&str]) -> bool {
    let head = |l: &str| -> String {
        let l = l.trim_start();
        let name = match l.strip_prefix('{') {
            Some(r) => r.split('}').next().unwrap_or(""),
            None => l.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(""),
        };
        // 数の添字の Φ₁₂(x)=…・ord₂₈(3)=6 は、名前を決める行ではない
        let rest = l.trim_start_matches('{')[name.len()..].trim_start_matches('}').trim_start();
        let index = rest.strip_prefix('_').map(|r| r.trim_start_matches('(').trim_start());
        let first = rest.starts_with(['=', '(', '_', '⇔']) && !index.is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        if first { name.to_string() } else { String::new() }
    };
    names.iter().any(|n| sheet.params.contains_key(*n)) || sheet.lines.iter().any(|l| l.contains(['=', '⇔']) && names.contains(&head(l).as_str()))
}

/// `x∈{vec_P}` を、x が素数かの式に。∀・∃・Σ の範囲は、今までの道が読むのでそのまま
fn primes(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Option<String> {
    const NAMES: [&str; 2] = ["{vec_P}", "{bb_P}"];
    if !NAMES.iter().any(|n| line.contains(n)) || decided(sheet, &["vec_P", "bb_P"]) {
        return None;
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    while let Some((k, sign)) = out[from..].char_indices().find(|(_, c)| matches!(c, '∈' | '∉')).map(|(k, c)| (from + k, c)) {
        let after = k + sign.len_utf8();
        from = after;
        let rest = out[after..].trim_start();
        let Some(name) = NAMES.iter().find(|n| rest.starts_with(**n)) else { continue };
        let end = after + (out[after..].len() - rest.len()) + name.len();
        // 後ろに式が続く ℙ(…)・ℙ^2 は、確率・射影空間
        if out[end..].trim_start().starts_with(['(', '^', '_', '[']) {
            continue;
        }
        let start = left(&out[..k]);
        let of = out[start..k].trim().to_string();
        let before = out[..start].trim_end();
        let open = before.strip_suffix('(').map(str::trim_end).unwrap_or(before);
        let bound = ["@forall", "@exists", "@unique"].iter().any(|w| open.ends_with(w)) || before.ends_with(';') && (before.contains("set(") || before.contains("@bigcup(") || before.contains("@bigcap("));
        if of.is_empty() || bound {
            continue;
        }
        let single = of.chars().count() == 1 && of.chars().all(char::is_alphabetic);
        // {p ∣ (p∈ℙ)∧…} の p は、自然数を動く文字
        let runs = single && sign == '∈' && before.ends_with(&format!("⦃{of}∣(")) && out[end..].trim_start().starts_with(')');
        let new = if runs { format!("{of}∈ℕ)∧( isprime ({of})=1") } else { format!("{} isprime ({of})={}", if start == 0 { "" } else { " " }, u8::from(sign == '∈')) };
        out.replace_range(start..end, new.trim_start_matches(|c| start == 0 && c == ' '));
        from = start + new.trim_start_matches(|c| start == 0 && c == ' ').len();
        hit = true;
    }
    hit.then_some(out)
}

/// 所属の左の式の始まり（条件の区切り・開く括弧・束縛の後ろ）
fn left(text: &str) -> usize {
    let mut depth = 0i32;
    for (k, c) in text.char_indices().rev() {
        match c {
            ')' | '⦄' | ']' | '⟧' => depth += 1,
            '(' | '⦃' | '[' | '⟦' => {
                if depth == 0 {
                    return k + c.len_utf8();
                }
                depth -= 1;
                // ∀・∃ の束縛の括弧の後ろから
                if depth == 0 && c == '(' && ["@forall", "@exists", "@unique"].iter().any(|w| text[..k].ends_with(w)) {
                    return k + matching(&text[k..]).map_or(0, |e| e + 1);
                }
            }
            ',' | '∧' | '∨' | '¬' | '⇒' | '⇔' | '∣' | ';' if depth == 0 => return k + c.len_utf8(),
            _ => {}
        }
    }
    0
}

/// $\{E(k)\mid k\in\mathbb N\}$ の、番号で周期を持つ整数の式の値を並べる。$\{k\in\mathbb N\mid c^k\mid N\}$ は $k\le v$
fn builders(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains('⦃') || !line.contains(['ℕ', 'ℤ']) {
        return None;
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    let mut values = Values { params: sheet.params, used: Vec::new() };
    while let Some(k) = out[from..].find('⦃').map(|k| from + k) {
        from = k + '⦃'.len_utf8();
        let Some(end) = matching(&out[k..]).map(|e| k + e) else { break };
        let inner = out[from..end].to_string();
        let Some((bar, _)) = outside(&inner, |c| c == '∣').first().copied() else { continue };
        let (head, cond) = (inner[..bar].trim(), inner[bar + '∣'.len_utf8()..].trim());
        if let Some((list, period, used)) = periodic(head, cond, sheet.params) {
            let list: Vec<String> = list.iter().map(ToString::to_string).collect();
            notes.push(format!("番号が進むと値は周期 {period} でくり返すので、これで全部です"));
            let new = format!("⦃{}⦄", list.join(","));
            out.replace_range(k..end + '⦄'.len_utf8(), &new);
            values.used.extend(used);
            from = k + new.len();
            hit = true;
        } else if let Some((g, all)) = multiples(head, cond, &mut values) {
            // 1 次式の整数の値の全部は、係数の最大公約数の倍数の全部
            notes.push(format!("整数を動かした {} の値の全体は、係数の最大公約数 {g} の倍数の全体です", crate::expand::screen_name(head).replace('*', "")));
            let new = format!("⦃{g}n∣n∈{}⦄", if all { "ℤ" } else { "ℕ" });
            out.replace_range(k..end + '⦄'.len_utf8(), &new);
            from = k + new.len();
            hit = true;
        } else if let Some(t) = powers(head, cond, &mut values) {
            out.replace_range(from..end, &format!("{head}∣{t}"));
            hit = true;
        }
    }
    if hit {
        super::depends(&out, values.used);
    }
    hit.then_some(out)
}

/// $\{18x+26y\mid x,y\in\mathbb Z,\ 18x+26y>0\}$ の係数の最大公約数と、負の値も入るか（正の条件が無いか）。
/// 正の条件の無い集合は、今までの道が読むので None
fn multiples(head: &str, cond: &str, values: &mut Values) -> Option<(i128, bool)> {
    let packed = |t: &str| bare(t).chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let positive = [format!("{}>0", packed(head)), format!("0<{}", packed(head))];
    let mut vars: Vec<String> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    let mut hit = false;
    for p in split(bare(cond), |c| matches!(c, ',' | '∧')) {
        let p = packed(p);
        if positive.contains(&p) {
            hit = true;
        } else if p.chars().count() == 1 && p.chars().all(char::is_alphabetic) {
            waiting.push(p);
        } else {
            let (v, "ℤ") = p.split_once('∈')? else { return None };
            waiting.push(v.to_string());
            vars.append(&mut waiting);
        }
    }
    if !hit || !waiting.is_empty() || vars.len() < 2 || vars.iter().any(|v| v.chars().count() != 1 || values.params.contains_key(v)) {
        return None;
    }
    let e = crate::parser::parse(head).ok()?;
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    let given = values.params;
    let (c, 0) = crate::integer_bounds::linear(&e, &vars, &|n| given.get(n).filter(|v| v.im == 0.0).map(|v| v.re))? else { return None };
    used.into_iter().filter(|n| !vars.contains(n)).for_each(|n| values.used.push(n));
    let g = c.into_iter().fold(0, crate::rings::numbers::gcd);
    (g > 0).then_some((g, false))
}

/// 番号だけの式の像。値の並び・周期・使ったスライダー
pub(super) fn periodic(head: &str, cond: &str, params: &Params) -> Option<(Vec<i128>, i128, Vec<String>)> {
    if !(head.contains("%%") || head.contains("mod(") || head.contains("gcd") || head.contains("(-1)^")) || head.contains(['⦃', '@']) {
        return None;
    }
    let (v, set) = bare(cond).split_once('∈')?;
    let v = v.trim();
    let one = v.chars().count() == 1 && v.chars().all(char::is_alphabetic);
    let set: String = set.chars().filter(|c| !c.is_whitespace()).collect();
    let (from, both) = match set.as_str() {
        "ℕ" => (1, false),
        "(ℤ∩[0,∞))" => (0, false),
        "ℤ" => (0, true),
        _ => return None,
    };
    if !one || params.contains_key(v) {
        return None;
    }
    let e = crate::parser::parse(head).ok()?;
    if !e.uses_var(v) {
        return None;
    }
    let (list, period) = crate::judge::residues::orbit(&e, v, from, both, params)?;
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    used.retain(|n| n != v);
    Some((list, period, used))
}

/// 自然数の番号 k の集合の条件の $c^k\mid N$ を $k\le v$ に
fn powers(head: &str, cond: &str, values: &mut Values) -> Option<String> {
    let k = head.trim();
    if k.chars().count() != 1 || !cond.contains(&format!("^({k})∣")) || ![format!("({k}∈ℕ)"), format!("({k}∈(ℤ∩[0,∞)))")].iter().any(|t| cond.contains(t)) {
        return None;
    }
    let mark = format!("^({k})∣");
    let mut out = cond.to_string();
    let mut hit = false;
    while let Some(at) = out.find(&mark) {
        let start = left(&out[..at]);
        let stop = at + mark.len();
        // 式の終わり: 括弧の外の区切りか、閉じる括弧
        let rest = &out[stop..];
        let mut depth = 0i32;
        let end = rest.char_indices().find_map(|(j, c)| {
            depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
            (depth < 0 || depth == 0 && matches!(c, ',' | '∧' | '∨' | '⇒' | '⇔')).then_some(j)
        }).unwrap_or(rest.len());
        let base = values.of(&out[start..at]).filter(|c| *c >= 2)?;
        let big = crate::parser::parse(rest[..end].trim()).ok()?;
        let most = factors(base)?.into_iter().map(|(p, k)| Some(values.multiplicity(&big, p)? / k)).collect::<Option<Vec<_>>>()?.into_iter().min()?;
        out.replace_range(start..stop + end, &format!("{k}<={most}"));
        hit = true;
    }
    hit.then_some(out)
}

/// 法が素数でない $\operatorname{ord}_n(a)$: $a^k\equiv1\pmod n$ となるいちばん小さい $k\ge1$
fn orders(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    orders_by(line, sheet, notes, false)
}

/// 添字が素数でも、$p$ を法とする位数と読む（[`crate::second_reading`]）
pub(crate) fn orders_modulo(line: &str, sheet: &Sheet) -> Result<Option<String>, String> {
    orders_by(line, sheet, &mut Vec::new(), true)
}

fn orders_by(line: &str, sheet: &Sheet, notes: &mut Vec<String>, primes: bool) -> Result<Option<String>, String> {
    const HEAD: &str = "{ord}_";
    if !line.contains(HEAD) || decided(sheet, &["ord"]) {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    let mut prime = false;
    let mut values = Values { params: sheet.params, used: Vec::new() };
    while let Some(k) = out[from..].find(HEAD).map(|k| from + k) {
        let at = k + HEAD.len();
        from = at;
        let (index, next) = if out[at..].starts_with('(') {
            let Some(e) = matching(&out[at..]) else { break };
            (out[at + 1..at + e].to_string(), at + e + 1)
        } else {
            let d = out[at..].find(|c: char| !c.is_ascii_digit()).unwrap_or(out.len() - at);
            (out[at..at + d].to_string(), at + d)
        };
        let gap = out[next..].len() - out[next..].trim_start().len();
        let Some(close) = out[next + gap..].starts_with('(').then(|| matching(&out[next + gap..])).flatten() else { continue };
        let (Some(n), Some(a)) = (values.of(&index), values.of(&out[next + gap + 1..next + gap + close])) else { continue };
        if n < 2 || n > 1 << 40 || !primes && i64::try_from(n).is_ok_and(crate::functions::is_prime) {
            continue;
        }
        prime |= i64::try_from(n).is_ok_and(crate::functions::is_prime);
        let Some(order) = order(a, n) else {
            // 互いに素でなければ、どのべきも 1 にならない
            if crate::rings::numbers::gcd(a, n) != 1 {
                return Err(format!("{a} と {n} は互いに素でないので、{a}ᵏ ≡ 1 (mod {n}) となる k はありません（法 {n} の位数は決まりません）"));
            }
            continue;
        };
        notes.push(format!("ord_{n}(a) は、{n} を法とする位数（aᵏ ≡ 1 となる最小の正の整数 k）と読みました"));
        let new = order.to_string();
        out.replace_range(k..next + gap + close + 1, &new);
        from = k + new.len();
        hit = true;
    }
    if hit {
        super::depends(&out, values.used);
    }
    // 素数の添字が無ければ、ふつうの読みと同じ
    Ok((hit && (prime || !primes)).then_some(out))
}

/// $a$ の法 $n$ の位数（互いに素でなければ None）。$\varphi(n)$ の約数を、素因数で割りながら小さくする
fn order(a: i128, n: i128) -> Option<i128> {
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    if gcd(a, n) != 1 {
        return None;
    }
    let mut k = factors(n)?.iter().fold(n, |t, (p, _)| t / p * (p - 1));
    let power = |mut k: i128| {
        let (mut b, mut out) = (a.rem_euclid(n), 1 % n);
        while k > 0 {
            if k & 1 == 1 {
                out = out * b % n;
            }
            b = b * b % n;
            k >>= 1;
        }
        out
    };
    for (p, _) in factors(k)? {
        while k % p == 0 && power(k / p) == 1 % n {
            k /= p;
        }
    }
    Some(k)
}

const SYMBOL: &str = "ルジャンドルの記号と読みました（分数なら、括弧を外してください）";

/// `text` の頭の `(((a)/(p)))`（$\left(\frac ap\right)$。p は奇素数の数）の、a と p と、その後ろ
fn symbol(text: &str) -> Option<(&str, i128, &str)> {
    let t = text.strip_prefix("((")?;
    let end = matching(text)?;
    // 分子の括弧（@sum(k,0,(⦃a,b⦄);…) のように、2 つ目の括弧が丸括弧でないものは記号でない）
    let a = matching(t).filter(|_| t.starts_with('('))?;
    let rest = t[a + 1..].strip_prefix("/(")?;
    let p = rest.find(')')?;
    let of: i128 = rest[..p].trim().parse().ok()?;
    let whole = t.starts_with('(') && rest[p..].starts_with(")))") && end == text.len() - rest.len() + p + 2;
    (whole && of > 2 && i64::try_from(of).is_ok_and(crate::functions::is_prime)).then(|| (t[1..a].trim(), of, &text[end + 1..]))
}

/// ∀ の付いた文 $\forall p\in\{3,5,7\}\ \left(\frac{-1}p\right)=(-1)^{\frac{p-1}2}$・$p\ne q\Rightarrow\left(\frac pq\right)\left(\frac qp\right)=(-1)^{\cdots}$・
/// $\left(\frac{ab}7\right)=\left(\frac a7\right)\left(\frac b7\right)$: どちらの辺も記号の積か $\pm1$・$(-1)^{\cdots}$ で、分母がどれも奇素数（数か、奇素数だけを動く文字）のとき。
/// 分数と読めば、どの値でも正しい等式（$\frac pq\cdot\frac qp=1$ など）は、分数のまま
fn laws(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const FOR: &str = "@forall(";
    if !line.contains("(((") || !line.trim_start().starts_with(FOR) {
        return None;
    }
    let mut rest = line.trim_start();
    // 奇素数だけを動く文字と、そのほかの文字
    let mut odd: Vec<&str> = Vec::new();
    while let Some(t) = rest.strip_prefix(FOR) {
        let end = matching(&rest[FOR.len() - 1..])? - 1;
        let (names, over) = t[..end].split_once('∈')?;
        let over = over.trim();
        let listed = over.strip_prefix('⦃').and_then(|o| o.strip_suffix('⦄')).is_some_and(|o| {
            split(o, |c| c == ',').iter().all(|v| v.trim().parse::<i64>().is_ok_and(|p| p > 2 && crate::functions::is_prime(p)))
        });
        // 素数の全体は、2 を除く条件 p>2・p≠2 が付いているとき
        let named = |n: &str| over == "{vec_P}" && [">2", "≠2", ">=3"].iter().any(|w| line.contains(&format!("{n}{w}⇒")) || line.contains(&format!("({n}{w})")));
        odd.extend(split(names, |c| c == ',').into_iter().map(str::trim).filter(|n| listed || named(n)));
        rest = t[end + 1..].trim_start();
    }
    let from = outside(rest, |c| c == '⇒').last().map_or(0, |x| x.0 + '⇒'.len_utf8());
    let body = &rest[from..];
    // `(((a)/(p)))` の、a と p と、その後ろ
    let one = |t: &str| -> Option<(String, String, usize)> {
        let t0 = t.strip_prefix("((")?;
        let end = matching(t)?;
        let a = matching(t0).filter(|_| t0.starts_with('('))?;
        let under = t0[a + 1..].strip_prefix("/(")?.strip_suffix(&t[end + 1..])?.strip_suffix(")))")?.trim();
        let prime = under.parse::<i64>().map_or(odd.contains(&under), |p| p > 2 && crate::functions::is_prime(p));
        prime.then(|| (t0[1..a].trim().to_string(), under.to_string(), end + 1))
    };
    let sign = |t: &str| {
        let t = t.trim().trim_start_matches('*').trim_start();
        t.is_empty() || matches!(t, "1" | "-1") || t.strip_prefix("(-1)^").is_some_and(|k| matching(k) == Some(k.len() - 1))
    };
    // 1 つの辺: 記号の積（と ±1・(−1)^… の積）。書き直した文と、記号の一覧
    let side = |t: &str| -> Option<(String, Vec<(String, String)>)> {
        let mut t = t.trim();
        let (mut out, mut all) = (String::new(), Vec::new());
        if let Some(r) = t.strip_prefix('-').filter(|r| r.trim_start().starts_with("(((")) {
            out.push('-');
            t = r.trim_start();
        }
        while let Some((a, p, end)) = one(t) {
            out.push_str(&format!("{} legendreSymbol ({a},{p})", if all.is_empty() { "" } else { "*" }));
            all.push((a, p));
            t = t[end..].trim_start().trim_start_matches('*').trim_start();
        }
        sign(t).then_some(())?;
        if !t.is_empty() {
            out.push_str(if all.is_empty() { "" } else { "*" });
            out.push_str(t);
        }
        Some((out, all))
    };
    let [(at, '=')] = outside(body, |c| matches!(c, '=' | '≠' | '<' | '>' | '∧' | '∨' | '⇔'))[..] else { return None };
    let (left, right) = (side(&body[..at])?, side(&body[at + 1..])?);
    if left.1.is_empty() && right.1.is_empty() {
        return None;
    }
    // 分数としていつも正しい: (p/q)(q/p)=1・同じ記号どうし
    let (l, r) = (&left.1, &right.1);
    let turned = |v: &[(String, String)]| matches!(v, [a, b] if a.0 == b.1 && a.1 == b.0);
    if l == r || turned(l) && right.0 == "1" || turned(r) && left.0 == "1" {
        return None;
    }
    notes.push(SYMBOL.into());
    Some(format!("{}{}={}", &line[..line.len() - body.len()], left.0, right.0))
}

/// 並べた記号だけの積なら、その全部（`*`・空白でつないでもよい）
fn product(text: &str) -> Option<Vec<(String, i128)>> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let (a, p, next) = symbol(rest)?;
        out.push((a.to_string(), p));
        rest = next.trim_start().trim_start_matches('*').trim_start();
    }
    (!out.is_empty()).then_some(out)
}

/// ルジャンドルの記号と読む形（ただの分数の積・和と間違えない所だけ）:
///
/// - 剰余の全部を動く和 $\sum_{a=1}^{p-1}\left(\frac{f(a)}p\right)$・$\sum_{x=0}^{p-1}$ の中身が、記号 1 つ（と $e^{\cdots}$ の積）だけ
/// - 同じ素数の記号の積の等式で、分子の積が等しいもの $\left(\frac{ab}p\right)=\left(\frac ap\right)\left(\frac bp\right)$
/// - 相互法則の形 $\left(\frac pq\right)\left(\frac qp\right)=-1$・$(-1)^{\cdots}$、$\left(\frac ap\right)=(-1)^{\cdots}$、$\left(\frac pq\right)=\pm\left(\frac qp\right)$
///
/// どれも、分数として正しい等式は、分数のまま
fn symbols(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains("(((") && !line.contains(") ((") {
        return None;
    }
    let written = |a: &str, p: i128| format!(" legendreSymbol ({a},{p})");
    let text = |v: &[(String, i128)]| v.iter().map(|(a, p)| written(a, *p)).collect::<Vec<_>>().join("*");
    let mut out = None;
    if let Some(k) = line.find("@sum(") {
        let open = k + "@sum".len();
        let end = open + matching(&line[open..])?;
        let parts = split(&line[open + 1..end], |c| c == ',');
        let body = line[end + 1..].trim_start();
        if let ([v, a, b], Some((of, p, rest))) = (parts.as_slice(), symbol(body)) {
            let full = b.trim().parse::<i128>().is_ok_and(|b| b == p - 1) && matches!(a.trim(), "0" | "1");
            let alone = rest.trim_start().is_empty() || rest.trim_start().starts_with(['=', '≠', '<', '>', ',', 'e']);
            if full && alone && crate::generic::uses(of, v.trim()) {
                out = Some(format!("{}{}{rest}", &line[..=end], written(of, p)));
            }
        }
    } else if let [(at, '=')] = outside(line, |c| matches!(c, '=' | '≠' | '<' | '>'))[..] {
        let (l, r) = (line[..at].trim(), line[at + 1..].trim());
        // 記号が右辺にだけある $-\left(\frac73\right)=\left(\frac37\right)$ も、同じ等式
        let (l, r) = if product(l).is_none() && product(r).is_some() { (r, l) } else { (l, r) };
        let mut values = Values { params: &Params::new(), used: Vec::new() };
        let mut times = |v: &[(String, i128)]| v.iter().try_fold(1i128, |s, (a, _)| s.checked_mul(values.of(a)?));
        let fraction = |v: &[(String, i128)], top: i128| v.iter().try_fold(1i128, |s, (_, p)| s.checked_mul(*p)).map(|b| (top, b));
        let sign = |t: &str| t.starts_with("(-1)^") || matches!(t, "-1");
        let minus = |t: &str| t.strip_prefix('-').and_then(|t| product(t));
        match (product(l), product(r)) {
            (Some(x), Some(y)) => {
                let (a, b) = (times(&x)?, times(&y)?);
                let (p, q) = (fraction(&x, a)?, fraction(&y, b)?);
                let same = x.iter().chain(&y).all(|s| s.1 == x[0].1) && a == b && x.len() != y.len();
                let turned = x.len() == 1 && y.len() == 1 && x[0].0 == y[0].1.to_string() && y[0].0 == x[0].1.to_string();
                if (same || turned) && p.0.checked_mul(q.1)? != q.0.checked_mul(p.1)? {
                    out = Some(format!("{}={}", text(&x), text(&y)));
                }
            }
            (Some(x), None) if sign(r) || minus(r).is_some() => {
                let turned = |x: &[(String, i128)], y: &[(String, i128)]| x.len() == 1 && y.len() == 1 && x[0].0 == y[0].1.to_string() && y[0].0 == x[0].1.to_string();
                let mutual = x.len() == 2 && turned(&x[..1], &x[1..]);
                if let Some(y) = minus(r) {
                    if turned(&x, &y) {
                        out = Some(format!("{}=-{}", text(&x), text(&y)));
                    }
                } else if mutual || x.len() == 1 {
                    out = Some(format!("{}={r}", text(&x)));
                }
            }
            // (3/11)(11/3) = 1 は、分数の積としていつも正しい
            (Some(x), None) if r == "1" && x.len() == 2 && x[0].0 == x[1].1.to_string() && x[1].0 == x[0].1.to_string() => {
                let (p, q) = (x[0].1, x[1].1);
                notes.push(format!("分数の積と読みました。ルジャンドルの記号なら、括弧の右下に L を付けて ({q}/{p})_L ({p}/{q})_L と書いてください"));
                return Some(format!("(({q})/({p}))*(({p})/({q}))=1"));
            }
            _ => {}
        }
    }
    if out.is_some() {
        notes.push(SYMBOL.into());
    }
    out.map(|t| t.trim_start().to_string())
}

/// 初めから循環する連分数 $[\overline{a_1,\dots,a_n}]$（正の整数）の値
fn periodic_fractions(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const HEAD: &str = "@gauss(conj(";
    if !line.contains(HEAD) || sheet.lines.iter().any(|l| l.contains("ℤ/") || l.contains("@gauss(") && l.contains(") /(")) {
        return None;
    }
    let mut out = line.to_string();
    let mut hit = false;
    while let Some(k) = out.find(HEAD) {
        let at = k + HEAD.len();
        let end = at + out[at..].find(')')?;
        if !out[end + 1..].starts_with(')') {
            return None;
        }
        let terms = out[at..end].split(',').map(|t| t.trim().parse::<i128>().ok().filter(|v| *v >= 1)).collect::<Option<Vec<_>>>()?;
        // x = (p x + p')/(q x + q') → q x² + (q' − p) x − p' = 0
        let (mut p, mut q) = ((1i128, 0i128), (0i128, 1i128));
        for a in &terms {
            p = (a.checked_mul(p.0)?.checked_add(p.1)?, p.0);
            q = (a.checked_mul(q.0)?.checked_add(q.1)?, q.0);
        }
        let b = p.0 - q.1;
        let d = b.checked_mul(b)?.checked_add(q.0.checked_mul(p.1)?.checked_mul(4)?)?;
        let new = format!("(({b}+ sqrt({d}))/({}))", 2 * q.0);
        notes.push(format!("[{0};{1}…] と循環する連分数です", terms[0], if terms.len() > 1 { terms[1..].iter().chain(&terms[..1]).map(ToString::to_string).collect::<Vec<_>>().join(",") } else { terms[0].to_string() }));
        out.replace_range(k..end + 2, &new);
        hit = true;
    }
    hit.then_some(out)
}

/// 有限体の個数と、行列の群の個数
fn sizes(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const FIELD: &str = "{vec_F}_";
    if !line.contains(FIELD) || decided(sheet, &["vec_F", "GL", "SL"]) {
        return None;
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    let mut values = Values { params: sheet.params, used: Vec::new() };
    while let Some(k) = ["abs(", "{count}"].iter().filter_map(|w| out[from..].find(w).map(|k| from + k)).min() {
        let counted = out[k..].starts_with("{count}");
        let start = k + if counted { "{count}".len() } else { "abs".len() };
        from = start;
        let gap = out[start..].len() - out[start..].trim_start().len();
        // #𝔽_8（括弧なし）は、行の終わりか関係の前まで
        let (inner, end) = if out[start + gap..].starts_with('(') {
            let Some(e) = matching(&out[start + gap..]) else { break };
            (out[start + gap + 1..start + gap + e].trim().to_string(), start + gap + e + 1)
        } else {
            let e = out[start..].find(['=', '≠', '<', '>', '+', '*', ',']).map_or(out.len(), |e| start + e);
            (out[start..e].trim().to_string(), e)
        };
        let Some(n) = size(&inner, &mut values) else { continue };
        if let Some(q) = inner.split(FIELD).nth(1).filter(|_| inner.contains("L_")) {
            notes.push(format!("𝔽_{} の元の行列で、行を上から 1 つずつ選ぶ選び方を数えました", q.trim_matches(['(', ')'])));
        }
        let new = n.to_string();
        out.replace_range(k..end, &new);
        from = k + new.len();
        hit = true;
    }
    if hit {
        super::depends(&out, values.used);
    }
    hit.then_some(out)
}

/// `GL_2( {vec_F}_7)`・`{SL}_(3)({vec_F}_2)`・`{vec_F}_4`・`{vec_F}_4^(×)` の個数。素数の体そのものは、今までの道（環の行）
fn size(text: &str, values: &mut Values) -> Option<i128> {
    let field = |t: &str, values: &mut Values| -> Option<(i128, bool, bool)> {
        let t = t.trim().strip_prefix("{vec_F}_")?;
        let (t, units) = t.strip_suffix("^(×)").map_or((t, false), |t| (t, true));
        let q = values.of(t).filter(|q| *q >= 2)?;
        let f = factors(q)?;
        (f.len() == 1).then(|| (q, units, f[0].1 == 1))
    };
    if let Some((q, units, prime)) = field(text, values) {
        return (!prime).then_some(q - i128::from(units));
    }
    let (special, rest) = ["GL_", "{GL}_", "SL_", "{SL}_"].iter().find_map(|w| Some((w.contains('S'), text.strip_prefix(w)?)))?;
    let (n, rest) = if rest.starts_with('(') {
        let e = crate::views::set_of_sets::thin(rest)?;
        (values.of(&rest[1..e])?, &rest[e + 1..])
    } else {
        let d = rest.find(|c: char| !c.is_ascii_digit())?;
        (rest[..d].parse().ok()?, &rest[d..])
    };
    let inner = rest.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (q, false, _) = field(inner, values)? else { return None };
    let n = u32::try_from(n).ok().filter(|n| *n >= 1)?;
    let top = q.checked_pow(n)?;
    let all = (0..n).try_fold(1i128, |s, i| s.checked_mul(top - q.checked_pow(i)?))?;
    Some(if special { all / (q - 1) } else { all })
}

/// 円分多項式の係数（低い次数から）: $\Phi_n=\prod_{d\mid n}(x^d-1)^{\mu(n/d)}$
pub(crate) fn cyclotomic(n: usize) -> Option<Vec<i128>> {
    let f = factors(n as i128)?;
    // 平方因子の無い部分だけ計算して、x^{n/r} を入れる
    let r: usize = f.iter().map(|p| p.0 as usize).product();
    let mut top = vec![1i128];
    let mut low = Vec::new();
    for mask in 0..1usize << f.len() {
        let removed: usize = (0..f.len()).filter(|k| mask >> k & 1 == 1).map(|k| f[k].0 as usize).product();
        let d = r / removed;
        if mask.count_ones() % 2 == 0 {
            let mut out = vec![0i128; top.len() + d];
            for (k, c) in top.iter().enumerate() {
                out[k + d] = out[k + d].checked_add(*c)?;
                out[k] = out[k].checked_sub(*c)?;
            }
            top = out;
        } else {
            low.push(d);
        }
    }
    for d in low {
        // 余り無く割り切れる
        let mut q = vec![0i128; top.len() - d];
        for k in (0..q.len()).rev() {
            q[k] = top[k + d];
            top[k] = top[k].checked_add(q[k])?;
        }
        top = q;
    }
    let step = n / r;
    let mut out = vec![0; (top.len() - 1) * step + 1];
    top.iter().enumerate().for_each(|(k, c)| out[k * step] = *c);
    Some(out)
}

/// $\Phi_n(x)$（n は数）を円分多項式の式に。行の全体が 1 つの文字の多項式どうしの等式なら、どの値でも等しいかを聞く文に
fn cyclotomics(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const HEAD: &str = "{Phi}_";
    /// 式に書き並べる次数の目安
    const DEGREE: usize = 400;
    if !line.contains(HEAD) || decided(sheet, &["Phi"]) {
        return None;
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut hit = false;
    let mut letters: Vec<String> = Vec::new();
    while let Some(k) = out[from..].find(HEAD).map(|k| from + k) {
        let at = k + HEAD.len();
        from = at;
        let (index, next) = if out[at..].starts_with('(') {
            let Some(e) = matching(&out[at..]) else { break };
            (out[at + 1..at + e].trim().to_string(), at + e + 1)
        } else {
            let d = out[at..].find(|c: char| !c.is_ascii_digit()).unwrap_or(out.len() - at);
            (out[at..at + d].to_string(), at + d)
        };
        let gap = out[next..].len() - out[next..].trim_start().len();
        let Some(close) = out[next + gap..].starts_with('(').then(|| matching(&out[next + gap..])).flatten() else { continue };
        let Some(n) = index.parse::<usize>().ok().filter(|n| *n >= 1) else { continue };
        let Some(c) = cyclotomic(n).filter(|c| c.len() <= DEGREE) else { continue };
        let arg = out[next + gap + 1..next + gap + close].trim().to_string();
        if arg.chars().count() == 1 && arg.chars().all(char::is_alphabetic) && !letters.contains(&arg) {
            letters.push(arg.clone());
        }
        let mut text = String::new();
        for (d, c) in c.iter().enumerate().rev().filter(|x| *x.1 != 0) {
            let power = match d { 0 => String::new(), 1 => format!("({arg})"), _ => format!("({arg})^({d})") };
            text += if *c < 0 { "-" } else if text.is_empty() { "" } else { "+" };
            text += &match (c.abs(), d) { (1, 1..) => power, (c, _) => format!("{c}{power}") };
        }
        out.replace_range(k..next + gap + close + 1, &format!("({text})"));
        from = k + text.len() + 2;
        notes.push(format!("Φ_{n} は円分多項式（1 の原始 {n} 乗根だけを根に持つ、整数の係数の多項式）"));
        hit = true;
    }
    if !hit {
        return None;
    }
    // Φ₆(x) = x² − x + 1
    if let ([x], [(_, '=')]) = (letters.as_slice(), &outside(&out, |c| matches!(c, '=' | '≠' | '<' | '>' | '∈' | '∣'))[..]) {
        if !sheet.params.contains_key(x) && !out.contains(['⦃', '∀', '∃']) && !out.contains("@forall") && !out.contains("@exists") {
            out = format!("@forall({x}∈ℝ) {out}");
        }
    }
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now = line.to_string();
    let mut hit = false;
    if line.contains("@sumset(") || line.contains("@prodset(") {
        if let Some((t, used)) = crate::rings::root_sums::opened(line, sheet, notes)? {
            super::depends(&t, used);
            now = t;
            hit = true;
        }
    }
    if let Some(t) = orders(&now, sheet, notes)? {
        super::carry(&now, &t);
        now = t;
        hit = true;
    }
    for step in [periodic_fractions, laws, primes, sizes, symbols, cyclotomics, builders] {
        if let Some(t) = step(&now, sheet, notes) {
            if t != now {
                super::carry(&now, &t);
                now = t;
                hit = true;
            }
        }
    }
    Ok(hit.then_some(now))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(line: &str) -> String {
        let params = Params::new();
        read(line, &Sheet::new(&params, &[], &[line.to_string()]), &mut Vec::new()).unwrap().unwrap_or_else(|| line.into())
    }

    #[test]
    fn images_of_periodic_terms_are_listed() {
        assert_eq!(opened("⦃4^(k)%%11∣k∈ℕ⦄"), "⦃1,3,4,5,9⦄");
        assert_eq!(opened("abs( ⦃5^(k)%%34∣k∈ℕ⦄ )"), "abs( ⦃1,3,5,7,9,11,13,15,19,21,23,25,27,29,31,33⦄ )");
        // 2ᵏ mod 12 は 2, 4, 8, 4, 8, …（k = 0 なら 1 も）
        assert_eq!(opened("⦃2^(k)%%12∣k∈ℕ⦄"), "⦃2,4,8⦄");
        assert_eq!(opened("⦃2^(k)%%12∣k∈(ℤ∩[0,∞))⦄"), "⦃1,2,4,8⦄");
        assert_eq!(opened("⦃n^(2)%%8∣n∈ℤ⦄"), "⦃0,1,4⦄");
        // 周期の無い式
        assert_eq!(opened("⦃2^(k)∣k∈ℕ⦄"), "⦃2^(k)∣k∈ℕ⦄");
    }

    #[test]
    fn powers_dividing_a_number_stop_at_the_multiplicity() {
        // v₂(30!) = 15 + 7 + 3 + 1 = 26、v₅(30!) = 7、12 = 2²·3 は min(⌊26/2⌋, 14) = 13
        assert_eq!(opened("max ⦃k∣(k∈ℕ)∧(2^(k)∣30!)⦄"), "max ⦃k∣(k∈ℕ)∧(k<=26)⦄");
        assert_eq!(opened("max ⦃k∣(k∈ℕ)∧(12^(k)∣30!)⦄"), "max ⦃k∣(k∈ℕ)∧(k<=13)⦄");
        assert_eq!(opened("⦃j∣(j∈ℕ)∧(3^(j)∣9^(10)*5)⦄"), "⦃j∣(j∈ℕ)∧(j<=20)⦄");
        assert_eq!(opened("⦃k∣(k∈ℕ)∧(2^(k)∣0)⦄"), "⦃k∣(k∈ℕ)∧(2^(k)∣0)⦄");
    }

    #[test]
    fn primes_are_a_condition() {
        assert_eq!(opened("97∈ {vec_P}"), "isprime (97)=1");
        assert_eq!(opened("n^(2)+1∉ {vec_P}"), "isprime (n^(2)+1)=0");
        assert_eq!(opened("⦃p∣(p∈{vec_P})∧(p<=10)⦄"), "⦃p∣(p∈ℕ)∧( isprime (p)=1)∧(p<=10)⦄");
        assert_eq!(opened("⦃n∣(n∈ℕ)∧(n<=9, n^(2)+3∈ {vec_P})⦄"), "⦃n∣(n∈ℕ)∧(n<=9,  isprime (n^(2)+3)=1)⦄");
        for l in ["@forall(p∈{vec_P}) p>1", "{vec_P}(X<1)", "p∈{vec_P}(V)"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn orders_modulo_a_composite() {
        // 8² = 64 ≡ 29、8⁴ ≡ 841 = 1 (mod 35)
        assert_eq!(opened("{ord}_35(8)"), "4");
        assert_eq!(opened("{ord}_(28)(3)=6"), "6=6");
        let params = Params::new();
        let e = read("{ord}_35(7)", &Sheet::new(&params, &[], &["{ord}_35(7)".to_string()]), &mut Vec::new()).unwrap_err();
        assert!(e.contains("互いに素でない"), "{e}");
        for l in ["{ord}_7(2)"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn symbols_in_sums_and_products() {
        assert_eq!(opened("@sum(a,1,16) (((a)/(17)))"), "@sum(a,1,16) legendreSymbol (a,17)");
        assert_eq!(opened("@sum(x,0,16) (((x^(2)+14)/(17)))=-1"), "@sum(x,0,16) legendreSymbol (x^(2)+14,17)=-1");
        assert_eq!(opened("(((6)/(7)))=(((2)/(7)))(((3)/(7)))"), "legendreSymbol (6,7)= legendreSymbol (2,7)* legendreSymbol (3,7)");
        assert_eq!(opened("(((3)/(7)))(((7)/(3)))=-1"), "legendreSymbol (3,7)* legendreSymbol (7,3)=-1");
        assert_eq!(opened("(((3)/(7)))=-(((7)/(3)))"), "legendreSymbol (3,7)=- legendreSymbol (7,3)");
        // 分数としていつも正しい積は、分数のまま（そう読んだと注に書く）
        assert_eq!(opened("(((3)/(7)))(((7)/(3)))=1"), "((3)/(7))*((7)/(3))=1");
        // 分数の和・途中までの和・分子の積の合わない積・素数でない分母
        for l in ["@sum(k,1,5) (((k)/(7)))", "@sum(k,1,6) (((k)/(7)))^(2)", "@sum(k,1,8) (((k)/(9)))", "(((2)/(3)))(((3)/(5)))=(((2)/(5)))", "(((6)/(7)))=(((2)/(7)))(((5)/(7)))", "((6)/(7))=((2)/(7))((3)/(7))"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn sizes_of_matrix_groups() {
        assert_eq!(opened("abs(GL_2( {vec_F}_7))"), "2016");
        assert_eq!(opened("abs(SL_2( {vec_F}_5))=120"), "120=120");
        // |GL₃(𝔽₂)| = 7·6·4
        assert_eq!(opened("{count} {GL}_3( {vec_F}_2)"), "168");
        assert_eq!(opened("abs( {vec_F}_16^(×))"), "15");
        for l in ["abs( {vec_F}_7)", "abs( {vec_F}_6)", "abs(GL_2(ℝ))", "abs(x)"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn cyclotomic_polynomials() {
        assert_eq!(cyclotomic(1), Some(vec![-1, 1]));
        assert_eq!(cyclotomic(12), Some(vec![1, 0, -1, 0, 1]));
        // Φ₁₀₅ には係数 −2 がある
        let c = cyclotomic(105).unwrap();
        assert_eq!((c.len(), c[7], c.iter().max()), (49, -2, Some(&1)));
        assert_eq!(opened("{Phi}_6(2)"), "((2)^(2)-(2)+1)");
        assert_eq!(opened("{Phi}_4(x)=x^(2)+1"), "@forall(x∈ℝ) ((x)^(2)+1)=x^(2)+1");
    }

    #[test]
    fn purely_periodic_fractions() {
        // x = 1 + 1/x → (1 + √5)/2、x = 1 + 1/(2 + 1/x) → 2x² − 2x − 1 = 0
        assert_eq!(opened("@gauss(conj(1))"), "((1+ sqrt(5))/(2))");
        assert_eq!(opened("@gauss(conj(1,2))"), "((2+ sqrt(12))/(4))");
    }
}
