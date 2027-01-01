//! 数学の性質を言葉で書いた行（「$A$ は対称行列」「$v_1,v_2$ は一次独立」「$P$ は円 $C$ の上にある」）を、定義の式の行に書き直す段。
//!
//! 答えは言葉ごとに作らず、定義の式をそのまま打った行と同じ道が出す。そのため、入口（[`crate::generic::install`]）のいちばん始めで書き直す。
//!
//! | 言葉 | 書き直し先 |
//! |---|---|
//! | [`vectors`]: 一次独立・一次従属・基底・生成する・直交・平行・正規直交系・部分空間・線形写像・双線形 | $\forall c_1,c_2\ (c_1v_1+c_2v_2=0\Rightarrow c_1=c_2=0)$ など |
//! | [`matrices`]: 対称・交代・直交・ユニタリ・エルミート・冪零・三角・正定値・相似・可換・固有値・階数 | $A^{\mathsf T}=A$ など |
//! | [`analysis`]: 極値・最大値・解・調和関数・保存場 | $\exists\delta>0\ \forall x\ (\lvert x-a\rvert<\delta\Rightarrow f(x)\ge f(a))$ など |
//! | [`things`]: 図形の上の点・直線の平行と垂直・事象の独立・互いに素な集合・同値関係と順序・偶数と奇数 | $P\in C$ など |
//! | [`wholes`]: 決めた関数・数列・集合・群・環の、定数・上に有界・微分可能・有限集合・群・環 | $\forall a,b\ f(a)=f(b)$ など |
//! | [`graphs`]: 頂点と辺で決めたグラフの連結・木・二部グラフ | 頂点と辺をたどって調べる（定義の式も同じ計算で読む） |
//!
//! - 文は「主語 は 述語」（英語なら「主語 is / are 述語」）。∀・∃・⇒・⇔・∧・∨・¬ と括弧の中の文も、1 つずつ書き直す
//! - 言葉の全部が表に当てはまらない文は、触らない（ほかの段の言葉・ただの説明の文）
//! - 使った定義は、行の注に書く
//! - 言葉でない定義の式のうち、ほかの段が読まない形（$\exists k\ A^k=O$・$\vec a\parallel\vec b$・$P(A\cap B)=P(A)P(B)$）も [`formulas`] で直す

use crate::complex_rows::Page;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Expr;
use crate::views::set_of_sets::{bare, braced, matching, outside, split};

mod analysis;
pub(crate) use analysis::not_solvable;
mod curves;
mod formulas;
mod graphs;
mod matrices;
mod regions;
mod surfaces;
mod things;
mod vectors;
mod wholes;

/// 書き直した一覧と、これから読む行に付ける注・使った名前
pub(crate) struct Opened {
    pub src: String,
    /// これから読む行の番号と、注
    pub notes: Vec<(usize, String)>,
    pub uses: Vec<String>,
}

/// 計算した真偽の印（この後に T か F と、わけ）。行の答えにするのは [`open`]
const VERDICT: char = '\u{2}';

/// 書き直した文
type Text = Result<Option<String>, String>;

/// 文 1 つ「主語 は 述語」
struct Said<'a> {
    subject: &'a str,
    /// 述語（書いたまま。「である」「ではない」は外してある）
    rest: String,
    /// 述語の、空白を除いた文
    word: String,
    no: bool,
}

/// 式の種類
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Matrix(usize, usize),
    Vector(usize),
    Number,
    /// 動く文字の残る式（文字）
    Function(Vec<String>),
    Set,
    Unknown,
}

/// 読んでいる一覧と、∀・∃ で動く文字
struct Sheet<'a> {
    page: Page<'a>,
    /// 動く文字と、書いてある範囲
    scope: Vec<(String, String)>,
    notes: Vec<String>,
    /// 行の全部が 1 つの文か（計算した答えを、そのまま行にしてよい）
    whole: bool,
}

const JAPANESE: fn(char) -> bool = |c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}');

/// 空白を除いた文
fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 名前 1 つだけの文なら、計算エンジンの名前（`AB` は A と B の積なので、名前でない）
fn name_of(t: &str) -> Option<String> {
    let t = t.trim();
    let head = if t.starts_with('{') { t.split_once('}').map(|x| x.1) } else { t.char_indices().nth(1).map_or(Some(""), |(k, _)| Some(&t[k..])) }?;
    let greek = ["theta", "phi", "rho", "sigma", "tau", "mu", "nu", "psi"].iter().any(|g| t.strip_prefix(g).is_some_and(|r| r.is_empty() || r.starts_with('_')));
    (greek || head.is_empty() || head.starts_with('_') || head.chars().all(|c| c.is_ascii_digit())).then(|| crate::views::set_of_sets::name_of(t))?
}

/// 式だけの文か（言葉や、文をつなぐ記号が無い）
fn clean(t: &str) -> bool {
    let t = t.trim();
    !t.is_empty() && !t.contains(JAPANESE) && !t.contains(['⇒', '⇔', '∀', '∃', '¬', '"']) && !t.contains("@forall") && !t.contains("@exists")
}

/// 式を、積や差の中に置ける形に
fn wrap(t: &str) -> String {
    let t = t.trim();
    let whole = t.starts_with(['(', '⟦', '⦃']) && matching(t).is_some_and(|k| t[k..].chars().count() == 1);
    if whole || name_of(t).is_some() || t.chars().all(|c| c.is_ascii_digit()) { t.to_string() } else { format!("({t})") }
}

/// 「A=(…)」「λ=3」と、値を添えて書いた主語の、値
fn stated(t: &str) -> &str {
    let t = unlabelled(t);
    match outside(t, |c| matches!(c, '=' | '<' | '>' | '≠' | '∈')).as_slice() {
        [(k, '=')] if name_of(&t[..*k]).is_some() => t[k + 1..].trim(),
        _ => t,
    }
}

/// 注に書く形
fn show(t: &str) -> String {
    let t = t.trim();
    name_of(t).map_or_else(|| tight(t).replace(['⟦', '⟧'], ""), |n| crate::expand::screen_name(&n))
}

/// 頭にある種類の言葉（「行列 A」「2 つのベクトル a, b」）を外す
fn unlabelled(t: &str) -> &str {
    const LABELS: [&str; 48] = [
        "連立方程式", "連立不等式", "不等式",
        "正方行列", "列ベクトル", "行ベクトル", "ベクトルの組", "ベクトル場", "ベクトル", "行列", "関数", "写像", "変換", "作用素", "集合", "点", "直線", "平面", "円周", "円", "楕円", "放物線", "双曲線", "曲線", "曲面", "球面",
        "事象", "確率変数", "二項関係", "関係", "グラフ", "微分形式", "形式", "数列", "部分集合", "空間", "実数", "整数", "自然数", "有理数", "複素数", "方程式", "微分方程式", "数", "組", "2つの", "3つの", "4つの",
    ];
    let mut t = t.trim();
    loop {
        // 「3 点 A, B, C」「2 直線 ℓ, m」「2 つのベクトル」
        let digits = t.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start();
        // 「1 と 3」の 1 は数
        let counted = digits.len() < t.len() && (["つの", "個の", "本の"].iter().any(|w| digits.starts_with(w)) || LABELS.iter().any(|l| digits.starts_with(l)));
        let s = if counted { digits.trim_start_matches("つの").trim_start_matches("個の").trim_start_matches("本の") } else { t };
        let next = LABELS.iter().filter(|l| s.len() > l.len()).find_map(|l| s.strip_prefix(l)).filter(|r| !r.starts_with(['の', 'と'])).unwrap_or(s).trim_start();
        if next.len() == t.len() {
            return t;
        }
        t = next;
    }
}

/// 述語の終わりの「である」「ではない」を外す
fn ending(rest: &str) -> (String, bool) {
    let mut t = rest.trim().trim_end_matches(['。', '.']).trim_end().to_string();
    let mut no = false;
    for (tail, put, not) in [
        ("である", "", false), ("です", "", false), ("ではありません", "", true), ("でありません", "", true), ("ではない", "", true), ("でない", "", true), ("じゃない", "", true),
        ("できない", "できる", true), ("できません", "できる", true), ("しない", "する", true), ("しません", "する", true), ("します", "する", false), ("している", "する", false), ("とらない", "とる", true), ("もたない", "もつ", true), ("持たない", "もつ", true), ("持つ", "もつ", false),
        ("上にない", "上にある", true), ("上にはない", "上にある", true), ("上にあります", "上にある", false), ("なさない", "なす", true), ("張らない", "張る", true), ("含まれない", "含まれる", true), ("属さない", "属する", true), ("交わらない", "交わる", true),
    ] {
        // 「0 でない」は値の主張なので、値の側で読む
        if let Some(s) = t.strip_suffix(tail) {
            if not && s.trim_end().ends_with(|c: char| c.is_ascii_digit() || c == ')') {
                break;
            }
            t = format!("{}{put}", s.trim_end());
            no |= not;
            if not {
                break;
            }
        }
    }
    (t, no)
}

/// 文を分ける。`は` が先、無ければ `が`、英語の is・are
fn sentences(t: &str) -> Vec<Said<'_>> {
    let mut out = Vec::new();
    for by in ['は', 'が', 'も'] {
        for (k, c) in outside(t, |c| c == by) {
            let (rest, no) = ending(&t[k + c.len_utf8()..]);
            out.push(Said { subject: t[..k].trim(), word: tight(&rest), rest, no });
        }
    }
    for by in [" is", " are"] {
        for (k, _) in t.match_indices(by) {
            let rest = t[k + by.len()..].trim();
            let (no, rest) = rest.strip_prefix("not").map_or((false, rest), |r| (true, r));
            // are を is の前に読まないように、続きは言葉だけ
            out.push(Said { subject: t[..k].trim(), word: tight(rest), rest: rest.trim().to_string(), no });
        }
    }
    out.retain(|s| !s.subject.is_empty() && !s.word.is_empty());
    out
}

/// 言葉が、並びのどれかか（「互いに」と英語の冠詞は読み飛ばす）
fn is(word: &str, names: &[&str]) -> bool {
    let w = word.strip_prefix("互いに").unwrap_or(word);
    let bare = [w, w.strip_prefix("an").unwrap_or(w), w.strip_prefix('a').unwrap_or(w), w.strip_prefix("mutually").unwrap_or(w)];
    names.iter().any(|n| bare.contains(n))
}

/// 終わりの言葉（空白は読み飛ばす）を外す
fn cut<'a>(t: &'a str, tails: &[&str]) -> Option<&'a str> {
    tails.iter().find_map(|w| t.trim_end().strip_suffix(w)).map(str::trim_end)
}

/// 「X の」の X
fn of(t: &str) -> Option<&str> {
    cut(t, &["の"]).map(str::trim)
}

/// 「a, b と c」の並び。`v_1,…,v_4` は間も
fn listed(t: &str) -> Vec<String> {
    let t = unlabelled(cut(t, &["の組", "の2つ", "の3つ"]).unwrap_or(t));
    let mut parts: Vec<String> = Vec::new();
    for p in split(t, |c| matches!(c, ',' | '、' | 'と')) {
        parts.extend(p.split(" and").map(|q| unlabelled(q).to_string()));
    }
    parts.retain(|p| !p.is_empty());
    // 言葉の混ざった部分があれば、並びではない（「b は直交する⇒b」）
    if parts.iter().any(|p| !clean(cut(p, &["のグラフ"]).unwrap_or(p)) && !matches!(p.as_str(), "…" | "⋯" | "..." | "@dots")) {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        if !matches!(p.as_str(), "…" | "⋯" | "..." | "@dots") {
            out.push(p.clone());
            continue;
        }
        let numbered = |t: &str| t.rsplit_once('_').and_then(|(h, d)| Some((h.to_string(), d.trim_matches(['(', ')']).parse::<usize>().ok()?)));
        let ends = k.checked_sub(1).and_then(|i| parts.get(i)).zip(parts.get(k + 1)).and_then(|(a, b)| Some((numbered(a)?, numbered(b)?)));
        match ends {
            Some(((h, a), (g, b))) if h == g && b > a => out.extend((a + 1..b).map(|i| format!("{h}_{i}"))),
            _ => return Vec::new(),
        }
    }
    out
}

impl<'a> Sheet<'a> {
    fn note(&mut self, t: impl Into<String>) {
        let t = t.into();
        if !self.notes.contains(&t) {
            self.notes.push(t);
        }
    }

    /// 「定義 … で答えます」
    fn by(&mut self, t: impl AsRef<str>) {
        self.note(format!("定義 {} で答えます", t.as_ref()));
    }

    /// 点の行 `P(3,4)` で決めた名前なら、その組。点 A・B からできたベクトル AB は B − A
    fn placed(&self, t: &str) -> String {
        let ends: Vec<char> = t.trim().strip_prefix("{vec_").and_then(|x| x.strip_suffix('}')).unwrap_or("").chars().collect();
        if let ([a, b], true) = (ends.as_slice(), name_of(t).is_some_and(|n| self.page.free(&n))) {
            let points = [a, b].map(|p| self.placed(&p.to_string()));
            if a.is_uppercase() && b.is_uppercase() && points.iter().all(|p| matches!(self.kind(p), Kind::Vector(_))) {
                return format!("({}-{})", points[1], points[0]);
            }
        }
        let point = name_of(t).filter(|n| self.page.free(n) && self.bound(n).is_none()).and_then(|_| {
            let head = format!("{}(", tight(t));
            self.page.lines.iter().map(|l| tight(l)).find(|l| l.starts_with(&head) && matching(&l[head.len() - 1..]) == Some(l.len() - head.len()) && l.contains(','))
        });
        point.map_or_else(|| t.trim().to_string(), |l| l[tight(t).len()..].to_string())
    }

    /// 名前の行の右辺
    fn row(&self, name: &str) -> Option<String> {
        self.page.value(name).map(|r| bare(&r).to_string())
    }

    /// ∀・∃ で動く文字の範囲
    fn bound(&self, name: &str) -> Option<&str> {
        self.scope.iter().rev().find(|(n, _)| n == name).map(|x| x.1.as_str())
    }

    /// 宣言の行 `A,B∈M_2(ℝ)` の、その名前の範囲（行列・ベクトルの空間だけ）
    fn declared(&self, name: &str) -> Option<String> {
        self.page.lines.iter().find_map(|l| {
            let (names, range) = l.split_once('∈')?;
            let space = range.trim_start().starts_with(['M', 'ℝ', 'ℂ']) && matches!(Self::kind_in(range), Kind::Matrix(..) | Kind::Vector(_));
            (space && split(names, |c| c == ',').iter().any(|n| name_of(n).as_deref() == Some(name))).then(|| range.trim().to_string())
        })
    }

    /// 決めていない文字を `n` 個（`avoid` の式にも出てこないもの）
    fn fresh(&self, from: &[&str], n: usize, avoid: &[&str]) -> Result<Vec<String>, String> {
        let used: Vec<String> = avoid.iter().filter_map(|t| Scan::new(t)).flat_map(|s| s.names()).collect();
        let out: Vec<String> = from.iter().filter(|v| self.page.free(v) && self.bound(v).is_none() && !used.iter().any(|u| u == *v)).take(n).map(|v| v.to_string()).collect();
        if out.len() == n { Ok(out) } else { Err("定義の式に使う文字が足りません（ほかの行の名前を減らしてください）".into()) }
    }

    /// 番号の付いた係数 c_1, c_2, …
    fn coefficients(&self, n: usize, avoid: &[&str]) -> Result<Vec<String>, String> {
        let used: Vec<String> = avoid.iter().filter_map(|t| Scan::new(t)).flat_map(|s| s.names()).collect();
        let free = |h: &str| !used.iter().any(|u| u == h || u.starts_with(&format!("{h}_"))) && self.page.free(h) && self.page.free(&format!("vec_{h}")) && self.bound(h).is_none() && (1..=n).all(|k| self.page.free(&format!("{h}_{k}")) && self.bound(&format!("{h}_{k}")).is_none());
        let h = ["c", "k", "s", "t", "p", "q", "a", "b"].into_iter().find(|h| free(h)).ok_or("定義の式に使う文字が足りません（ほかの行の名前を減らしてください）")?;
        Ok((1..=n).map(|k| format!("{h}_{k}")).collect())
    }

    /// 範囲の文 `M_2(ℝ)`・`ℝ^(2×3)`・`ℝ^(3)`・`[-∞,∞]×[-∞,∞]` の元の種類
    fn kind_in(range: &str) -> Kind {
        let r = tight(range);
        let sized = |t: &str| t.trim_matches(['(', ')']).parse::<usize>().ok();
        if let Some(n) = ["M_", "GL_", "{GL}_"].iter().find_map(|h| r.strip_prefix(h)).and_then(|x| sized(x.split('(').find(|p| !p.is_empty())?)) {
            return Kind::Matrix(n, n);
        }
        if let Some(e) = r.strip_prefix("ℝ^").or_else(|| r.strip_prefix("ℂ^")) {
            let e = e.trim_matches(['(', ')']);
            return match (e.split_once('×'), sized(e)) {
                (Some((a, b)), _) => sized(a).zip(sized(b)).map_or(Kind::Unknown, |(a, b)| Kind::Matrix(a, b)),
                (None, Some(n)) if n > 1 => Kind::Vector(n),
                (None, Some(_)) => Kind::Number,
                _ => Kind::Unknown,
            };
        }
        match outside(&r, |c| c == '×').len() {
            0 if r.is_empty() || ["ℝ", "ℂ", "ℚ", "ℤ", "ℕ", "[-∞,∞]"].contains(&r.as_str()) || r.starts_with(['[', '(']) => Kind::Number,
            0 => Kind::Unknown,
            n => Kind::Vector(n + 1),
        }
    }

    /// 式の種類
    fn kind(&self, t: &str) -> Kind {
        let t = bare(t);
        if let Some(r) = name_of(t).and_then(|n| self.bound(&n).map(str::to_string)) {
            return Self::kind_in(&r);
        }
        if let Some(r) = name_of(t).filter(|n| self.page.free(n)).and_then(|n| self.declared(&n)) {
            return Self::kind_in(&r);
        }
        let set = |t: &str| braced(t).is_some() || matches!(tight(t).as_str(), "∅" | "ℝ" | "ℚ" | "ℤ" | "ℕ" | "ℂ") || ["@span", "@ker", "@im", "{ker}", "{im}"].iter().any(|h| t.starts_with(h));
        let row = name_of(t).and_then(|n| self.row(&n));
        if set(t) || row.is_some_and(|r| set(&r)) {
            return Kind::Set;
        }
        let names = Scan::new(t).map(|s| s.names()).unwrap_or_default();
        // 動く文字・宣言した文字を含む式: 種類の分かる文字から
        let ranges: Vec<String> = names.iter().filter_map(|n| self.bound(n).map(str::to_string).or_else(|| self.declared(n).filter(|_| self.page.free(n)))).collect();
        let moving: Vec<Kind> = ranges.iter().map(|r| Self::kind_in(r)).collect();
        if !moving.is_empty() {
            let pick = |f: fn(&Kind) -> bool| moving.iter().find(|k| f(k)).cloned();
            return pick(|k| matches!(k, Kind::Vector(_))).or_else(|| pick(|k| matches!(k, Kind::Matrix(..)))).unwrap_or(Kind::Number);
        }
        if name_of(t).is_some_and(|n| self.page.function(&n).is_some()) {
            return Kind::Function(name_of(t).and_then(|n| self.page.function(&n)).map(|f| f.0).unwrap_or_default());
        }
        let read = self.page.with(t, |t| {
            let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
            crate::expand::expand(&e, self.page.params)
        });
        match read {
            Ok(Expr::Matrix { rows, cols, .. }) => Kind::Matrix(rows, cols),
            Ok(Expr::Tuple(v)) => Kind::Vector(v.len()),
            Ok(Expr::List(..)) | Err(_) => Kind::Unknown,
            Ok(e) => {
                let mut free = Vec::new();
                e.collect_vars(&mut free);
                free.retain(|v| !self.page.params.contains_key(v));
                free.sort();
                free.dedup();
                if free.is_empty() { Kind::Number } else { Kind::Function(free) }
            }
        }
    }

    /// 一覧に無い名前なら、決める行を頼む
    fn known(&self, t: &str, what: &str) -> Result<(), String> {
        match name_of(t) {
            // 座標の文字は、動く文字
            Some(n) if matches!(n.as_str(), "x" | "y" | "z" | "t" | "e" | "i") => Ok(()),
            Some(n) if self.page.free(&n) && self.bound(&n).is_none() => Err(format!("{0} が決まっていません（{0} = {what} の行を足してください）", crate::expand::screen_name(&n))),
            _ => Ok(()),
        }
    }

    /// 虚数単位を含む式か（名前なら、その行も）
    fn complex(&self, t: &str) -> bool {
        let text = name_of(t).and_then(|n| self.row(&n)).unwrap_or_else(|| t.to_string());
        text.contains("ℂ") || text.contains('i') && self.page.with(&text, |t| Ok(crate::parser::uses_i(&crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?))).unwrap_or(false)
    }

    /// 計算した真偽を、行の答えに。動く文字のある文・ほかの文とつないだ文の中では使えない
    fn verdict(&self, truth: bool, why: &str) -> Result<String, String> {
        if !self.whole {
            return Err("この言葉は、1 行に 1 つの文で書いてください（∀・⇒ などの中では、まだ使えません）".into());
        }
        Ok(format!("{VERDICT}{}{why}", if truth { 'T' } else { 'F' }))
    }

    /// 文 1 つを、どれかの表で
    fn sentence(&mut self, t: &str) -> Text {
        type Family = fn(&mut Sheet, &Said) -> Text;
        const FAMILIES: [Family; 6] = [matrices::read, vectors::read, graphs::read, things::read, analysis::read, wholes::read];
        for s in sentences(t) {
            // 「A は正定値でも負定値でもない」「A は正定値と負定値のどちらでもない」は、どの言葉も当てはまらない
            let none = s.word.strip_suffix("でもない").map(|w| match w.strip_suffix("のどちら").or_else(|| w.strip_suffix("のいずれ")) {
                Some(w) => w.split(['と', '、', ',']).map(str::to_string).collect::<Vec<_>>(),
                None => w.split("でも").map(|w| w.trim_matches(['、', ',']).to_string()).collect(),
            });
            if let Some(words) = none.filter(|v| v.len() > 1 && v.iter().all(|w| !w.is_empty())) {
                let whole = std::mem::replace(&mut self.whole, false);
                let mut parts = Vec::new();
                for w in &words {
                    let one = Said { subject: s.subject, rest: w.clone(), word: w.clone(), no: false };
                    match FAMILIES.iter().find_map(|f| f(self, &one).transpose()) {
                        Some(Ok(p)) => parts.push(format!("(¬({p}))")),
                        Some(Err(e)) => {
                            self.whole = whole;
                            return Err(e);
                        }
                        None => break,
                    }
                }
                self.whole = whole;
                if parts.len() == words.len() {
                    return Ok(Some(parts.join("∧")));
                }
                continue;
            }
            // 「A は対称かつ正則」「A は対称行列だが、直交行列でない」
            let joined = ["であるが、", "であるが", "だが、", "だが", "であり、", "であり", "で、"].iter().fold(s.word.clone(), |t, w| t.replace(w, "かつ"));
            let both: Vec<&str> = joined.split("かつ").filter(|w| !w.is_empty()).collect();
            if both.len() > 1 && both.iter().all(|w| w.chars().all(|c| JAPANESE(c) || c.is_ascii_alphanumeric())) {
                let mut parts = Vec::new();
                let whole = std::mem::replace(&mut self.whole, false);
                for w in &both {
                    let (w, no) = ending(w.trim_end_matches('で'));
                    let one = Said { subject: s.subject, rest: w.clone(), word: w, no };
                    let found = FAMILIES.iter().find_map(|f| f(self, &one).transpose());
                    match found {
                        Some(Ok(p)) => parts.push(format!("({})", denied(p, no))),
                        Some(Err(e)) => {
                            self.whole = whole;
                            return Err(e);
                        }
                        None => break,
                    }
                }
                self.whole = whole;
                if parts.len() == both.len() {
                    return Ok(Some(denied(parts.join("∧"), s.no)));
                }
                continue;
            }
            for f in FAMILIES {
                if let Some(text) = f(self, &s)? {
                    return Ok(Some(denied(text, s.no)));
                }
            }
        }
        Ok(None)
    }

    /// 「A が対称行列ならば A^2 も（対称行列）」「AB=BA のとき …」を ⇒ に。「も」で終わる文の述語は、前の文と同じ
    fn implied(&mut self, t: &str) -> Text {
        const WORDS: [&str; 8] = ["であるならば", "ならば", "であれば", "であるとき", "のとき", "なら", " implies ", " then "];
        let Some((k, w)) = WORDS.iter().filter_map(|w| t.find(w).map(|k| (k, *w))).min_by_key(|(k, w)| (*k, usize::MAX - w.len())) else { return Ok(None) };
        // 言葉が括弧の中なら、中の文で読む
        if t[..k].matches(['(', '⦃', '⟦', '[']).count() != t[..k].matches([')', '⦄', '⟧', ']']).count() {
            return Ok(None);
        }
        let first = t[..k].trim().trim_start_matches("if ").trim();
        let second = t[k + w.len()..].trim().trim_start_matches(['、', ',']).trim();
        if first.is_empty() || second.is_empty() {
            return Ok(None);
        }
        let second = match cut(second, &["も", "もそう", "もそうである"]) {
            Some(subject) => match sentences(first).into_iter().next() {
                Some(s) => format!("{subject} は {}{}", s.rest, if s.no { "ではない" } else { "" }),
                None => return Ok(None),
            },
            None => second.to_string(),
        };
        let whole = std::mem::replace(&mut self.whole, false);
        let parts = self.walk(first).and_then(|a| Ok((a, self.walk(&second)?)));
        self.whole = whole;
        let (a, b) = parts?;
        if a.is_none() && b.is_none() {
            return Ok(None);
        }
        // どちらかに読めない言葉が残れば、ほかの段で
        let (a, b) = (a.unwrap_or_else(|| first.to_string()), b.unwrap_or(second));
        if [&a, &b].iter().any(|p| p.contains(JAPANESE)) {
            return Ok(None);
        }
        Ok(Some(format!("({a})⇒({b})")))
    }

    /// 文の中の、言葉の所を書き直す
    fn walk(&mut self, text: &str) -> Text {
        let t = text.trim();
        if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
            return Ok(self.walk(&t[1..t.len() - 1])?.map(|x| format!("({x})")));
        }
        if self.whole && self.scope.is_empty() && (t.starts_with('@') || t.starts_with('¬')) {
            if let Some(x) = curves::read(self, t).or_else(|| surfaces::read(self, t)).or_else(|| regions::read(self, t)) {
                return Ok(Some(self.walk(&x)?.unwrap_or(x)));
            }
            if let Some(x) = analysis::coordinates(self, t)? {
                return Ok(Some(x));
            }
            if let Some(x) = analysis::unknowns(self, t)? {
                return Ok(Some(x));
            }
        }
        if let Some(rest) = t.strip_prefix('¬') {
            let whole = std::mem::replace(&mut self.whole, false);
            let out = self.walk(rest)?.map(|x| denied(bare(&x).to_string(), true));
            self.whole = whole;
            return Ok(out);
        }
        for head in ["@forall(", "@exists("] {
            if t.starts_with(head) {
                let open = head.len() - 1;
                let Some(end) = matching(&t[open..]).map(|k| k + open) else { return Ok(None) };
                if let Some(x) = formulas::quantified(self, t)? {
                    return Ok(Some(x));
                }
                let inside = &t[head.len()..end];
                let (name, range) = inside.split_once('∈').unwrap_or((inside.split(',').next().unwrap_or(inside), ""));
                self.scope.push((name_of(name).unwrap_or_else(|| name.trim().into()), range.to_string()));
                let whole = std::mem::replace(&mut self.whole, false);
                let out = self.walk(&t[end + 1..]);
                self.whole = whole;
                self.scope.pop();
                return Ok(out?.map(|x| format!("{} {x}", &t[..=end])));
            }
        }
        if self.whole && self.scope.is_empty() {
            if let Some(x) = curves::read(self, t).or_else(|| surfaces::read(self, t)).or_else(|| regions::read(self, t)) {
                return Ok(Some(self.walk(&x)?.unwrap_or(x)));
            }
            if let Some(x) = analysis::coordinates(self, t)? {
                return Ok(Some(x));
            }
            if let Some(x) = analysis::unknowns(self, t)? {
                return Ok(Some(x));
            }
        }
        if let Some(x) = self.implied(t)? {
            return Ok(Some(x));
        }
        if let Some(x) = self.sentence(t)? {
            return Ok(Some(x));
        }
        if let Some(x) = formulas::read(self, t)? {
            return Ok(Some(x));
        }
        for by in ['⇔', '⇒', '∨', '∧'] {
            let parts = split(t, |c| c == by);
            if parts.len() < 2 {
                continue;
            }
            let whole = std::mem::replace(&mut self.whole, false);
            let mut changed = false;
            let mut out = Vec::new();
            let starts: Vec<usize> = std::iter::once(0).chain(outside(t, |c| c == by).iter().map(|(k, c)| k + c.len_utf8())).collect();
            for (p, from) in parts.iter().zip(starts) {
                // 量化は、行の終わりまで掛かる
                let rest = t[from..].trim_start();
                if from > 0 && (rest.starts_with("@forall(") || rest.starts_with("@exists(")) && out.len() + 1 < parts.len() {
                    let new = self.walk(rest);
                    self.whole = whole;
                    let new = new?;
                    changed |= new.is_some();
                    out.push(new.unwrap_or_else(|| rest.to_string()));
                    return Ok(changed.then(|| out.join(&by.to_string())));
                }
                let new = match self.walk(p) {
                    Ok(n) => n,
                    Err(e) => {
                        self.whole = whole;
                        return Err(e);
                    }
                };
                changed |= new.is_some();
                out.push(new.map_or_else(|| p.to_string(), |x| format!("({x})")));
            }
            self.whole = whole;
            return Ok(changed.then(|| out.join(&by.to_string())));
        }
        Ok(None)
    }
}

fn denied(text: String, no: bool) -> String {
    if !no {
        return text;
    }
    // 計算した答えは、真偽を入れ替える
    match text.strip_prefix(VERDICT) {
        Some(t) => format!("{VERDICT}{}{}", if t.starts_with('T') { 'F' } else { 'T' }, &t[1..]),
        None => {
            // 等式 1 つの否定は ≠
            let one = outside(&text, |c| matches!(c, '=' | '≠' | '<' | '>' | '∈' | '⟂' | '∧' | '∨' | '⇒' | '∣' | '∤' | '⊆'));
            match one.as_slice() {
                [(k, '=')] if !text.starts_with('@') || text.starts_with("@det") || text.starts_with("@tr") || text.starts_with("@rank") => format!("{}≠{}", &text[..*k], &text[k + 1..]),
                _ => format!("¬({text})"),
            }
        }
    }
}

/// 言葉か、直す形の記号があるかを、字の並びだけで見る
fn about(l: &str) -> bool {
    l.contains(['は', 'が', '∥', '∼']) || l.contains("{vec_") || l.contains("なら") || l.contains(" is") || l.contains(" are") || l.contains('\'') || curves::about(l) || surfaces::about(l) || l.contains("@intset((") || formulas::about(l)
}

/// 一覧 `src`（改行区切り）とこれから読む行 `rows` を書き直す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<Opened>, String> {
    // 座標の名前の関数 x(r,θ)=… がある一覧では、座標の名前のある行も
    let moved = src.lines().any(|l| l.trim_start().starts_with(['x', 'y', 'z']) && l.split_once('=').is_some_and(|(h, _)| h.contains('(') && h.contains(',')));
    let about = |l: &str| about(l) || moved && l.contains(['x', 'y', 'z']);
    if crate::complex_rows::busy() || !rows.iter().any(|r| about(r)) {
        return Ok(None);
    }
    // 名前の無いグラフ z=xy の曲率は、関数の行を足して読む
    let graph = rows.iter().find_map(|r| surfaces::graph(r, src));
    let wide = graph.map(|l| format!("{src}\n{l}"));
    let src = wide.as_deref().unwrap_or(src);
    let mut out = Opened { src: src.to_string(), notes: Vec::new(), uses: Vec::new() };
    let mut changed = wide.is_some();
    for (k, r) in rows.iter_mut().enumerate() {
        let old = r.trim().to_string();
        if !about(&old) {
            continue;
        }
        let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && *l != old).collect();
        let mut sheet = Sheet { page: Page { lines, params }, scope: Vec::new(), notes: Vec::new(), whole: true };
        // 点 A・B の間のベクトルは、先に B − A に
        let joined = wholes::joined(&sheet, &old);
        let Some(new) = sheet.walk(joined.as_deref().unwrap_or(&old))?.or(joined) else { continue };
        // 定義の中だけにあるスライダーも（計算した答えの行には式が残らないので、数えないと、動かしても前の値の答えが残る）
        out.uses.extend(sheet.reached(&old).into_iter().filter(|n| sheet.page.taken(n)));
        out.notes.extend(sheet.notes.iter().map(|n| (k, n.clone())));
        // 計算した答えには、使ったスライダーの値を書く
        let new = match new.strip_prefix(VERDICT) {
            Some(t) => crate::complex_rows::said(format!("{}{}（{}）", if t.starts_with('T') { "成り立つ（真）" } else { "成り立たない（偽）" }, sheet.sliders(&old), &t[1..]), String::new()),
            None => new,
        };
        out.src = out.src.lines().map(|l| if l.trim() == old { new.as_str() } else { l }).collect::<Vec<_>>().join("\n");
        *r = new;
        changed = true;
    }
    Ok(changed.then_some(out))
}

impl Sheet<'_> {
    /// 行の名前と、その定義をたどって出てくる名前
    fn reached(&self, line: &str) -> Vec<String> {
        let mut names = Scan::new(line).map(|s| s.names()).unwrap_or_default();
        let mut k = 0;
        while k < names.len() {
            let more = self.page.lines.iter().filter(|l| l.split_once('=').is_some_and(|(h, _)| Scan::new(h).and_then(|s| s.names().first().cloned()).as_ref() == Some(&names[k])));
            let found: Vec<String> = more.filter_map(|l| Scan::new(l)).flat_map(|s| s.names()).collect();
            found.into_iter().for_each(|n| if !names.contains(&n) { names.push(n) });
            k += 1;
        }
        names
    }

    /// 行と、行が使う定義の中のスライダー「（k = 2 のとき）」
    fn sliders(&self, line: &str) -> String {
        let when: Vec<String> = self.reached(line).iter().filter_map(|n| self.page.params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), v.re))).collect();
        if when.is_empty() { String::new() } else { format!("（{} のとき）", when.join("、")) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endings() {
        assert_eq!(ending(" 対称行列である"), ("対称行列".into(), false));
        assert_eq!(ending(" 対称行列ではない。"), ("対称行列".into(), true));
        assert_eq!(ending("直交しない"), ("直交する".into(), true));
        // 値の否定は、値の側で
        assert_eq!(ending(" 0 でない"), ("0 でない".into(), false));
    }

    #[test]
    fn lists() {
        assert_eq!(listed("2 つのベクトル {vec_a} と {vec_b}"), ["{vec_a}", "{vec_b}"]);
        assert_eq!(listed("v_1,…,v_4"), ["v_1", "v_2", "v_3", "v_4"]);
        assert_eq!(listed("(1,0),(1,1)"), ["(1,0)", "(1,1)"]);
        assert_eq!(listed("3 点 A,B,C"), ["A", "B", "C"]);
    }

    #[test]
    fn ranges() {
        assert_eq!(Sheet::kind_in("M_2(ℝ)"), Kind::Matrix(2, 2));
        assert_eq!(Sheet::kind_in("ℝ^(2×3)"), Kind::Matrix(2, 3));
        assert_eq!(Sheet::kind_in("[-∞,∞]×[-∞,∞]"), Kind::Vector(2));
        assert_eq!(Sheet::kind_in(""), Kind::Number);
    }
}
