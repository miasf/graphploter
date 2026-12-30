//! ベクトルと写像の言葉を、定義の式に。
//!
//! | 言葉 | 定義 |
//! |---|---|
//! | $v_1,\dots,v_n$ は一次独立（線形独立・線型独立） | $\forall c_1,\dots,c_n\ (\sum c_iv_i=0\Rightarrow c_1=\dots=c_n=0)$ |
//! | 一次従属 | $\exists c_1,\dots,c_n\ ((c_1\ne0\lor\dots\lor c_n\ne0)\land\sum c_iv_i=0)$ |
//! | $V$ を生成する（張る） | $\forall x\in V\ \exists c_1,\dots,c_n\ x=\sum c_iv_i$ |
//! | $V$ の基底 | 一次独立で、$V$ を生成する（$V$ が $\mathbb R^n$ でなければ、$v_i\in V$ も） |
//! | $a$ と $b$ は直交する・平行 | $a\cdot b=0$・$a\ne0\land b\ne0\land\exists k\ b=ka$ |
//! | 正規直交系・直交系 | $v_i\cdot v_j=0\ (i\ne j)$ と、$v_i\cdot v_i=1$・$v_i\ne0$ |
//! | $W$ は $V$ の部分空間 | $0\in W\land\forall u,v\in W\ u+v\in W\land\forall c\ \forall u\in W\ cu\in W$（$V\neq\mathbb R^n$ なら $W\subseteq V$ も） |
//! | $f$ は線形写像 | $\forall u,v\ f(u+v)=f(u)+f(v)\land\forall c\ \forall u\ f(cu)=cf(u)$ |
//! | $B$ は双線形 | 2 つの引数のそれぞれで線形 |
//!
//! 関数の組（$\sin x,\cos x$）の一次独立は、$\sum c_if_i(x)=0$ が**どの $x$ でも**成り立つときの話として書く。

use super::*;

const INDEPENDENT: [&str; 10] = ["一次独立", "1次独立", "線形独立", "線型独立", "一次独立なベクトル", "独立なベクトル", "linearlyindependent", "linearlyindependentvectors", "一次独立系", "線形独立系"];
const DEPENDENT: [&str; 7] = ["一次従属", "1次従属", "線形従属", "線型従属", "linearlydependent", "一次従属なベクトル", "線形従属系"];
const ORTHOGONAL: [&str; 9] = ["直交する", "直交", "垂直", "垂直に交わる", "直交するベクトル", "垂直なベクトル", "orthogonal", "perpendicular", "垂直である"];
const PARALLEL: [&str; 5] = ["平行", "平行なベクトル", "平行なベクトルの組", "parallel", "平行である"];
const ORTHONORMAL: [&str; 6] = ["正規直交系", "正規直交", "正規直交系をなす", "orthonormal", "orthonormalset", "正規直交系である"];
const ORTHOGONAL_SET: [&str; 4] = ["直交系", "直交系をなす", "orthogonalset", "orthogonalsystem"];
const LINEAR: [&str; 22] = [
    "線形写像", "線型写像", "線形", "線型", "線形変換", "線型変換", "一次変換", "1次変換", "一次写像", "線形作用素", "線型作用素", "線形汎関数", "線型汎関数", "線形な写像", "線形な関数", "線形性をもつ", "linear", "linearmap", "lineartransformation", "linearoperator", "linearfunctional", "linearfunction",
];
const BILINEAR: [&str; 9] = ["双線形", "双線型", "双線形写像", "双線型写像", "双線形形式", "双線型形式", "双線形性をもつ", "bilinear", "bilinearform"];

/// 並びと、その元の種類
struct Items {
    texts: Vec<String>,
    kinds: Vec<Kind>,
}

/// 主語の並び: `v_1, v_2`・`⦃(1,0),(1,1)⦄`・並べて決めた集合 `B`・行列の列
fn items(sheet: &Sheet, subject: &str) -> Items {
    let mut texts = columns(sheet, subject).unwrap_or_else(|| listed(subject));
    if let [one] = texts.as_slice() {
        let set = name_of(one).filter(|n| sheet.bound(n).is_none()).and_then(|n| sheet.row(&n)).unwrap_or_else(|| bare(one).to_string());
        let inner = braced(&set).filter(|i| outside(i, |c| c == '∣').is_empty()).map(|i| split(i, |c| c == ',').iter().map(|x| x.to_string()).collect::<Vec<_>>());
        // 名前の組 (v_1, v_2)
        let tuple = (one.starts_with('(') && matching(one) == Some(one.len() - 1)).then(|| split(&one[1..one.len() - 1], |c| c == ',').iter().map(|x| x.to_string()).collect::<Vec<_>>());
        let tuple = tuple.filter(|v| v.len() > 1 && v.iter().all(|x| matches!(sheet.kind(x), Kind::Vector(_))));
        if let Some(v) = inner.or(tuple) {
            texts = v;
        }
    }
    // 座標と同じ名前 x=(1,2) は、式の中では座標と読まれるので、行の組に
    let own = |t: &String| match t.as_str() {
        "x" | "y" | "z" if sheet.bound(t).is_none() => sheet.row(t).unwrap_or_else(|| t.clone()),
        _ => sheet.placed(t),
    };
    let texts: Vec<String> = texts.iter().map(own).collect();
    let kinds = texts.iter().map(|t| sheet.kind(t)).collect();
    Items { texts, kinds }
}

/// 「A の列ベクトル」「A の行」
fn columns(sheet: &Sheet, subject: &str) -> Option<Vec<String>> {
    let (m, by_row) = cut(subject, &["の列ベクトル", "の列", "の列ベクトルの組"]).map(|m| (m, false)).or_else(|| cut(subject, &["の行ベクトル", "の行"]).map(|m| (m, true)))?;
    let m = unlabelled(m);
    let Kind::Matrix(r, c) = sheet.kind(m) else { return None };
    let n = if by_row { r } else { c };
    let of = if by_row { format!("({}^(T))", wrap(m)) } else { wrap(m) };
    Some((0..n).map(|k| format!("{of}*({})", (0..n).map(|j| if j == k { "1" } else { "0" }).collect::<Vec<_>>().join(","))).collect())
}

impl Items {
    fn all(&self, f: impl Fn(&Kind) -> bool) -> bool {
        !self.kinds.is_empty() && self.kinds.iter().all(f)
    }

    fn vectors(&self) -> bool {
        self.all(|k| matches!(k, Kind::Vector(_)))
    }

    fn sets(&self) -> bool {
        self.all(|k| *k == Kind::Set)
    }

    fn refs(&self) -> Vec<&str> {
        self.texts.iter().map(String::as_str).collect()
    }

    fn shown(&self) -> Vec<String> {
        self.texts.iter().map(|t| show(t)).collect()
    }

    /// 決まっていない名前があれば、決める行を頼む
    fn known(&self, sheet: &Sheet) -> Result<(), String> {
        self.texts.iter().try_for_each(|t| sheet.known(t, "(1, 2)"))
    }
}

/// `c_1*v_1+c_2*v_2`
fn combination(c: &[String], v: &[String]) -> String {
    c.iter().zip(v).map(|(c, v)| format!("{c}*{}", wrap(v))).collect::<Vec<_>>().join("+")
}

fn quantified(some: bool, names: &[String], range: &str) -> String {
    names.iter().map(|n| format!("@{}({n}{range}) ", if some { "exists" } else { "forall" })).collect()
}

/// 関数の並びなら、どの x でもの等式に（式の文と、動く文字）
fn functions(sheet: &Sheet, v: &Items) -> Option<(Vec<String>, Vec<String>)> {
    let free: Vec<String> = v.kinds.iter().filter_map(|k| if let Kind::Function(f) = k { Some(f.clone()) } else { None }).max_by_key(Vec::len)?;
    let all = v.kinds.iter().all(|k| *k == Kind::Number || matches!(k, Kind::Function(f) if f.iter().all(|x| free.contains(x))));
    let texts = v.texts.iter().map(|t| match name_of(t).and_then(|n| sheet.page.function(&n).map(|f| (n, f.0))) {
        Some((n, args)) => format!("{}({})", crate::views::written(&n), args.join(",")),
        None => t.clone(),
    });
    (all && free.len() <= 3 && free.iter().all(|v| matches!(v.as_str(), "x" | "y" | "z" | "t") || v_named(sheet, v))).then(|| (texts.collect(), free))
}

/// 決めた関数の引数の文字か
fn v_named(sheet: &Sheet, v: &str) -> bool {
    sheet.page.lines.iter().filter_map(|l| crate::parser::definition_head(&format!("{}=0", l.split_once('=')?.0))).any(|(_, args)| args.iter().any(|a| a == v))
}

/// 一次独立・一次従属の文
fn independence(sheet: &mut Sheet, v: &Items, yes: bool) -> Result<String, String> {
    let c = sheet.coefficients(v.texts.len(), &v.refs())?;
    let complex = v.texts.iter().any(|t| sheet.complex(t));
    // 複素数の成分があれば、係数も複素数。並べた行列の階数で
    if complex && v.vectors() {
        let rows: Option<Vec<String>> = v.texts.iter().map(|t| {
            let r = name_of(t).and_then(|n| sheet.row(&n)).unwrap_or_else(|| t.clone());
            r.strip_prefix('(').and_then(|r| r.strip_suffix(')')).map(str::to_string)
        }).collect();
        let Some(rows) = rows else { return Err("複素数の成分をもつベクトルは、(1, i) のように成分を並べた行で決めてください".into()) };
        let n = rows.len();
        sheet.by(format!("すべては 0 でない複素数の係数で一次結合が 0 になるものが{}（並べた行列の階数が {n}{} と同じ）", if yes { "無い" } else { "ある" }, if yes { "" } else { " より小さいこと" }));
        return Ok(format!("@rank ⟦{}⟧{}{n}", rows.join(";"), if yes { "=" } else { "<" }));
    }
    let range = if complex { "∈ℂ" } else { "" };
    let (sum, said) = match functions(sheet, v) {
        Some((texts, free)) => (format!("({}{}=0)", quantified(false, &free, ""), combination(&c, &texts)), format!("どの {} でも ", free.join(", "))),
        None => (format!("{}=0", combination(&c, &v.texts)), String::new()),
    };
    let shown = c.iter().zip(v.shown()).map(|(c, v)| format!("{} {v}", crate::expand::screen_name(c))).collect::<Vec<_>>().join(" + ");
    let names = c.iter().map(|c| crate::expand::screen_name(c)).collect::<Vec<_>>();
    if yes {
        sheet.by(format!("∀{} ({said}{shown} = 0 ⇒ {} = 0)", names.join(", "), names.join(" = ")));
        let zero = c.iter().map(|c| format!("{c}=0")).collect::<Vec<_>>().join("∧");
        return Ok(format!("{}{sum}⇒{zero}", quantified(false, &c, range)));
    }
    sheet.by(format!("すべては 0 でない {} で、{said}{shown} = 0 となるものがある", names.join(", ")));
    let some = c.iter().map(|c| format!("{c}≠0")).collect::<Vec<_>>().join("∨");
    Ok(format!("{}({some})∧{sum}", quantified(true, &c, range)))
}

/// 「V のどの元も一次結合」の文
fn spanning(sheet: &mut Sheet, v: &Items, space: &str) -> Result<String, String> {
    let c = sheet.coefficients(v.texts.len(), &v.refs())?;
    let x = sheet.fresh(&["x", "u", "w", "z", "y"], 1, &v.refs())?.remove(0);
    Ok(format!("@forall({x}∈{space}) {}{x}={}", quantified(true, &c, ""), combination(&c, &v.texts)))
}

/// 空間の文と、$\mathbb R^n$ なら次元
fn space(sheet: &Sheet, text: &str) -> Option<(String, Option<usize>)> {
    let t = unlabelled(text);
    if let Some(e) = tight(t).strip_prefix("ℝ^") {
        let n = e.trim_matches(['(', ')']).parse().ok()?;
        return Some((format!("ℝ^({n})"), Some(n)));
    }
    if tight(t) == "ℝ" {
        return Some(("ℝ".into(), Some(1)));
    }
    (sheet.kind(t) == Kind::Set).then(|| (t.to_string(), None))
}

/// 組どうしの内積の条件
fn pairwise(v: &Items) -> Vec<String> {
    let n = v.texts.len();
    (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).map(|(i, j)| format!("{}*{}=0", wrap(&v.texts[i]), wrap(&v.texts[j]))).collect()
}

fn joined(parts: Vec<String>) -> String {
    if parts.len() == 1 { parts.into_iter().next().unwrap_or_default() } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }
}

fn basis(sheet: &mut Sheet, s: &Said, word: &str) -> Text {
    // 「ℝ^2 の基底」・is a basis of ℝ^2
    let english = s.rest.trim_start_matches(['a', ' ']).strip_prefix("basis").map(|r| r.trim().strip_prefix("of").or_else(|| r.trim().strip_prefix("for")).unwrap_or(r).trim());
    let of_space = english.filter(|r| !r.is_empty()).map(|r| format!("{r} の"));
    let Some(rest) = of_space.as_deref().or_else(|| cut(&s.rest, &[word])) else { return Ok(None) };
    let orthonormal = cut(rest, &["正規直交"]);
    let rest = orthonormal.unwrap_or(rest);
    let v = items(sheet, s.subject);
    if v.texts.is_empty() || !clean(s.subject.replace(JAPANESE, "").as_str()) {
        return Ok(None);
    }
    v.known(sheet)?;
    let place = match of(rest) {
        Some(p) => match space(sheet, p) {
            Some(x) => x,
            None => return Ok(None),
        },
        None if rest.trim().is_empty() => match v.kinds.first() {
            Some(Kind::Vector(n)) => (format!("ℝ^({n})"), Some(*n)),
            _ => return Ok(None),
        },
        None => return Ok(None),
    };
    if !v.vectors() {
        return Ok(None);
    }
    // 成分の数が違えば、そもそも元でない
    if let (Some(n), Some(Kind::Vector(m))) = (place.1, v.kinds.iter().find(|k| **k != Kind::Vector(place.1.unwrap_or(0)))) {
        return sheet.verdict(false, &format!("成分が {m} 個のベクトルは、ℝ^{n} の元ではありません")).map(Some);
    }
    if orthonormal.is_some() {
        real(sheet, &v)?;
    }
    let notes = sheet.notes.len();
    let mut parts = if orthonormal.is_some() { let mut p = pairwise(&v); p.extend(v.texts.iter().map(|t| format!("{0}*{0}=1", wrap(t)))); p } else { vec![independence(sheet, &v, true)?] };
    sheet.notes.truncate(notes);
    parts.push(spanning(sheet, &v, &place.0)?);
    if place.1.is_none() {
        parts.extend(v.texts.iter().map(|t| format!("{}∈{}", wrap(t), place.0)));
    }
    let first = if orthonormal.is_some() { "どの 2 つも内積が 0、長さが 1" } else { "一次独立" };
    sheet.by(format!("{first}で、{} のどの元も {} の一次結合", place.1.map_or_else(|| show(&place.0), |n| format!("ℝ^{n}")), v.shown().join(", ")));
    Ok(Some(joined(parts)))
}

/// 部分空間
fn subspace(sheet: &mut Sheet, s: &Said) -> Text {
    let Some(rest) = cut(&s.rest, &["線形部分空間", "線型部分空間", "部分ベクトル空間", "部分空間"]).or_else(|| s.word.strip_prefix("asubspace").or_else(|| s.word.strip_prefix("alinearsubspace"))) else { return Ok(None) };
    let w = unlabelled(s.subject);
    let of_space = of(rest).or_else(|| rest.strip_prefix("of")).map(str::trim).unwrap_or("");
    if !rest.is_empty() && of_space.is_empty() || !clean(w) {
        return Ok(None);
    }
    sheet.known(w, "{(x, y) ∣ …}")?;
    let text = name_of(w).and_then(|n| sheet.row(&n)).unwrap_or_else(|| bare(w).to_string());
    // ℂⁿ の部分空間は、複素の零点の集合の行（[`crate::varieties`]）が答える
    if of_space.trim_start().starts_with("ℂ^") && space(sheet, of_space).is_none() {
        return Ok(None);
    }
    let place = if of_space.is_empty() { None } else { Some(space(sheet, of_space).ok_or_else(|| format!("{} がどんな空間かを読めません（ℝ^2 のように書くか、集合の行で決めてください）", show(of_space)))?) };
    // 核は、かけて 0 になるベクトルの全部
    if let Some(m) = text.strip_prefix("@ker").map(str::trim) {
        let Kind::Matrix(_, n) = sheet.kind(m) else { return Ok(None) };
        let l = sheet.fresh(&["u", "v", "c", "s", "t", "p", "q"], 3, &[m])?;
        let (u, v, c, m) = (&l[0], &l[1], &l[2], wrap(m));
        sheet.by(format!("0 が入り、和と定数倍で閉じている（核の元は {} をかけて 0 になるベクトル）", show(&m)));
        if place.as_ref().and_then(|p| p.1).is_some_and(|k| k != n) {
            return sheet.verdict(false, &format!("元は成分が {n} 個のベクトルなので、書いてある空間に入りません")).map(Some);
        }
        return Ok(Some(format!("(@forall({u}∈ℝ^({n})) @forall({v}∈ℝ^({n})) ({m}*{u}=0∧{m}*{v}=0)⇒{m}*({u}+{v})=0)∧(@forall({c}) @forall({u}∈ℝ^({n})) {m}*{u}=0⇒{m}*({c}*{u})=0)")));
    }
    let n = braced(&text)
        .and_then(|i| outside(i, |c| c == '∣').first().map(|k| i[..k.0].trim().to_string()))
        .map(|p| if p.starts_with('(') && matching(&p) == Some(p.len() - 1) { split(&p[1..p.len() - 1], |c| c == ',').len() } else { place.as_ref().and_then(|p| p.1).unwrap_or(1) })
        .or_else(|| text.strip_prefix("@span").and_then(|r| r.trim().strip_prefix('(')).and_then(|r| split(r.strip_suffix(')')?, |c| c == ',').first().map(|t| sheet.kind(t)))
            .and_then(|k| if let Kind::Vector(n) = k { Some(n) } else { None }))
        .or_else(|| place.as_ref().and_then(|p| p.1));
    let Some(n) = n else { return Err(format!("{} がどんな集合かを読めません（{{(x, y) ∣ …}} の形で決めてください）", show(w))) };
    if let Some(m) = place.as_ref().and_then(|p| p.1).filter(|m| *m != n) {
        return sheet.verdict(false, &format!("元は成分が {n} 個の組なので、ℝ^{m} に入りません")).map(Some);
    }
    let l = sheet.fresh(&["u", "v", "c", "s", "t", "p", "q", "a", "b"], 3, &[&text])?;
    let (u, v, c, w) = (&l[0], &l[1], &l[2], wrap(w));
    let zero = if n == 1 { "0".to_string() } else { format!("({})", vec!["0"; n].join(",")) };
    let mut out = format!("({zero}∈{w})∧(@forall({u}∈{w}) @forall({v}∈{w}) {u}+{v}∈{w})∧(@forall({c}) @forall({u}∈{w}) {c}*{u}∈{w})");
    let name = show(&w);
    let mut by = format!("0 ∈ {name}、∀{u}, {v} ∈ {name} ({u} + {v} ∈ {name})、∀{c} ∀{u} ∈ {name} ({c}{u} ∈ {name})");
    if let Some((v, None)) = &place {
        out = format!("({w}⊆{v})∧{out}");
        by = format!("{name} ⊆ {}、{by}", show(v));
    }
    sheet.by(by);
    Ok(Some(out))
}

/// 写像の引数の動く範囲（1 つの引数なら、行列をかけて値の決まる大きさを探す）
fn domain(sheet: &Sheet, f: &str) -> Option<usize> {
    let (args, _) = sheet.page.function(f)?;
    if args.len() > 1 {
        return Some(args.len());
    }
    let declared = sheet.page.lines.iter().find_map(|l| {
        let (g, sides) = l.split_once(':')?;
        let (x, _) = sides.split_once('→')?;
        (name_of(g)? == f && !x.contains('=')).then(|| tight(x))
    });
    if let Some(x) = declared {
        return match Sheet::kind_in(&x) {
            Kind::Vector(n) => Some(n),
            _ => (x == "ℝ" || x == "[-∞,∞]").then_some(1),
        };
    }
    let written = crate::views::written(f);
    (1..=6).find(|n| {
        let at = if *n == 1 { "1".to_string() } else { format!("({})", (1..=*n).map(|k| k.to_string()).collect::<Vec<_>>().join(",")) };
        matches!(sheet.kind(&format!("{written}({at})")), Kind::Number | Kind::Vector(_))
    })
}

fn linear(sheet: &mut Sheet, s: &Said) -> Text {
    let head = unlabelled(s.subject);
    let Some(f) = name_of(head.split_once('(').map_or(head, |(f, _)| f)) else { return Ok(None) };
    // 決めていない名前・性質の行で決めた写像は、ほかの段（axioms.rs）へ
    if sheet.page.function(&f).is_none() {
        let any = sheet.page.lines.iter().any(|l| Scan::new(l).is_some_and(|s| s.names().contains(&f)));
        return if any { Ok(None) } else { Err(format!("{0} が決まっていません（{0}(x, y) = … の行を足してください）", crate::expand::screen_name(&f))) };
    }
    let Some(n) = domain(sheet, &f) else { return Err(format!("{0} の引数が何次元のベクトルかを読めません（{0}: ℝ^2 → ℝ^2 の行を足してください）", crate::expand::screen_name(&f))) };
    let l = sheet.fresh(&["u", "v", "c", "s", "t", "p", "q", "a", "b"], 3, &[&f])?;
    let (u, v, c, g) = (&l[0], &l[1], &l[2], crate::views::written(&f));
    let range = if n == 1 { String::new() } else { format!("∈ℝ^({n})") };
    let name = crate::expand::screen_name(&f);
    sheet.by(format!("∀{u}, {v} {name}({u} + {v}) = {name}({u}) + {name}({v})、∀{c} ∀{u} {name}({c}{u}) = {c}{name}({u})"));
    Ok(Some(format!("(@forall({u}{range}) @forall({v}{range}) {g}({u}+{v})={g}({u})+{g}({v}))∧(@forall({c}) @forall({u}{range}) {g}({c}*{u})={c}*{g}({u}))")))
}

/// 2 つの引数の大きさ（`B((a,b),(c,d))=…`・`B(x,y)=x·Ay`）
fn slots(sheet: &Sheet, f: &str) -> Option<[usize; 2]> {
    let head = sheet.page.lines.iter().find_map(|l| {
        let (h, _) = l.split_once('=')?;
        let h = h.trim().strip_suffix(')')?;
        let (g, inner) = h.split_once('(')?;
        (name_of(g)? == f).then(|| inner.to_string())
    })?;
    let args = split(&head, |c| c == ',');
    let [a, b] = args[..] else { return None };
    if a.starts_with('(') && b.starts_with('(') {
        return Some([a, b].map(|t| split(&t[1..t.len() - 1], |c| c == ',').len()));
    }
    let at = |n: usize| if n == 1 { "2".to_string() } else { format!("({})", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(",")) };
    let g = crate::views::written(f);
    (1..=4).flat_map(|n| std::iter::once((n, n)).chain((1..=4).filter(move |m| *m != n).map(move |m| (n, m)))).find(|(n, m)| matches!(sheet.kind(&format!("{g}({},{})", at(*n), at(*m))), Kind::Number)).map(|(n, m)| [n, m])
}

fn bilinear(sheet: &mut Sheet, s: &Said, symmetric: Option<bool>) -> Text {
    let head = unlabelled(s.subject);
    let Some(f) = name_of(head.split_once('(').map_or(head, |(f, _)| f)) else { return Ok(None) };
    let Some([n, m]) = slots(sheet, &f) else { return Ok(None) };
    let l = sheet.fresh(&["u", "v", "w", "c", "s", "t", "p", "q", "a", "b"], 4, &[&f])?;
    let (u, v, w, c, g) = (&l[0], &l[1], &l[2], &l[3], crate::views::written(&f));
    let r = |n: usize| if n == 1 { String::new() } else { format!("∈ℝ^({n})") };
    let (a, b) = (r(n), r(m));
    let name = crate::expand::screen_name(&f);
    let mut parts = vec![
        format!("@forall({u}{a}) @forall({v}{a}) @forall({w}{b}) {g}({u}+{v},{w})={g}({u},{w})+{g}({v},{w})"),
        format!("@forall({u}{a}) @forall({v}{b}) @forall({w}{b}) {g}({u},{v}+{w})={g}({u},{v})+{g}({u},{w})"),
        format!("@forall({c}) @forall({u}{a}) @forall({w}{b}) {g}({c}*{u},{w})={c}*{g}({u},{w})"),
        format!("@forall({c}) @forall({u}{a}) @forall({w}{b}) {g}({u},{c}*{w})={c}*{g}({u},{w})"),
    ];
    let mut by = format!("{name} は、2 つの引数のそれぞれで、和を和に、定数倍を定数倍に移す");
    if let Some(sym) = symmetric {
        let sign = if sym { "" } else { "-" };
        parts.push(format!("@forall({u}{a}) @forall({w}{a}) {g}({u},{w})={sign}{g}({w},{u})"));
        by = format!("{by}。{name}({u}, {w}) = {}{name}({w}, {u})", if sym { "" } else { "−" });
    }
    sheet.by(by);
    Ok(Some(joined(parts)))
}

/// 2 つのベクトルの平行
pub(super) fn parallel(sheet: &mut Sheet, a: &str, b: &str) -> Result<String, String> {
    let k = sheet.fresh(&["k", "s", "t", "c", "p", "q"], 1, &[a, b])?.remove(0);
    sheet.by(format!("どちらも 0 でなく、{} = {k}{} となる数 {k} がある", show(b), show(a)));
    Ok(format!("({}≠0)∧({}≠0)∧(@exists({k}) {}={k}*{})", wrap(a), wrap(b), wrap(b), wrap(a)))
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    let word = s.word.as_str();
    if is(word, &INDEPENDENT) || is(word, &DEPENDENT) {
        let v = items(sheet, s.subject);
        if v.texts.is_empty() {
            return Ok(None);
        }
        v.known(sheet)?;
        return if v.kinds.iter().any(|k| matches!(k, Kind::Set | Kind::Unknown)) { Ok(None) } else { independence(sheet, &v, is(word, &INDEPENDENT)).map(Some) };
    }
    for w in ["基底をなす", "基底", "basis"] {
        if s.word.ends_with(w) || w == "basis" && s.word.trim_start_matches('a').starts_with(w) {
            if let Some(x) = basis(sheet, s, w)? {
                return Ok(Some(x));
            }
        }
    }
    if let Some(of_space) = ["を生成する", "を張る", "の生成系"].iter().find_map(|w| cut(&s.rest, &[w])).or_else(|| s.word.strip_prefix("span")) {
        let v = items(sheet, s.subject);
        let Some((place, n)) = space(sheet, of_space) else { return Ok(None) };
        if !v.vectors() {
            return Ok(None);
        }
        let text = spanning(sheet, &v, &place)?;
        sheet.by(format!("{} のどの元も {} の一次結合", n.map_or_else(|| show(&place), |n| format!("ℝ^{n}")), v.shown().join(", ")));
        return Ok(Some(text));
    }
    if is(word, &ORTHONORMAL) || is(word, &ORTHOGONAL_SET) {
        let v = items(sheet, s.subject);
        v.known(sheet)?;
        if !v.vectors() {
            return Ok(None);
        }
        real(sheet, &v)?;
        let unit = is(word, &ORTHONORMAL);
        let mut parts = pairwise(&v);
        parts.extend(v.texts.iter().map(|t| if unit { format!("{0}*{0}=1", wrap(t)) } else { format!("{}≠0", wrap(t)) }));
        sheet.by(format!("どの 2 つも内積が 0 で、{}", if unit { "どれも長さが 1" } else { "どれも 0 でない" }));
        return Ok(Some(joined(parts)));
    }
    if is(word, &ORTHOGONAL) || is(word, &PARALLEL) {
        let mut v = items(sheet, s.subject);
        // 「a は b に平行」「a は b と直交する」
        if v.texts.len() < 2 {
            return Ok(None);
        }
        v.known(sheet)?;
        if v.sets() {
            return things::lines(sheet, &v.texts, is(word, &PARALLEL));
        }
        if !v.vectors() {
            return Ok(None);
        }
        if is(word, &PARALLEL) {
            let first = v.texts.remove(0);
            let parts = v.texts.iter().map(|b| parallel(sheet, &first, b)).collect::<Result<Vec<_>, _>>()?;
            return Ok(Some(joined(parts)));
        }
        real(sheet, &v)?;
        let shown = v.shown();
        sheet.by(if let [a, b] = shown.as_slice() { format!("{a} · {b} = 0") } else { "どの 2 つも内積が 0".into() });
        return Ok(Some(joined(pairwise(&v))));
    }
    // 「a は b に平行」「ℓ は m に垂直」
    if let Some((b, w)) = split_once_any(&s.rest, &["に", "と"]) {
        let (across, along) = (is(&tight(w), &ORTHOGONAL), is(&tight(w), &PARALLEL));
        if (across || along) && !listed(b).is_empty() && clean(unlabelled(s.subject)) {
            // 「u は a, b と直交する」は、u と a・u と b（a と b のことは言っていない）
            let mut parts = Vec::new();
            for b in listed(b) {
                let pair = format!("{},{b}", unlabelled(s.subject));
                let Some(x) = read(sheet, &Said { subject: &pair, rest: w.trim().to_string(), word: tight(w), no: false })? else { return Ok(None) };
                parts.push(x);
            }
            return Ok(if parts.is_empty() { None } else { Some(joined(parts)) });
        }
        if ["の一次結合", "の線形結合", "の線型結合", "の1次結合"].iter().any(|t| s.word.ends_with(t)) {
            return combined(sheet, s);
        }
    }
    if ["の一次結合", "の線形結合", "の線型結合", "の1次結合", "の定数倍", "のスカラー倍", "の実数倍"].iter().any(|t| s.word.ends_with(t)) {
        return combined(sheet, s);
    }
    if s.word.ends_with("部分空間") || s.word.contains("subspace") {
        return subspace(sheet, s);
    }
    if is(word, &LINEAR) {
        return linear(sheet, s);
    }
    if is(word, &BILINEAR) {
        return bilinear(sheet, s, None);
    }
    for (tail, sym) in [("対称", true), ("交代", false), ("反対称", false)] {
        if word.strip_prefix(tail).is_some_and(|w| is(w, &BILINEAR)) {
            return bilinear(sheet, s, Some(sym));
        }
    }
    Ok(None)
}

fn split_once_any<'a>(t: &'a str, by: &[&str]) -> Option<(&'a str, &'a str)> {
    by.iter().find_map(|b| t.rsplit_once(b))
}

/// 成分が複素数のベクトルの内積は、書き方が 2 通りあるので、式で書いてもらう
fn real(sheet: &Sheet, v: &Items) -> Result<(), String> {
    match v.texts.iter().find(|t| sheet.complex(t)) {
        Some(t) => Err(format!("{} の成分に虚数単位があります。複素数のベクトルの直交は、使う内積（どちらを共役にするか）を、式で書いてください", show(t))),
        None => Ok(()),
    }
}

/// 一次結合・定数倍
fn combined(sheet: &mut Sheet, s: &Said) -> Text {
    let Some(rest) = cut(&s.rest, &["の一次結合", "の線形結合", "の線型結合", "の1次結合", "の定数倍", "のスカラー倍", "の実数倍"]) else { return Ok(None) };
    let v = items(sheet, rest);
    let x = unlabelled(s.subject);
    if v.texts.is_empty() || !clean(x) {
        return Ok(None);
    }
    v.known(sheet)?;
    sheet.known(x, "(1, 2)")?;
    let mut avoid = v.refs();
    avoid.push(x);
    let c = sheet.coefficients(v.texts.len(), &avoid)?;
    let shown = c.iter().zip(v.shown()).map(|(c, v)| format!("{} {v}", crate::expand::screen_name(c))).collect::<Vec<_>>().join(" + ");
    sheet.by(format!("∃{} {} = {shown}", c.iter().map(|c| crate::expand::screen_name(c)).collect::<Vec<_>>().join(", "), show(x)));
    let sum = combination(&c, &v.texts);
    Ok(Some(match v.kinds.iter().any(|k| matches!(k, Kind::Function(_))) {
        true => return Ok(None),
        false => format!("{}{}={sum}", quantified(true, &c, ""), wrap(x)),
    }))
}
