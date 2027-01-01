//! 母数が文字の分布の確率 $X\sim\mathrm{Po}(\lambda)$ の下の $P(X=k)=\frac{\lambda^k}{k!}e^{-\lambda}$・$X\sim\mathrm{Exp}(\lambda)$ の下の $P(X>t)=e^{-\lambda t}$。
//!
//! 確率を分布の式に書き直し、母数と値の動く範囲の ∀ を付けた文にして、文の判定（[`crate::judge`]）に渡す

use crate::generic::Scan;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{matching, name_of, outside, split};

const HEAD: &str = "@prob(@cases(1,";
/// 確率関数・密度・分布関数 $p_X(k)$・$f_X(x)$・$F_X(x)$
const NAMED: [(&str, char); 3] = [("p_(", 'p'), ("f_(", 'f'), ("F_(", 'F')];

struct Law {
    name: &'static str,
    args: Vec<String>,
}

/// 確率変数と値の比べ `X>t`・`t<X`（返すのは向き `=`・`<`・`>` と、値の文）
fn compared(cond: &str, x: &str) -> Option<(char, String)> {
    let signs = outside(cond, |c| "=<>≤≥≠".contains(c));
    let (at, c) = *signs.first()?;
    let end = match (c, signs.len()) {
        (_, 1) => at + c.len_utf8(),
        ('<' | '>', 2) if signs[1] == (at + 1, '=') => at + 2,
        _ => return None,
    };
    let (l, r) = (cond[..at].trim(), cond[end..].trim());
    let way = match c {
        '≤' => '<',
        '≥' => '>',
        '≠' => return None,
        c => c,
    };
    if name_of(l).as_deref() == Some(x) {
        return Some((way, r.to_string()));
    }
    let turned = match way {
        '<' => '>',
        '>' => '<',
        c => c,
    };
    (name_of(r).as_deref() == Some(x)).then(|| (turned, l.to_string()))
}

impl Law {
    /// $P(X=k)$・$P(X<t)$・$P(X>t)$ の式（連続な分布では、端を含むかで変わらない）
    fn chance(&self, way: char, strict: bool, v: &str) -> Option<String> {
        let a = &self.args[0];
        let b = self.args.get(1).map_or("", String::as_str);
        // 連続な分布の $P(X\le v)$
        let below = match self.name {
            "Exp" => Some(format!("(1-e^(-({a})*({v})))")),
            "U" => Some(format!("((({v})-({a}))/(({b})-({a})))")),
            "N" if v.replace(' ', "") == a.replace(' ', "") => Some("((1)/(2))".to_string()),
            "N" => Some(format!("(((1)/(2))*(1+erf((({v})-({a}))/(sqrt(2*({b}))))))")),
            _ => None,
        };
        Some(match (way, below) {
            ('=', Some(_)) => "0".to_string(),
            ('<', Some(f)) => f,
            ('>', Some(_)) if self.name == "Exp" => format!("(e^(-({a})*({v})))"),
            ('>', Some(f)) => format!("(1-{f})"),
            ('=', None) => match self.name {
                "Poisson" => format!("((({a})^({v})*e^(-({a})))/(({v})!))"),
                "Bin" => format!("( nCr({a},{v})*({b})^({v})*(1-({b}))^(({a})-({v})))"),
                "Geom" => format!("((1-({a}))^(({v})-1)*({a}))"),
                _ => return None,
            },
            // 幾何分布の P(X>k)=(1−p)^k・P(X≥k)=(1−p)^{k−1}
            (c, None) if self.name == "Geom" => {
                let over = if (c == '>') == strict { format!("((1-({a}))^({v}))") } else { format!("((1-({a}))^(({v})-1))") };
                if c == '>' { over } else { format!("(1-{over})") }
            }
            _ => return None,
        })
    }

    /// 密度・確率関数・分布関数の式
    fn named(&self, kind: char, v: &str) -> Option<String> {
        let a = &self.args[0];
        let b = self.args.get(1).map_or("", String::as_str);
        match (kind, self.name) {
            ('F', _) => self.chance('<', false, v),
            ('f', "Exp") => Some(format!("(({a})*e^(-({a})*({v})))")),
            ('f', "U") => Some(format!("((1)/(({b})-({a})))")),
            ('f', "N") => Some(format!("(((1)/(sqrt(2 pi ({b}))))*e^(-((({v})-({a}))^(2))/(2*({b}))))")),
            (_, "Poisson" | "Bin" | "Geom") => self.chance('=', false, v),
            _ => None,
        }
    }

    /// 母数と、比べる値の文字の範囲
    fn ranges(&self, values: &[String]) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let mut put = |text: &str, set: String| {
            if let Some(n) = name_of(text) {
                if !out.iter().any(|o| o.0 == n) {
                    out.push((n, set));
                }
            }
        };
        let a = self.args[0].trim();
        let b = self.args.get(1).map_or("", |b| b.trim());
        match self.name {
            "Exp" | "Poisson" => put(a, "(0,∞)".into()),
            "Geom" => put(a, "(0,1)".into()),
            "Bin" => {
                put(a, "ℕ".into());
                put(b, "(0,1)".into());
            }
            "U" => {
                put(a, "ℝ".into());
                put(b, format!("({a},∞)"));
            }
            _ => {
                put(a, "ℝ".into());
                // 分散 σ² の σ
                put(b.strip_suffix("^(2)").unwrap_or(b), "(0,∞)".into());
            }
        }
        for v in values {
            put(v, match self.name {
                "Exp" => "(0,∞)".into(),
                "U" => format!("[{a},{b}]"),
                "Poisson" => "ℤ∩[0,∞)".into(),
                "Bin" => format!("ℤ∩[0,{a}]"),
                "Geom" => "ℕ".into(),
                _ => "ℝ".into(),
            });
        }
        out
    }
}

/// 書き直した文・注・確率変数の名前
pub(super) fn read(line: &str, sheet: &Sheet) -> Option<(String, String, String)> {
    if !line.contains(HEAD) && !NAMED.iter().any(|h| line.contains(h.0)) || outside(line, |c| "=<>≤≥".contains(c)).is_empty() || line.contains(['⇒', '⇔', '∧', '∨']) {
        return None;
    }
    let laws: Vec<(String, Law)> = sheet
        .others
        .iter()
        .filter_map(|l| l.split_once('∼'))
        .filter_map(|(l, r)| crate::views::random_law(r).map(|law| (l, law)))
        .flat_map(|(l, (name, args))| split(l, |c| c == ',').into_iter().filter_map(name_of).map(|n| (n, Law { name, args: args.clone() })).collect::<Vec<_>>())
        .collect();
    let (mut out, mut rest) = (String::new(), line);
    let mut used: Option<&Law> = None;
    let mut values = Vec::new();
    let mut whose = "";
    while let Some(at) = rest.find(HEAD) {
        out += &rest[..at];
        let body = &rest[at + "@prob".len()..];
        let end = crate::views::set_of_sets::thin(body)?;
        let inside = body[1..end].trim();
        // 記憶の無い性質 $P(X>s+t\mid X>s)=P(X>t)$
        if let [one, given] = split(inside, |c| c == ',').as_slice() {
            let read = |t: &str| t.trim().strip_prefix("@cases(1,").and_then(|t| t.strip_suffix(";0)")).map(String::from);
            let (one, given) = (read(one)?, read(given)?);
            let (x, law) = laws.iter().find(|(n, _)| compared(&one, n).is_some())?;
            let (('>', far), ('>', near)) = (compared(&one, x)?, compared(&given, x)?) else { return None };
            let steps: Vec<String> = split(&far, |c| c == '+').into_iter().map(|t| t.trim().to_string()).collect();
            // 前の条件を含むと分かるときだけ（どの文字も 0 以上）
            if !whose.is_empty() && whose != x || !matches!(law.name, "Exp" | "Geom") || !steps.contains(&near.trim().to_string()) || steps.len() < 2 || steps.iter().any(|t| name_of(t).is_none()) {
                return None;
            }
            whose = x;
            let strict = |c: &str| !c.contains("<=") && !c.contains(">=") && !c.contains(['≤', '≥']);
            out += &format!(" (({})/({})) ", law.chance('>', strict(&one), &far)?, law.chance('>', strict(&given), &near)?);
            used = Some(law);
            values.extend(steps);
            rest = &body[end + 1..];
            continue;
        }
        let cond = body[1..end].trim().strip_prefix("@cases(1,")?.strip_suffix(";0)")?;
        let (x, law) = laws.iter().find(|(n, _)| compared(cond, n).is_some())?;
        // 1 つの確率変数だけ
        if !whose.is_empty() && whose != x {
            return None;
        }
        whose = x;
        let (way, v) = compared(cond, x)?;
        out += &format!(" {} ", law.chance(way, !cond.contains("<=") && !cond.contains(">=") && !cond.contains(['≤', '≥']), &v)?);
        used = Some(law);
        values.push(v);
        rest = &body[end + 1..];
    }
    out += rest;
    for (head, kind) in NAMED {
        while let Some(at) = out.find(head) {
            let body = &out[at + head.len() - 1..];
            let end = crate::views::set_of_sets::thin(body)?;
            let args = body[end + 1..].trim_start();
            let close = args.starts_with('(').then(|| matching(args)).flatten()?;
            let (x, law) = laws.iter().find(|(n, _)| name_of(&body[1..end]).as_deref() == Some(n.as_str()))?;
            if !whose.is_empty() && whose != x {
                return None;
            }
            whose = x;
            let v = args[1..close].trim().to_string();
            let new = format!("{} {} {}", &out[..at], law.named(kind, &v)?, &args[close + 1..]);
            used = Some(law);
            values.push(v);
            out = new;
        }
    }
    let law = used?;
    let open = |t: &str| Scan::new(t).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| !sheet.params.contains_key(n)).collect::<Vec<_>>();
    // どの文字にも値があれば、値の道で。座標の文字は図になる
    let letters: Vec<String> = law.args.iter().chain(&values).flat_map(|t| open(t)).collect();
    // 和や積分で動く文字 $\sum_aa\,P(A=a)$ は、値の道で
    let moving = |n: &String| {
        let w = crate::generic::body::written(n);
        ["@sum(", "@sumset(", "@prod(", "@prodset(", "@int(", "@lim("].iter().any(|h| {
            line.match_indices(h).any(|(at, _)| line[at + h.len()..].split([';', '∈']).next().is_some_and(|t| t.split([',', '(', ')']).any(|t| t.trim() == w)))
        })
    };
    let tied: Vec<String> = law.ranges(&values).into_iter().map(|r| r.0).collect();
    if letters.is_empty() || letters.iter().any(moving) || open(&out).iter().any(|n| crate::equation::coord_index(n).is_some() && !tied.contains(n) || n.starts_with(|c: char| c.is_ascii_uppercase())) {
        return None;
    }
    // 分布の式は、値の動く範囲の中でだけ正しい。行に書いた ∀x∈ℝ がそれより広ければ、値の道で（F_X(x) は x < 0 で 0）
    let wanted = law.ranges(&values);
    let inside = |n: &String| {
        let w = crate::generic::body::written(n);
        let Some(at) = line.find(&format!("@forall({w}")) else { return true };
        let body = &line[at + "@forall".len()..];
        let Some(head) = matching(body).map(|end| &body[1..end]) else { return false };
        let range = head.split_once('∈').map_or("ℝ".to_string(), |r| r.1.replace(' ', ""));
        wanted.iter().find(|r| r.0 == *n).is_some_and(|(_, set)| {
            let set = set.replace(' ', "");
            range == set || set == "ℝ" || set == "(0,∞)" && (range == "ℕ" || range == "[0,∞)" && !law.args.iter().any(|a| name_of(a).as_ref() == Some(n))) || set == "ℤ∩[0,∞)" && range == "ℕ"
        })
    };
    if line.contains("@exists(") || line.contains("@unique(") || letters.iter().any(|n| !inside(n)) {
        return None;
    }
    let all = open(&out);
    let heads: String = wanted.iter().filter(|(n, _)| all.contains(n) && !sheet.params.contains_key(n) && !line.contains(&format!("@forall({}", crate::generic::body::written(n)))).map(|(n, s)| format!("@forall({}∈{s}) ", crate::generic::body::written(n))).collect();
    let title = super::laws::title(law.name);
    Some((format!("{heads}{}", out.trim()), format!("{title}の確率の式を入れて比べました"), whose.to_string()))
}
