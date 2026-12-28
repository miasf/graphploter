//! 番号の付いた名前の、文の上の下ごしらえ: $e_1$・$e_{i+j}$・$C^k_{ij}$・$\delta_{ijk}$ を、計算エンジンの解析器が読める 1 つの形にそろえる。
//!
//! | 書いた文 | そろえた文 |
//! |---|---|
//! | `e_1`・`e_(i)`・`e_(mod(i+j,3))` | `{pze}_(1)`・`{pze}_(i)`・`{pze}_(mod(i+j,3))` |
//! | `C_11^(2)`・`C_(ij)^(k)` | `{pzC}_(1,1,2)`・`{pzC}_(i,j,k)` |
//! | `@cdiff(ijk)`・`@cdiff(i+j,k)` | `{pzdelta}_(i,j,k)`・`{pzdelta}_(i+j,k)` |
//!
//! 番号の文字は、その行の中だけの名前 `{pzi…}` に替える（[`sealed`]。虚数単位 $i$・スライダー $k$ と紛れず、行の外に漏れない）

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::entries::letter;

/// そろえた名前の頭
const HEAD: &str = "pz";
/// 番号の文字の、行の中だけの名前の頭
const OWN: &str = "pzi";
pub(super) const DELTA: &str = "pzdelta";
/// 並べ替えの符号 $\varepsilon_{ijk}$
pub(super) const SIGN: &str = "pzsign";

/// そろえた名前
pub(super) fn head(name: &str) -> String {
    format!("{HEAD}{name}")
}

pub(super) fn own(v: &str) -> String {
    format!("{OWN}{v}")
}

pub(super) fn is_own(v: &str) -> bool {
    v.starts_with(OWN)
}

/// 番号に使える文字か。座標の文字は、偏微分の添字と読む
pub(super) fn is_index(v: &str) -> bool {
    (v.chars().count() == 1 && v.chars().all(char::is_alphabetic) || crate::parser::is_greek_letter(v)) && !matches!(v, "x" | "y" | "z" | "t")
}

/// 名前 1 つと、その番号
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Ref {
    pub name: String,
    pub lower: Vec<String>,
    /// 右上の番号 $C^k_{ij}$ の k
    pub upper: Option<String>,
    /// 文の中の範囲（字の番号）
    pub from: usize,
    pub to: usize,
}

/// 開き括弧 `at` に合う閉じ括弧
fn close(c: &[char], at: usize) -> Option<usize> {
    let mut depth = 0i32;
    (at..c.len()).find(|&k| {
        depth += i32::from(matches!(c[k], '(' | '[' | '⦃' | '⟦')) - i32::from(matches!(c[k], ')' | ']' | '⦄' | '⟧'));
        depth == 0
    })
}

/// 添字の括弧の中を、番号の並びに（`ij`・`1i`・`i,j`・`{alpha}{beta}`）。式 `i+j` は 1 つの番号
pub(super) fn split_indices(inner: &str) -> Option<Vec<String>> {
    let parts = crate::views::set_of_sets::split(inner, |c| c == ',');
    if parts.len() > 1 {
        return parts.into_iter().map(|p| Some(p.trim().to_string()).filter(|p| !p.is_empty())).collect();
    }
    let c: Vec<char> = inner.trim().chars().collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k < c.len() {
        match c[k] {
            ' ' => k += 1,
            '{' => {
                let e = (k..c.len()).find(|&j| c[j] == '}')?;
                out.push(c[k..=e].iter().collect());
                k = e + 1;
            }
            x if x.is_alphanumeric() => {
                out.push(x.to_string());
                k += 1;
            }
            // 演算の入った番号は、全体で 1 つ
            _ => return Some(vec![inner.trim().to_string()]),
        }
    }
    // `mod(…)`・`min(…)` は上の `(` で 1 つになる
    (!out.is_empty()).then_some(out)
}

/// 文の中の、番号の付いた名前の全部。`{…}` の名前は、ギリシャ文字と太字だけ
pub(super) fn refs(text: &str) -> Vec<Ref> {
    let c: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k < c.len() {
        let from = k;
        let name = if c[k] == '@' {
            // 命令の名前は飛ばす。δ だけは番号の名前
            let e = (k + 1..c.len()).find(|&j| !c[j].is_ascii_alphanumeric()).unwrap_or(c.len());
            let word: String = c[k + 1..e].iter().collect();
            let mut at = e;
            while c.get(at) == Some(&' ') {
                at += 1;
            }
            if word == "cdiff" && c.get(at) == Some(&'(') {
                if let Some(end) = close(&c, at) {
                    let inner: String = c[at + 1..end].iter().collect();
                    if let Some(lower) = split_indices(&inner).filter(|l| l.len() > 1) {
                        out.push(Ref { name: "delta".into(), lower, upper: None, from, to: end + 1 });
                        k = end + 1;
                        continue;
                    }
                }
            }
            k = e;
            continue;
        } else if c[k] == '{' {
            let Some(e) = (k..c.len()).find(|&j| c[j] == '}') else { break };
            k = e + 1;
            c[from + 1..e].iter().collect::<String>()
        } else if c[k].is_alphabetic() {
            let e = (k..c.len()).find(|&j| !c[j].is_alphabetic()).unwrap_or(c.len());
            // 続いた文字は 1 字ずつの積なので、番号が付くのは終わりの 1 字
            k = e;
            c[e - 1].to_string()
        } else {
            k += 1;
            continue;
        };
        let start = if c[from] == '{' { from } else { k - 1 };
        let mut at = k;
        while c.get(at) == Some(&' ') {
            at += 1;
        }
        if c.get(at) != Some(&'_') {
            continue;
        }
        let (lower, mut to) = if c.get(at + 1) == Some(&'(') {
            let Some(end) = close(&c, at + 1) else { break };
            let inner: String = c[at + 2..end].iter().collect();
            let Some(l) = split_indices(&inner) else { continue };
            (l, end + 1)
        } else {
            let e = (at + 1..c.len()).find(|&j| !c[j].is_ascii_digit()).unwrap_or(c.len());
            if e == at + 1 {
                continue;
            }
            (vec![c[at + 1..e].iter().collect::<String>()], e)
        };
        let mut upper = None;
        if c.get(to) == Some(&'^') && c.get(to + 1) == Some(&'(') {
            if let Some(end) = close(&c, to + 1) {
                upper = Some(c[to + 2..end].iter().collect::<String>().trim().to_string());
                to = end + 1;
            }
        }
        k = to;
        out.push(Ref { name: name.strip_prefix("vec_").unwrap_or(&name).to_string(), lower, upper, from: start, to });
    }
    out
}

impl Ref {
    /// 下 2 つ・上 1 つの係数 $C^k_{ij}$ の番号の並び（`C_11^(2)` の 11 は、1 桁ずつ）
    pub fn triple(&self) -> Option<[String; 3]> {
        let upper = self.upper.clone()?;
        let lower: Vec<String> = match self.lower.as_slice() {
            [one] if one.len() == 2 && one.bytes().all(|b| b.is_ascii_digit()) => one.chars().map(String::from).collect(),
            l => l.to_vec(),
        };
        let [i, j] = lower.try_into().ok()?;
        Some([i, j, upper])
    }

    /// 番号が 1 つの $e_i$ の番号。`e_(12)` は 12 番。書いた 2 乗 `e_1^(2)` は [`Ref::upper`] に残る
    pub fn single(&self) -> Option<String> {
        match self.lower.as_slice() {
            [one] => Some(one.clone()),
            // `e_(10)` のように、括弧の中の数字だけの並びは 1 つの数
            l if l.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit())) => Some(l.concat()),
            _ => None,
        }
    }
}

/// 名前を全部そろえた文。`basis` は基底の文字、`tables` は係数の名前
pub(super) fn normal(text: &str, basis: &str, tables: &[String]) -> Result<String, String> {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    for r in refs(text) {
        let done = if r.name == "delta" {
            Some(format!("{{{DELTA}}}_({})", r.lower.join(",")))
        } else if matches!(r.name.as_str(), "varepsilon" | "epsilon") && r.lower.len() > 1 && r.upper.is_none() && basis != r.name {
            Some(format!("{{{SIGN}}}_({})", r.lower.join(",")))
        } else if r.name == basis {
            // 行列の単位 $E_{ij}$ は番号が 2 つ
            let i = match r.lower.as_slice() {
                [one] if basis == "E" && one.len() == 2 && one.bytes().all(|b| b.is_ascii_digit()) => format!("{},{}", &one[..1], &one[1..]),
                l if basis == "E" && l.len() == 2 => l.join(","),
                _ => r.single().ok_or_else(|| format!("{basis} の番号は 1 つです（{} 個あります）", r.lower.len()))?,
            };
            let power = r.upper.as_ref().map_or(String::new(), |p| format!("^({p})"));
            Some(format!("{{{}}}_({i}){power}", head("basis")))
        } else if tables.contains(&r.name) {
            let [i, j, k] = r.triple().ok_or_else(|| format!("{0} の番号は {0}^{{k}}_{{ij}} の形で、下に 2 つ、上に 1 つ書いてください", r.name))?;
            Some(format!("{{{}}}_({i},{j},{k})", head(&r.name)))
        } else {
            None
        };
        if let Some(t) = done {
            out.extend(&c[at..r.from]);
            out += &t;
            at = r.to;
        }
    }
    out.extend(&c[at..]);
    Ok(out)
}

/// 文の中の番号の文字: そろえた名前の番号と、Σ の動かす文字。番号の式 $e_{(i+j)\bmod n}$ の中では、スライダー（`slider`）の n は番号でない
pub(super) fn index_letters(normal: &str, slider: &dyn Fn(&str) -> bool) -> Vec<String> {
    let Some(s) = Scan::new(normal) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    let mut add = |v: Option<String>| {
        if let Some(v) = v.filter(|v| is_index(v) && !out.contains(v)) {
            out.push(v);
        }
    };
    for k in 0..s.len_tokens() {
        let open = match s.tok(k) {
            Some(Tok::Var(v)) if v.starts_with(HEAD) && s.tok(k + 1) == Some(&Tok::Sub) => k + 2,
            Some(Tok::Op(o)) if matches!(o.as_str(), "sum" | "prod" | "sumset" | "prodset") => k + 1,
            _ => continue,
        };
        let Some(end) = s.close(open) else { continue };
        let sum = matches!(s.tok(k), Some(Tok::Op(_)));
        for j in open + 1..end {
            // Σ の番号は、初めの引数だけ（`(j,k); ⊤`・`k,1,3`）
            if sum && s.around(j).len() == s.around(open).len() + 1 && matches!(s.tok(j), Some(Tok::Comma | Tok::Semi)) {
                break;
            }
            let edge = |t: Option<&Tok>| matches!(t, Some(Tok::LParen | Tok::RParen | Tok::Comma));
            let alone = edge(s.tok(j - 1)) && edge(s.tok(j + 1)) && s.around(j).len() == s.around(open).len() + 1;
            add(letter(s.tok(j)).filter(|v| sum || alone || !slider(v)));
        }
    }
    out
}

/// 番号の文字を、行の中だけの名前に
pub(super) fn sealed(text: &str, letters: &[String]) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let Some(v) = letter(s.tok(k)).filter(|v| letters.contains(v)) else { continue };
        out += &s.chars(at, s.start(k));
        out += &format!("{{{}}}", own(&v));
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 説明の文の中の、行の中だけの名前を、もとの文字に
pub(super) fn restored(text: &str) -> String {
    text.replace(OWN, "").replace(&head("basis"), "e").replace(HEAD, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_put_in_one_form() {
        let t = |s: &str| normal(s, "e", &["C".into()]).unwrap();
        assert_eq!(t("e_(i)e_(j)= @sumset(k; ⊤) C_(ij)^(k)e_(k)"), "{pzbasis}_(i){pzbasis}_(j)= @sumset(k; ⊤) {pzC}_(i,j,k){pzbasis}_(k)");
        assert_eq!(t("C_11^(2)+2e_12"), "{pzC}_(1,1,2)+2{pzbasis}_(12)");
        assert_eq!(t("e_(i+j)+ @cdiff(ijk) "), "{pzbasis}_(i+j)+ {pzdelta}_(i,j,k) ");
        assert_eq!(t("e_(mod(i+j,3))"), "{pzbasis}_(mod(i+j,3))");
        assert_eq!(t("e_1^(2)=ae_2"), "{pzbasis}_(1)^(2)=a{pzbasis}_(2)");
        // 番号の無い名前・ほかの命令は、そのまま
        assert_eq!(t("e^(x)+ @cases(1,x>0; 0)"), "e^(x)+ @cases(1,x>0; 0)");
    }

    #[test]
    fn letters_stay_inside_the_row() {
        let t = normal("@sumset(l; ⊤) C_(ij)^(l)C_(lk)^(m)", "e", &["C".into()]).unwrap();
        assert_eq!(index_letters(&t, &|_| false), ["l", "i", "j", "k", "m"]);
        let t = normal("e_(mod(i+j,n))e_(n)", "e", &[]).unwrap();
        assert_eq!(index_letters(&t, &|v| v == "n"), ["i", "j", "n"]);
        assert_eq!(index_letters("{pzbasis}_(mod(i+j,n))", &|v| v == "n"), ["i", "j"]);
        assert_eq!(sealed("{pzbasis}_(i)+i", &["i".into()]).unwrap(), "{pzbasis}_({pzii})+{pzii}");
    }
}
