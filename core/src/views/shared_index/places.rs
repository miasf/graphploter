//! 有理数の大きさを、ふつうの絶対値と、素数ごとの $\lvert x\rvert_p$ で並べる: $\lvert x\rvert_\infty\prod_p\lvert x\rvert_p=1$（$x\ne0$）。
//!
//! 素因数分解で決める（小数の近さからは決めない）。素数 1 つの値と剰余類の木は `views/unbounded/padic.rs`

use super::read::{named, Sheet};
use super::{matching, short};
use crate::exact::num::{factor_int, Int, Rat};
use crate::padic;
use crate::scene::{Label, Layer, Role, Scene, P3};
use crate::views::recursion::limit::shown;
use crate::views::Row;

#[derive(Debug, Clone)]
pub(super) struct Reading {
    x: Rat,
    /// 分子か分母を割り切る素数と、付値
    primes: Vec<(Int, i64)>,
}

pub(super) fn read(inner: &str, sheet: &Sheet) -> Result<Reading, String> {
    let x = constant(inner, sheet)?;
    if x.is_zero() {
        return Err("0 の付値は、どの素数でも +∞（|0|_p = 0）です。積の公式は 0 でない有理数のものなので、0 でない数を書いてください".into());
    }
    let budget = crate::exact::Budget::new(20_000_000);
    let mut primes = Vec::new();
    for n in [x.numerator().clone(), Int::from(x.denominator().clone())] {
        match factor_int(&n, &budget) {
            Ok((f, None)) => primes.extend(f.into_iter().map(|p| p.0)),
            _ => return Err("分子か分母が大きく、時間の中で素因数分解できませんでした".into()),
        }
    }
    primes.sort();
    primes.dedup();
    let primes = primes.into_iter().filter_map(|p| padic::valuation(&x, &p).map(|v| (p, v))).collect();
    Ok(Reading { x, primes })
}

/// 有理数の値（スライダーの小数は、書いた桁のまま。式で書いたスライダーは、その式の値）
fn constant(text: &str, sheet: &Sheet) -> Result<Rat, String> {
    sheet.note_text(text);
    let of = |n: &str| crate::textbook::padic::slider(sheet.params, n);
    let short_way = crate::textbook::padic::parsed(text).and_then(|e| crate::textbook::padic::value(&e, &of).ok().flatten()).and_then(|v| v.number());
    match short_way {
        Some(q) => Ok(q),
        None => sheet.rational(text, "素数ごとの大きさは有理数にだけ決まります。").map_err(|_| format!("{} は有理数に決まりません。|x|_p は、有理数にだけ使えます", named(text))),
    }
}

/// 式の中の $\prod_p\lvert x\rvert_p$（$p$ は素数の全部）を、数か $1/\lvert x\rvert$ に
pub(super) fn product(text: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    const HEAD: &str = "@prodset(p";
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find(HEAD) {
        let open = k + "@prodset".len();
        let Some(end) = matching(&rest[open..]).map(|e| e + open) else { break };
        let body = rest[end + 1..].trim_start();
        // 素数の全部を動く（条件が無いか、「素数」と書いてある）
        let all = rest[open + 2..end].trim_start_matches([';', ' ', ',']);
        let all = matches!(all.trim(), "⊤" | "" | "isprime (p)=1" | "isprime(p)=1" | "p∈ℙ" | "∈ℙ" | "p∈{bb_P}" | "∈{bb_P}");
        let inner = body.strip_prefix("@padicabs(p,").and_then(|b| {
            let end = matching(&body["@padicabs".len()..])? + "@padicabs".len();
            Some((&b[..end - "@padicabs(p,".len()], &body[end + 1..]))
        });
        // 定義のまま書いた p^{-v_p(x)} と、逆数 p^{v_p(x)}
        let mut upside = false;
        let inner = inner.or_else(|| {
            let power = body.strip_prefix("p^")?;
            let close = matching(power).filter(|_| power.starts_with('('))?;
            let v = power[1..close].trim();
            upside = !v.starts_with(['-', '−']);
            let v = v.trim_start_matches(['-', '−']).trim_start().strip_prefix("v_(p)")?.trim_start();
            (v.starts_with('(') && matching(v) == Some(v.len() - 1)).then(|| (&v[1..v.len() - 1], &power[close + 1..]))
        });
        let Some((x, after)) = inner.filter(|_| all) else {
            out += &rest[..end + 1];
            rest = &rest[end + 1..];
            continue;
        };
        out += &rest[..k];
        let free: Vec<String> = crate::generic::Scan::new(x).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| !sheet.params.contains_key(n)).collect();
        out += &if free.is_empty() {
            let q = constant(x, sheet)?;
            if upside && q.is_zero() {
                return Err("v_p(0) は、どの素数でも +∞ なので、∏_p p^{v_p(0)} は決まりません".into());
            }
            notes.push(if q.is_zero() { "|0|_p = 0 なので、すべての素数を動く積も 0（積の公式は 0 でない数のもの）".into() } else { format!("∏_p はすべての素数を動く積。{} の分子・分母を割り切らない素数では |x|_p = 1 なので、有限個の積になります", shown(&q)) });
            let size = if q.is_zero() { q } else { let q = Rat::ONE / q; if q < Rat::ZERO { -q } else { q } };
            let size = if upside { Rat::ONE / size } else { size };
            format!("(({})/({}))", size.numerator(), size.denominator())
        } else {
            // 文字のまま: 0 でない有理数を動くと書いてあるときだけ
            let domain = |n: &String| ["ℚ∖⦃0⦄", "ℤ∖⦃0⦄", "ℕ", "ℚ_(>0)", "ℚ^(×)", "ℚ^(*)"].iter().any(|d| text.contains(&format!("@forall({n}∈{d})")));
            if !free.iter().all(domain) || free.len() != 1 || x.trim() != free[0] {
                return Err(format!("∏_p |{}|_p の {} は、値の決まった有理数か、∀x∈ℚ∖{{0}} のように 0 でない有理数を動く文字にしてください（|0|_p = 0 なので、0 では積が 0 になります）", named(x), free.join(", ")));
            }
            notes.push("0 でない有理数では、すべての素数を動く積 ∏_p |x|_p は 1/|x|（素因数分解から。標準の事実）".into());
            if upside { format!("abs({x})") } else { format!("((1)/(abs({x})))") }
        };
        rest = after;
    }
    if out.is_empty() {
        return Ok(text.into());
    }
    // 残りの |x|_∞ は、ふつうの絶対値
    let joined = out + rest;
    super::replaced(&joined, &["@padicabs"], &mut |inner| Ok(inner.strip_prefix("∞,").map(|x| format!("abs({x})"))))
}

/// $p^{v}$ の文
fn power(p: &Int, v: i64) -> String {
    match v {
        0 => "1".into(),
        1 => p.to_string(),
        v if v < 0 => format!("{p}^(−{})", -v),
        v => format!("{p}^{v}"),
    }
}

pub(super) fn draw(row: &Row, r: &Reading) -> Scene {
    let x = shown(&r.x);
    let mut s = Scene::new(format!("{x} の大きさ: |x|_∞ と、素数 {} 個の |x|_p をすべて掛けると 1", r.primes.len()));
    let size = if r.x < Rat::ZERO { -r.x.clone() } else { r.x.clone() };
    let mut all = vec![format!("|x|_∞ = {}", shown(&size))];
    all.extend(r.primes.iter().map(|(p, v)| format!("|x|_{p} = {}{}（v_{p} = {}）", shown(&padic::norm(&r.x, p)), if v.abs() > 1 { format!(" = {}", power(p, -v)) } else { String::new() }, v.to_string().replace('-', "−"))));
    s.note(all.join("・"));
    s.note("ほかの素数 p では、分子も分母も p で割れないので |x|_p = 1");
    s.note("棒の高さは log₂|x|_v。上（1 より大きい）と下（1 より小さい）が、ちょうど打ち消し合います。ふつうの大きさと p 進の大きさは別の基準の量で、2 で何回も割れる整数は、大きくても 2 進では 0 に近い");
    if !row.draw {
        return s;
    }
    let two = |q: &Rat| q.to_f64().value().abs().log2();
    let mut bars: Vec<(String, f64)> = vec![("∞".into(), two(&r.x))];
    bars.extend(r.primes.iter().map(|(p, v)| (p.to_string(), -(*v as f64) * p.to_f64().value().log2())));
    let at = |x: f64, y: f64| -> P3 { row.place(&[x, y]) };
    for (k, (name, h)) in bars.iter().enumerate() {
        if !h.is_finite() {
            continue;
        }
        let (a, b) = (k as f64 + 0.15, k as f64 + 0.85);
        let tone = if k == 0 { 0 } else { ((k - 1) % 7) as u8 + 1 };
        let tri = [at(a, 0.0), at(b, 0.0), at(b, *h), at(a, 0.0), at(b, *h), at(a, *h)];
        let title = if k == 0 { "ふつうの絶対値".to_string() } else { format!("{name} 進") };
        s.fill(Layer::new(Role::Main, &tri).tone(tone).named(&title));
        s.line(Layer::new(Role::Main, &[at(a, 0.0), at(a, *h), at(b, *h), at(b, 0.0)]).tone(tone).named(&title));
        let step = 4.0 * super::gap(row);
        s.labels.push(Label { at: at(k as f64 + 0.5, h + if *h < 0.0 { -step } else { step }), text: format!("{name}: {}", short((h * 1e3).round() / 1e3).replace('-', "−")), role: Role::Main });
    }
    s.line(Layer::new(Role::Aux, &[at(0.0, 0.0), at(bars.len() as f64, 0.0)]));
    s
}
