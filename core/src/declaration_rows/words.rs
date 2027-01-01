//! 宣言の行に出す文: 何を決めた行と読んだか。
//!
//! 読むのは、主語が名前（か、名前の組 $(X,d)$・写像 $f:X\to Y$）で、述語が数学の種類の言葉で終わる行だけ。
//! $f(A)$ を描くのに $f$ の式が無い、といった本当に足りないものは、その行（$f(A)$）が言う。宣言の行では、図にするのに要る行を注で添える

use super::{arrow, name_of, said, tight, Page, Told};

/// 宣言の行のしるし。画面（premiseWords.ts）は、下の行が使っていれば「下の行の条件に使っています」を足す
pub(crate) const ROLE: &str = "（種類を決める行）";

/// 中身を決めた名前に添える注の終わり
pub(crate) const UNCHECKED: &str = "がこの性質をもつかは、確かめていません";

/// 種類の言葉の終わり
const NOUNS: &[&str] = &[
    "群", "環", "体", "整域", "加群", "イデアル", "集合", "領域", "区間", "曲線", "曲面", "円", "円周", "球面", "単位円", "写像", "関数", "函数", "汎関数", "作用素", "変換", "準同型", "同型", "全単射", "単射", "全射", "連続", "線型", "線形", "双線形", "双線型", "数列", "点列", "関数列", "コーシー列", "収束列", "級数", "微分形式", "次形式",
    "確率変数", "事象", "測度", "距離", "位相", "ノルム", "内積", "空間", "多様体", "グラフ", "木", "行列", "ベクトル", "定数", "級", "可微分", "微分可能", "可積分", "可測", "有界", "有限次元", "コンパクト", "連結", "正則", "独立", "基底", "部分群", "実数", "複素数", "有理数", "整数", "自然数", "素数", "開集合", "閉集合",
];

/// 種類の言葉の前に付く言葉
const MODIFIERS: &[&str] = &[
    "有界", "連結", "弧状連結", "単連結", "開", "閉", "有限次元", "無限次元", "次元", "実", "複素", "有限", "無限", "可算", "アーベル", "可換", "非可換", "巡回", "単純", "滑らか", "なめらか", "連続", "一様連続", "可微分", "微分可能", "正則", "可逆", "コンパクト", "局所コンパクト", "完備", "可測", "可積分", "対称", "反対称", "交代", "直交", "正定値",
    "半正定値", "上三角", "下三角", "三角", "対角", "ユニタリ", "エルミート", "単位", "零", "正方", "置換", "単調", "単調増加", "単調減少", "収束する", "収束", "発散する", "正規", "部分", "線型", "線形", "双線型", "双線形", "準同型", "同型", "同相", "リーマン", "ハウスドルフ", "距離", "位相", "確率", "測度", "ヒルベルト", "バナッハ", "ノルム", "内積", "ベクトル", "調和",
    "凸", "凹", "偶", "奇", "周期", "平面", "空間", "平面の", "空間の", "正の向きの", "負の向きの", "正の", "負の", "単純閉", "空でない", "独立", "互いに素", "連立", "可分", "非負", "定値", "冪零", "べき零", "冪等", "べき等", "素", "極大", "主", "抽象", "商", "双対", "級", "次", "上", "木", "多項式", "有理", "無向", "有向", "完全", "二部", "正規直交", "標準", "体", "環", "群", "の", "な", "で", "、", "から", "への",
];

/// 名前と数だけの部分 `K`・`n`・`C^(1)`・`ℝ^(n)`
fn symbols(c: char) -> bool {
    c.is_ascii_alphanumeric() || "ℝℂℤℕℚ^(){}_∞[],-×+∈".contains(c)
}

/// 種類の言葉の前の部分が、知っている言葉と記号だけでできているか
fn modified(t: &str) -> bool {
    let t = t.trim_start_matches(symbols);
    t.is_empty() || MODIFIERS.iter().any(|m| t.strip_prefix(m).is_some_and(modified))
}

/// 計算エンジンの文を、画面の文字に: `{cal_F}` → `F`・`C^(1)` → `C¹`・`[-∞,∞]` → `ℝ`
pub(crate) fn pretty(t: &str) -> String {
    let t = tight(t).replace("[-∞,∞]", "ℝ").replace("ℝ×ℝ×ℝ", "ℝ³").replace("ℝ×ℝ", "ℝ²").replace(">=", "≥").replace("<=", "≤");
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let end = |from: usize, close: char| (from..c.len()).find(|&j| c[j] == close);
        match c[k] {
            '{' => {
                let Some(e) = end(k, '}') else { return t };
                let name: String = c[k + 1..e].iter().collect();
                let name = ["cal_", "bb_", "vec_", "bf_", "frak_"].iter().find_map(|h| name.strip_prefix(h)).map_or(name.clone(), String::from);
                out.push_str(&match name.as_str() {
                    "Omega" => "Ω".to_string(),
                    "Gamma" => "Γ".to_string(),
                    "Sigma" => "Σ".to_string(),
                    _ => crate::expand::screen_name(&name),
                });
                k = e + 1;
            }
            '^' if c.get(k + 1) == Some(&'(') => {
                let Some(e) = end(k, ')') else { return t };
                let inner = &c[k + 2..e];
                let high = |x: char| match x {
                    '0' => Some('⁰'), '1' => Some('¹'), '2' => Some('²'), '3' => Some('³'), '4'..='9' => char::from_u32('⁴' as u32 + x as u32 - '4' as u32), 'n' => Some('ⁿ'), 'm' => Some('ᵐ'), 'k' => Some('ᵏ'), 'p' => Some('ᵖ'),
                    _ => None,
                };
                match inner.iter().map(|x| high(*x)).collect::<Option<String>>() {
                    Some(s) => out.push_str(&s),
                    None => out.push_str(&format!("^{}", inner.iter().collect::<String>())),
                }
                k = e + 1;
            }
            '_' if c.get(k + 1) == Some(&'(') => {
                let Some(e) = end(k, ')') else { return t };
                out.push('_');
                out.extend(&c[k + 2..e]);
                k = e + 1;
            }
            ',' => {
                out.push_str(", ");
                k += 1;
            }
            '∈' | '⊂' | '⊆' | '>' | '<' | '≤' | '≥' | '≠' | '=' | '∼' => {
                out.push_str(&format!(" {} ", c[k]));
                k += 1;
            }
            _ => {
                // 裸のギリシャ文字 mu・sigma・theta
                let mut e = k;
                while e < c.len() && c[e].is_ascii_lowercase() {
                    e += 1;
                }
                let word: String = c[k..e].iter().collect();
                let word = word.find("pi").filter(|at| *at == 0 && word.len() == 2).map_or(word.clone(), |_| "pi".into());
                if e > k + 1 && (word == "pi" || crate::parser::is_greek_letter(&word)) {
                    out.push_str(&crate::expand::screen_name(&word));
                    k = e;
                } else {
                    out.push(c[k]);
                    k += 1;
                }
            }
        }
    }
    out
}

/// 種類の言葉か。式や文をつなぐ記号があれば違う
fn noun(word: &str) -> bool {
    word.chars().count() <= 30 && !word.contains(['=', '<', '>', '⇒', '⇔', '∧', '∨', '¬', '∀', '∃', '⦃', '⟦', '@', ';', 'は', 'が']) && NOUNS.iter().any(|n| word.strip_suffix(n).is_some_and(modified))
}

/// 組 $(X,d)$・$(\Omega,\mathcal F,P)$ の、中の名前
fn tuple(t: &str) -> Option<Vec<String>> {
    let t = tight(t);
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    let parts: Vec<String> = inner.split(',').map(|p| if p == "·" || p == "+" { Some(p.to_string()) } else { name_of(p) }).collect::<Option<_>>()?;
    (parts.len() >= 2).then_some(parts)
}

fn role(text: String) -> Told {
    Told { kind: format!("{text}{ROLE}"), notes: Vec::new() }
}

fn with(text: String, note: Option<String>) -> Told {
    Told { notes: note.into_iter().collect(), ..role(text) }
}

/// 種類の文: 「V は体 K 上のベクトル空間」
fn sentence(who: &str, word: &str) -> String {
    let word = pretty(word).replace("級", " 級");
    format!("{} は{}{word}", pretty(who).trim(), if word.starts_with(|c: char| c.is_ascii_alphanumeric()) { " " } else { "" })
}

/// 誤りでなくても、今の答えが宣言と合わない行: 組 $(X,d)$ は距離空間（$d$ の等式の行があると、$d$ の性質を答えていた）
pub(super) fn before(own: &str, page: &Page) -> Option<Told> {
    let (who, word) = said(own)?;
    // G=(V,E) はグラフ（G を決める行と読まない）
    if let Some((g, parts)) = who.split_once('=') {
        return (name_of(g).is_some() && noun(&word) && tuple(parts)?.iter().all(|n| !page.settled(n))).then(|| role(sentence(who, &word)));
    }
    let parts = tuple(who)?;
    if !word.ends_with("空間") || !noun(&word) || parts.last().is_none_or(|n| page.settled(n)) {
        return None;
    }
    let known: Vec<String> = parts.iter().filter(|n| page.settled(n)).map(|n| crate::expand::screen_name(n)).collect();
    Some(with(sentence(who, &word), (!known.is_empty()).then(|| format!("{} は、ほかの行で決めたものです", known.join("・")))))
}

/// 宣言の行なら、その答え。誤りになったときだけ使う
pub(super) fn describe(own: &str, page: &Page) -> Option<Told> {
    // 値の決まった名前
    let valued = |names: &[String]| {
        let v: Vec<String> = names.iter().filter_map(|n| Some(format!("{} = {}", crate::expand::screen_name(n), super::number(page.params.get(n)?.re)))).collect();
        (!v.is_empty()).then(|| format!("{} の行で数に決めた名前なので、数のほうを使う行では、この宣言は使いません", v.join("、")))
    };
    if let Some((kind, members)) = super::with_members(own) {
        let (who, word) = said(&kind)?;
        let (names, g) = members.split_once('∈')?;
        return Some(role(format!("{}、{} は {} の元", sentence(who, &word), pretty(names).replace(", ", "・"), pretty(g))));
    }
    if let Some((who, word)) = said(own) {
        if !noun(&word) {
            return None;
        }
        if let Some((f, x, y)) = arrow(who) {
            let word = if ["写像", "関数", "変換", "作用素", "準同型", "同型", "単射", "全射"].iter().any(|w| word.ends_with(w)) { word } else { format!("{word}な写像") };
            return Some(with(format!("{} は {} から {} への{}", pretty(&f), pretty(&x), pretty(&y), pretty(&word).replace("線型な", "線型").replace("線形な", "線形").replace("級な", " 級の")), valued(&[f])));
        }
        // U⊂ℝ^(n) は開集合
        if let Some((a, b)) = who.split_once(['⊂', '⊆']) {
            return (name_of(a).is_some() && place(b)).then(|| role(sentence(who, &word)));
        }
        if let Some(parts) = tuple(who) {
            return Some(with(sentence(who, &word), valued(&parts)));
        }
        // 数列 a_(n)
        let plain = tight(who);
        let plain = plain.strip_prefix("@fracpart(").and_then(|r| r.strip_suffix(')')).or_else(|| plain.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄'))).unwrap_or(&plain).to_string();
        let index = plain.strip_suffix("_(n)").or_else(|| plain.strip_suffix("_(k)")).and_then(name_of);
        let names = match index {
            Some(n) => vec![n],
            None => super::names(&plain)?,
        };
        let known: Vec<&String> = names.iter().filter(|n| page.settled(n)).collect();
        let note = match known.as_slice() {
            [] => valued(&names),
            [n, ..] => {
                let n = crate::expand::screen_name(n);
                Some(format!("ほかの行で決めた {n} {UNCHECKED}"))
            }
        };
        return Some(with(sentence(&plain, &word), note));
    }
    let t = tight(own);
    // f:X→Y・f,g:ℝ→ℝ
    if let Some((heads, r)) = t.split_once(':') {
        if let Some((x, y)) = r.split_once('→').filter(|(x, y)| place(x) && place(y)) {
            let names: Vec<String> = heads.split(',').map(name_of).collect::<Option<_>>()?;
            let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>();
            let open: Vec<String> = [x, y].iter().filter_map(|n| name_of(n)).filter(|n| !page.settled(n)).map(|n| crate::expand::screen_name(&n)).collect();
            // 両側の集合（代数・位相空間）が決まっていれば、写像を調べる行。足りない式や、入らない値は、その道の誤りが言う
            if open.is_empty() {
                return None;
            }
            let mut lack = vec![format!("集合 {}", open.join("・"))];
            let free: Vec<String> = names.iter().filter(|n| !page.settled(n)).map(|n| crate::expand::screen_name(n)).collect();
            if !free.is_empty() {
                lack.push(format!("{} の式", free.join("・")));
            }
            let lack = lack.join(" と ");
            let gap = if lack.ends_with('式') { "" } else { " " };
            let note = format!("対応の図を描くには、{lack}{gap}を決める行を足してください");
            return Some(with(format!("{} は {} から {} への写像", shown.join("・"), pretty(x), pretty(y)), Some(note)));
        }
        return None;
    }
    // (Ω,F,P)
    if let Some(parts) = tuple(&t).filter(|p| p.len() == 3 && matches!(p[0].as_str(), "Omega" | "Ω")) {
        return Some(with(format!("{} は確率空間", pretty(&t)), valued(&parts)));
    }
    // X∼N(mu,sigma^(2)): 母数の文字に値の無い分布
    if let Some((x, law)) = t.split_once('∼') {
        let names: Vec<String> = x.split(',').map(name_of).collect::<Option<_>>()?;
        let capital = names.iter().all(|n| n.starts_with(|c: char| c.is_ascii_uppercase()));
        crate::views::random_law(law).filter(|_| capital)?;
        let open: Vec<String> = crate::generic::Scan::new(&law[law.find('(')?..])?.names().into_iter().filter(|n| (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) || crate::parser::is_greek_letter(n)) && !page.decided(n)).map(|n| crate::expand::screen_name(&n)).collect();
        return (!open.is_empty()).then(|| {
            with(format!("{} は分布 {} に従う確率変数", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"), pretty(law)), Some(format!("{} は、どの値でもと読みます。密度と標本を描くには、{} = … の行（スライダー）を足してください", open.join("・"), open[0])))
        });
    }
    if let Some((who, set)) = t.split_once('∈') {
        let names: Vec<String> = who.split(',').map(name_of).collect::<Option<_>>()?;
        if let Some((n, chain)) = super::interval(&t) {
            return (!page.decided(&n)).then(|| Told { kind: format!("{} の範囲の宣言（{}）。{0} を使うほかの行の、条件として使います", crate::expand::screen_name(&n), pretty(&chain)), notes: Vec::new() });
        }
        let list = names.iter().map(|n| pretty(&format!("{{{n}}}"))).collect::<Vec<_>>().join("・");
        // 座標の x∈ℚ は、図に描けない集合（今までの誤りのまま）
        if set == "ℚ" && !names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z" | "w")) {
            return Some(with(format!("{list} は有理数"), valued(&names)));
        }
        // f∈C^(1)・f∈C^(∞)(ℝ)・f∈L^(2)(ℝ)
        let (head, rest) = set.split_at(set.find(')').map_or(0, |k| k + 1));
        let over = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')'));
        let function = names.iter().all(|n| matches!(n.as_str(), "f" | "g" | "h" | "u" | "v" | "phi" | "varphi" | "psi"));
        if function && (rest.is_empty() || over.is_some_and(|o| !o.contains(['=', '∣']))) {
            let on = over.map_or(String::new(), |o| format!(" {} の上の", pretty(o)));
            let known = names.iter().any(|n| page.settled(n)).then(|| format!("ほかの行で決めた {list} {UNCHECKED}"));
            if let Some(k) = head.strip_prefix("C^(").and_then(|k| k.strip_suffix(')')) {
                let k = if k == "∞" || k == "[∞]" { "C^∞".to_string() } else { pretty(&format!("C^({k})")) };
                return Some(with(format!("{list} は{on} {k} 級の関数").replace("  ", " "), known));
            }
            if let Some(p) = head.strip_prefix("L^(").and_then(|k| k.strip_suffix(')')) {
                return Some(with(format!("{list} は {} の関数（{}）", pretty(&format!("L^({p})")) + &over.map_or(String::new(), |o| format!("({})", pretty(o))), if p == "∞" { "ほとんど至る所で有界".to_string() } else { format!("絶対値の {} 乗が積分できる", pretty(p)) }), known));
            }
        }
        // 一部だけ成分を決めたベクトル a,b∈ℝ^(3)
        if names.iter().all(|n| n.starts_with("vec_")) && place(set) {
            let (known, open): (Vec<&String>, Vec<&String>) = names.iter().partition(|n| page.decided(n));
            let show = |v: &[&String]| v.iter().map(|n| pretty(&format!("{{{n}}}"))).collect::<Vec<_>>().join("・");
            return (!known.is_empty() && !open.is_empty()).then(|| with(format!("{} は {} のベクトル", show(&open), pretty(set)), Some(format!("{} は、ほかの行で決めたものです", show(&known)))));
        }
        // u,v∈V: 決めていない集合の元
        let inside = name_of(set).filter(|s| s.len() == 1 && s.starts_with(|c: char| c.is_ascii_uppercase()) && !page.decided(s))?;
        return (!names.iter().any(|n| page.decided(n) || matches!(n.as_str(), "x" | "y" | "z" | "w"))).then(|| role(format!("{list} は {inside} の元")));
    }
    // E⊂ℝ^(n)
    if let Some((a, b)) = t.split_once(['⊂', '⊆']) {
        let a = name_of(a)?;
        return (!page.decided(&a) && place(b) && b.contains(['ℝ', 'ℂ', '∞'])).then(|| role(format!("{} は {} の部分集合", crate::expand::screen_name(&a), pretty(b))));
    }
    None
}

/// 写像の側・部分集合の外になる空間の書き方か: 名前 1 つか、数の空間・区間
fn place(t: &str) -> bool {
    let t = t.trim();
    if name_of(t).is_some() {
        return true;
    }
    let squeezed = t.replace("[-∞,∞]", "ℝ");
    let rest = squeezed.trim_start_matches(['ℝ', 'ℂ', 'ℤ', 'ℕ', 'ℚ']);
    let power = |r: &str| r.is_empty() || r.strip_prefix("^(").and_then(|r| r.strip_suffix(')')).is_some_and(|k| k.chars().all(|c| c.is_ascii_alphanumeric()));
    rest.len() < squeezed.len() && power(rest) || squeezed.split('×').count() > 1 && squeezed.split('×').all(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(t: &str) -> Option<String> {
        let params = crate::eval::Params::new();
        let page = Page { lines: Vec::new(), params: &params };
        before(t, &page).or_else(|| describe(t, &page)).map(|t| t.kind.replace(ROLE, ""))
    }

    #[test]
    fn rows_are_described() {
        for (t, want) in [
            ("f:X→Y", "f は X から Y への写像"),
            ("T:[-∞,∞]×[-∞,∞]→[-∞,∞]×[-∞,∞] は線型", "T は ℝ² から ℝ² への線型写像"),
            ("T:V→W は線型", "T は V から W への線型写像"),
            ("{phi}:G→H は準同型", "φ は G から H への準同型"),
            ("(X, {cal_O} ) は位相空間", "(X, O) は位相空間"),
            ("( {Omega} , {cal_F} ,P)", "(Ω, F, P) は確率空間"),
            ("V は体 K 上のベクトル空間", "V は体K上のベクトル空間"),
            ("a_(n) は有界な数列", "a_n は有界な数列"),
            ("X∼N( mu , sigma ^(2))", "X は分布 N(μ, σ²) に従う確率変数"),
            ("f∈C^(1)", "f は C¹ 級の関数"),
            ("f∈L^(2)(ℝ)", "f は L²(ℝ) の関数（絶対値の 2 乗が積分できる）"),
            ("G=(V,E) はグラフ", "G = (V, E) はグラフ"),
            ("U⊂ℝ^(n) は開集合", "U ⊂ ℝⁿ は開集合"),
            ("u,v∈V", "u・v は V の元"),
            ("M は n 次元コンパクト多様体", "M は n次元コンパクト多様体"),
            ("f は C^(∞) 級", "f は C^∞ 級"),
            ("u は調和関数", "u は調和関数"),
            ("C は滑らかな閉曲線", "C は滑らかな閉曲線"),
        ] {
            assert_eq!(kind(t).as_deref(), Some(want), "{t}");
        }
        for t in ["A は美しい行列", "f は良い関数", "x は速さの関数", "y=x^(2)", "x∈A∪B", "f(x)=x", "A は大きい", "f は x の関数で、g は y の関数", "lim f(x)→1", "a⊂⦃1⦄", "x→0", "x∈A"] {
            assert_eq!(kind(t), None, "{t}");
        }
    }
}
