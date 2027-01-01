//! 図形・確率・関係・整数の言葉を、定義の式に。
//!
//! | 言葉 | 定義 |
//! |---|---|
//! | $P$ は $C$ の上にある（$C$ は集合の行か、方程式） | $P\in C$ |
//! | 3 点は一直線上にある・4 点は同じ平面の上にある | $C-A=t(B-A)$ となる $t$・$\det(B-A,C-A,D-A)=0$ |
//! | 直線 $\ell$ と $m$ は平行 | $\ell$ の 2 点の差だけ、$m$ の点をずらしても $m$ の点（重なる直線も平行とする） |
//! | 直線 $\ell$ と $m$ は垂直 | $\ell$ の 2 点の差と、$m$ の 2 点の差の内積が 0（平面どうしは、法線の内積が 0） |
//! | 事象 $A$ と $B$ は独立 | $P(A\cap B)=P(A)P(B)$（確率変数なら $X\perp Y$） |
//! | 集合 $A$ と $B$ は互いに素・事象は排反 | $A\cap B=\varnothing$ |
//! | $R$ は $X$ 上の同値関係 | 反射律・対称律・推移律 |
//! | $R$ は $X$ 上の半順序・全順序 | 反射律・反対称律・推移律（全順序は、どの 2 つも比べられる） |
//! | $n$ は偶数・奇数・素数・平方数 | $2\mid n$・$2\nmid n$・$n\in\mathbb P$・$\exists k\in\mathbb Z\ n=k^2$ |

use super::*;

/// 曲線・直線: 集合の行の名前はそのまま、方程式 `y=2x+1` は `⦃(x,y)∣y=2x+1⦄`、関数 f は、そのグラフ
fn curve(sheet: &Sheet, t: &str) -> Option<String> {
    let graph = cut(t, &["のグラフ"]);
    let t = unlabelled(graph.unwrap_or(t));
    if !clean(t) {
        return None;
    }
    if outside(t, |c| c == '=').len() == 1 && !t.contains(['<', '>', '∈']) {
        let names = Scan::new(t)?.names();
        let point = if names.iter().any(|n| n == "z") { "(x,y,z)" } else { "(x,y)" };
        return names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z")).then(|| format!("⦃{point}∣{t}⦄"));
    }
    if sheet.kind(t) == Kind::Set {
        return Some(t.to_string());
    }
    let f = name_of(t.split_once('(').map_or(t, |(f, _)| f))?;
    let (args, _) = sheet.page.function(&f)?;
    let g = crate::views::written(&f);
    match args.len() {
        1 => Some(format!("⦃(x,y)∣y={g}(x)⦄")),
        2 => Some(format!("⦃(x,y,z)∣z={g}(x,y)⦄")),
        _ => None,
    }
}

/// 集合の条件の、等式の数と、座標の文字
fn equations(sheet: &Sheet, set: &str) -> Option<(Vec<String>, Vec<String>)> {
    let text = name_of(set).and_then(|n| sheet.row(&n)).unwrap_or_else(|| set.to_string());
    let inner = braced(&text)?.to_string();
    let k = outside(&inner, |c| c == '∣').first()?.0;
    let point = inner[..k].trim();
    let letters = point.strip_prefix('(')?.strip_suffix(')')?.split(',').map(|x| x.trim().to_string()).collect();
    let conditions: Vec<String> = split(&inner[k + '∣'.len_utf8()..], |c| c == '∧').iter().map(|p| bare(p).to_string()).filter(|p| p.contains('=') && !p.contains('∈')).collect();
    Some((conditions, letters))
}

/// 直線・平面どうしの平行・垂直
pub(super) fn lines(sheet: &mut Sheet, items: &[String], parallel: bool) -> Text {
    let Some(sets) = items.iter().map(|t| curve(sheet, t)).collect::<Option<Vec<_>>>() else { return Ok(None) };
    let mut parts = Vec::new();
    for (i, a) in sets.iter().enumerate() {
        for b in &sets[i + 1..] {
            let (p, q) = (equations(sheet, a), equations(sheet, b));
            let free = |s: &Option<(Vec<String>, Vec<String>)>| s.as_ref().map_or(1, |s| s.1.len().saturating_sub(s.0.len()));
            let l = sheet.fresh(&["p", "q", "r", "s", "u", "v", "a", "b", "c", "d"], 4, &[a, b])?;
            let (e, f, g, h) = (&l[0], &l[1], &l[2], &l[3]);
            if parallel {
                // 次元の低い方の向きが、高い方の向きに入る
                let (a, b) = if free(&p) <= free(&q) { (a, b) } else { (b, a) };
                parts.push(format!("@forall({e}∈{a}) @forall({f}∈{a}) @forall({g}∈{b}) {g}+{f}-{e}∈{b}"));
                continue;
            }
            // 平面どうしは、法線で
            if let (Some((c, x)), Some((d, y))) = (&p, &q) {
                if x.len() == 3 && c.len() == 1 && d.len() == 1 {
                    let slope = |e: &str, v: &str| e.split_once('=').map(|(l, r)| format!("(@diff({v}) (({l})-({r})))"));
                    let terms: Option<Vec<String>> = x.iter().zip(y).map(|(v, w)| Some(format!("{}*{}", slope(&c[0], v)?, slope(&d[0], w)?))).collect();
                    let Some(terms) = terms else { return Ok(None) };
                    sheet.by("2 つの平面の法線の内積が 0");
                    parts.push(format!("{}=0", terms.join("+")));
                    continue;
                }
            }
            parts.push(format!("@forall({e}∈{a}) @forall({f}∈{a}) @forall({g}∈{b}) @forall({h}∈{b}) ({f}-{e})·({h}-{g})=0"));
        }
    }
    if parts.is_empty() {
        return Ok(None);
    }
    if parallel {
        sheet.by("一方の 2 点の差だけ、もう一方の点をずらしても、もう一方の上にある（重なるときも平行とします）");
    } else if sheet.notes.is_empty() {
        sheet.by("一方の 2 点の差と、もう一方の 2 点の差の内積が 0");
    }
    Ok(Some(if parts.len() == 1 { parts.remove(0) } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }))
}

/// 点が図形の上にあるか・一直線・同じ平面
fn on(sheet: &mut Sheet, s: &Said) -> Text {
    let placed: Vec<String> = listed(s.subject).iter().map(|p| sheet.placed(p)).collect();
    let points = || placed.clone();
    // 集合の包含
    if let Some((b, sign)) = [("の真部分集合", "⊊"), ("の部分集合", "⊆"), ("に含まれる", "⊆")].iter().find_map(|(w, sign)| Some((unlabelled(cut(&s.rest, &[w])?), *sign))) {
        let a = unlabelled(s.subject);
        let number = tight(b).chars().all(|c| "ℝℚℤℕℂ".contains(c));
        if clean(a) && clean(b) && sheet.kind(a) == Kind::Set && (number || sheet.kind(b) == Kind::Set) {
            return Ok(Some(format!("{}{sign}{}", wrap(a), wrap(b))));
        }
    }
    if ["一直線上にある", "同一直線上にある", "同じ直線上にある", "一直線上", "同一直線上", "共線", "collinear"].contains(&s.word.as_str()) {
        let v = points();
        v.iter().try_for_each(|p| sheet.known(p, "(1, 2)"))?;
        if v.len() < 2 || !v.iter().all(|p| matches!(sheet.kind(p), Kind::Vector(_))) {
            return Ok(None);
        }
        if v.len() < 3 {
            return Ok(None);
        }
        let refs: Vec<&str> = v.iter().map(String::as_str).collect();
        let t = sheet.fresh(&["t", "s", "k", "u"], 1, &refs)?.remove(0);
        let n = v.len();
        sheet.by(format!("{0} = {1}、または {2} − {0} = {t}({1} − {0}) となる数 {t} がある{3}", show(&v[0]), show(&v[1]), show(&v[2]), if n > 3 { "（どの 3 点でも）" } else { "" }));
        // どの 3 点も一直線の上なら、全部が一直線の上
        let mut parts = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let [a, b, c] = [i, j, k].map(|q| wrap(&v[q]));
                    parts.push(format!("({b}={a})∨(@exists({t}) {c}-{a}={t}*({b}-{a}))"));
                }
            }
        }
        return Ok(Some(if parts.len() == 1 { parts.remove(0) } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }));
    }
    if ["同一平面上にある", "同じ平面上にある", "同一平面上", "共面", "coplanar"].contains(&s.word.as_str()) {
        let v = points();
        v.iter().try_for_each(|p| sheet.known(p, "(1, 2, 3)"))?;
        let [a, b, c, d] = v.as_slice() else { return Ok(None) };
        if !v.iter().all(|p| sheet.kind(p) == Kind::Vector(3)) {
            return Ok(None);
        }
        let [a, b, c, d] = [a, b, c, d].map(|p| wrap(p));
        sheet.by(format!("{0} から見た 3 つの差のベクトルの行列式が 0", show(&a)));
        return Ok(Some(format!("@det ({b}-{a},{c}-{a},{d}-{a})=0")));
    }
    const ON: [&str; 13] = ["の上にある", "上にある", "の上の点", "上の点", "の上", "の点", "の元", "の要素", "に属する", "に含まれる", "に入る", "を通る点", "に載っている"];
    let english = s.word.strip_prefix("on").or_else(|| s.word.strip_prefix("apointon")).or_else(|| s.word.strip_prefix("anelementof"));
    let Some(place) = cut(&s.rest, &ON).or(english) else { return passing(sheet, s) };
    let Some(c) = curve(sheet, place) else {
        return if clean(unlabelled(place)) && name_of(unlabelled(place)).is_some() { sheet.known(unlabelled(place), "{(x, y) ∣ …}").map(|()| None) } else { Ok(None) };
    };
    let mut parts = Vec::new();
    for p in points() {
        sheet.known(&p, "(1, 2)")?;
        let sign = match sheet.kind(&p) {
            Kind::Vector(_) | Kind::Number => "∈",
            Kind::Set if s.word.ends_with("に含まれる") => "⊆",
            _ => return Ok(None),
        };
        parts.push(format!("{}{sign}{c}", wrap(&p)));
    }
    if parts.is_empty() {
        return Ok(None);
    }
    sheet.by(parts.iter().map(|p| if name_of(place).is_some() || c == unlabelled(place) { show(p) } else { "点の座標を入れて、方程式が成り立つ".to_string() }).take(1).collect::<String>());
    Ok(Some(if parts.len() == 1 { parts.remove(0) } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }))
}

/// 「直線 ℓ は点 P を通る」
fn passing(sheet: &mut Sheet, s: &Said) -> Text {
    let Some(p) = cut(&s.rest, &["を通る"]) else { return Ok(None) };
    let Some(c) = curve(sheet, s.subject) else { return Ok(None) };
    let points = listed(p);
    if points.is_empty() || !points.iter().all(|p| matches!(sheet.kind(p), Kind::Vector(_))) {
        return Ok(None);
    }
    sheet.by("点の座標が、図形の方程式を満たす");
    let parts: Vec<String> = points.iter().map(|p| format!("({}∈{c})", wrap(p))).collect();
    Ok(Some(parts.join("∧")))
}

/// 事象の確率の式（$P$ の行が無ければ、$\Omega$ のどの元も同じ確からしさ）
fn chance(sheet: &Sheet, set: &str) -> Option<String> {
    if sheet.page.function("P").is_some() {
        return Some(format!("P({set})"));
    }
    let whole = sheet.row("Omega").filter(|r| r.starts_with('⦃') && !r.contains('∣'));
    whole.map(|_| format!("(({{count}}({set}))/({{count}}({{Omega}})))"))
}

/// 独立・互いに素（排反）
fn apart(sheet: &mut Sheet, s: &Said) -> Text {
    let items = || listed(s.subject);
    if is(&s.word, &["独立", "独立な事象", "独立な確率変数", "独立である", "independent", "independentevents", "独立した事象"]) {
        let v = items();
        if v.len() < 2 || !v.iter().all(|x| clean(x)) {
            return Ok(None);
        }
        // 確率変数は、分布の行から
        let random = |x: &String| Scan::new(x).is_some_and(|s| s.names().iter().any(|n| {
            let mut from = vec![n.clone()];
            let mut k = 0;
            while k < from.len() {
                if sheet.page.lines.iter().any(|l| l.split_once('∼').is_some_and(|(h, _)| split(h, |c| c == ',').iter().any(|h| name_of(h).as_ref() == Some(&from[k])))) {
                    return true;
                }
                let more = sheet.row(&from[k]).and_then(|r| Scan::new(&r)).map(|s| s.names()).unwrap_or_default();
                more.into_iter().for_each(|m| if !from.contains(&m) { from.push(m) });
                k += 1;
            }
            false
        }));
        if v.iter().any(random) {
            return Ok(Some(v.iter().map(|x| wrap(x)).collect::<Vec<_>>().join("⟂")));
        }
        v.iter().try_for_each(|x| sheet.known(x, "{1, 2}"))?;
        if !v.iter().all(|x| sheet.kind(x) == Kind::Set) {
            return Ok(None);
        }
        // 2 つ以上の、どの組でも積になる
        let mut parts = Vec::new();
        for mask in 1u32..1 << v.len() {
            let some: Vec<String> = (0..v.len()).filter(|k| mask >> k & 1 == 1).map(|k| wrap(&v[k])).collect();
            if some.len() < 2 {
                continue;
            }
            let both = chance(sheet, &some.join("∩"));
            let each: Option<Vec<String>> = some.iter().map(|x| chance(sheet, x)).collect();
            let Some((both, each)) = both.zip(each) else {
                return Err("事象の独立 P(A∩B) = P(A)P(B) を調べます。確率を P(S) = |S|/4 のような行で決めるか、全体の集合 Ω = {…} の行を足してください".into());
            };
            parts.push(format!("{both}={}", each.join("*")));
        }
        let shown: Vec<String> = v.iter().map(|x| show(x)).collect();
        sheet.by(format!("P({}) = {}{}", shown.join("∩"), shown.iter().map(|x| format!("P({x})")).collect::<Vec<_>>().join(""), if v.len() > 2 { "（どの 2 つの組でも同じ形の等式）" } else { "" }));
        if sheet.page.function("P").is_none() {
            sheet.note("P を決めていないので、Ω のどの元も同じ確からしさとしました");
        }
        return Ok(Some(if parts.len() == 1 { parts.remove(0) } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }));
    }
    let crossing = is(&s.word, &["交わる", "共通部分をもつ"]);
    if crossing || is(&s.word, &["素", "互いに素", "排反", "排反事象", "排反な事象", "disjoint", "exclusive", "共通部分をもつ"]) {
        let v = items();
        let Some(sets) = v.iter().map(|x| (sheet.kind(x) == Kind::Set || crossing).then(|| curve(sheet, x)).flatten()).collect::<Option<Vec<_>>>() else { return Ok(None) };
        if sets.len() < 2 {
            return Ok(None);
        }
        let sign = if crossing { "≠" } else { "=" };
        let parts: Vec<String> = (0..sets.len()).flat_map(|i| (i + 1..sets.len()).map(move |j| (i, j))).map(|(i, j)| format!("{}∩{}{sign}∅", sets[i], sets[j])).collect();
        sheet.by(if v.len() == 2 { format!("{}∩{} {sign} ∅", show(&v[0]), show(&v[1])) } else { format!("どの 2 つの共通部分も{}", if crossing { "空集合でない" } else { "空集合" }) });
        return Ok(Some(if parts.len() == 1 { parts[0].clone() } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }));
    }
    Ok(None)
}

/// 関係 `x R y` の文を作るもの
struct Relation {
    holds: Box<dyn Fn(&str, &str) -> String>,
    /// 書いてある条件から分かる台
    ground: Option<String>,
    name: String,
}

fn relation(sheet: &Sheet, subject: &str) -> Option<Relation> {
    let t = unlabelled(subject);
    let tightened = tight(t);
    // 集合の行 R=⦃(x,y)∣…⦄・組の並び
    if let Some(n) = name_of(t) {
        if let Some(r) = sheet.row(&n).filter(|r| r.starts_with('⦃')) {
            let inner = tight(braced(&r)?);
            let ground = inner.contains('∣').then(|| {
                let (_, after) = inner.split_once('∈')?;
                let side: String = after.chars().take_while(|c| !matches!(c, '×' | '∧' | ')')).collect();
                // (x,y)∈⦃1,2,3⦄^(2) の台は ⦃1,2,3⦄
                Some(side.strip_suffix("^(2").map(str::to_string).unwrap_or(side))
            });
            let w = crate::views::written(&n);
            return Some(Relation { holds: Box::new(move |a, b| format!("({a},{b})∈{w}")), ground: ground.flatten().filter(|g| !g.is_empty() && !g.contains('=')), name: crate::expand::screen_name(&n) });
        }
    }
    // 行 `a∼b⇔…`・`xRy⇔…`・`(a,b)∼(c,d)⇔…`。主語は ∼・R・x∼y
    let line = |l: &String| -> Option<(String, String)> {
        let (h, r) = l.split_once('⇔')?;
        let h = tight(h);
        if h.starts_with('(') {
            let k = matching(&h)? + 1;
            let mid = h[k..].split_once('(')?.0.to_string();
            return (!mid.is_empty() && !mid.contains(['=', '∈'])).then(|| (mid, r.to_string()));
        }
        let first = h.chars().next()?;
        let last = h.chars().last()?;
        let mid: String = h[first.len_utf8()..h.len() - last.len_utf8()].to_string();
        (h.chars().count() > 2 && first.is_alphabetic() && last.is_alphabetic() && !mid.contains(['=', '(', '∈'])).then(|| (mid, r.to_string()))
    };
    let (mid, right) = sheet.page.lines.iter().filter_map(line).find(|(mid, _)| tightened == *mid || tightened.chars().count() > 2 && tightened.contains(mid.as_str()) && !tightened.contains('='))?;
    let ground = (right.contains("mod(") || right.contains('ℤ') || right.contains('∣')).then(|| "ℤ".to_string());
    let m = mid.clone();
    Some(Relation { holds: Box::new(move |a, b| format!("{a}{m}{b}")), ground, name: mid })
}

fn orders(sheet: &mut Sheet, s: &Said) -> Text {
    #[derive(Clone, Copy, PartialEq)]
    enum Law {
        Reflexive,
        Symmetric,
        Antisymmetric,
        Transitive,
        Total,
    }
    use Law::*;
    const WORDS: &[(&[&str], &[Law])] = &[
        (&["同値関係", "equivalencerelation"], &[Reflexive, Symmetric, Transitive]),
        (&["半順序関係", "半順序", "順序関係", "順序", "partialorder"], &[Reflexive, Antisymmetric, Transitive]),
        (&["全順序関係", "全順序", "線形順序", "totalorder", "linearorder"], &[Reflexive, Antisymmetric, Transitive, Total]),
        (&["反射的", "反射律を満たす", "反射律をみたす", "reflexive"], &[Reflexive]),
        (&["反対称的", "反対称律を満たす", "反対称", "antisymmetric"], &[Antisymmetric]),
        (&["対称的", "対称律を満たす", "対称律をみたす", "対称", "symmetric"], &[Symmetric]),
        (&["推移的", "推移律を満たす", "推移律をみたす", "transitive"], &[Transitive]),
    ];
    let word = ["な二項関係", "な関係"].iter().find_map(|w| s.word.strip_suffix(w)).unwrap_or(&s.word);
    let found = WORDS.iter().find_map(|(names, laws)| {
        names.iter().find_map(|n| {
            let rest = word.strip_suffix(n).or_else(|| word.strip_prefix("an").or_else(|| word.strip_prefix('a')).unwrap_or(word).strip_prefix(n))?;
            let place = rest.trim_end_matches('な').trim_end_matches("の上の").trim_end_matches("上の").trim_end_matches("における").trim_end_matches("の上で").trim_end_matches("上で").trim_end_matches("関係").trim_start_matches("on").trim_start_matches("n");
            (place.is_empty() || clean(place)).then(|| (place.to_string(), *laws))
        })
    });
    let Some((place, laws)) = found else { return Ok(None) };
    let Some(r) = relation(sheet, s.subject) else { return Ok(None) };
    let x = if place.is_empty() { r.ground.clone() } else { Some(place) };
    let Some(x) = x else { return Err(format!("どの集合の上の関係かで答えが変わります。「{} は X 上の{}」のように、集合を書いてください", r.name, s.word)) };
    let l = sheet.fresh(&["x", "y", "z", "u", "v", "w", "a", "b", "c"], 3, &[])?;
    let (a, b, c) = (l[0].as_str(), l[1].as_str(), l[2].as_str());
    let all = |v: &[&str]| v.iter().map(|v| format!("@forall({v}∈{x}) ")).collect::<String>();
    let parts: Vec<(String, &str)> = laws
        .iter()
        .map(|law| match law {
            Reflexive => (format!("{}{}", all(&[a]), (r.holds)(a, a)), "反射律"),
            Symmetric => (format!("{}{}⇒{}", all(&[a, b]), (r.holds)(a, b), (r.holds)(b, a)), "対称律"),
            Antisymmetric => (format!("{}{}∧{}⇒{a}={b}", all(&[a, b]), (r.holds)(a, b), (r.holds)(b, a)), "反対称律"),
            Transitive => (format!("{}{}∧{}⇒{}", all(&[a, b, c]), (r.holds)(a, b), (r.holds)(b, c), (r.holds)(a, c)), "推移律"),
            Total => (format!("{}{}∨{}", all(&[a, b]), (r.holds)(a, b), (r.holds)(b, a)), "どの 2 つも比べられること"),
        })
        .collect();
    let names = parts.iter().map(|p| p.1).collect::<Vec<_>>().join("・");
    sheet.by(format!("{x} の元で、{names}"));
    if let [one] = parts.as_slice() {
        return Ok(Some(one.0.clone()));
    }
    // どの律が崩れるかも見せる
    let broken: Vec<&str> = parts.iter().filter(|p| sheet.page.with(&p.0, |t| Ok(crate::judge::written(t, sheet.page.params, false).and_then(|f| crate::judge::truth(&f, sheet.page.params)))).ok().flatten() == Some(false)).map(|p| p.1).collect();
    if !broken.is_empty() {
        sheet.note(format!("成り立たない条件: {}", broken.join("・")));
    }
    Ok(Some(parts.iter().map(|p| format!("({})", p.0)).collect::<Vec<_>>().join("∧")))
}

/// 整数の言葉
fn integers(sheet: &mut Sheet, s: &Said) -> Text {
    let n = unlabelled(s.subject);
    let word = s.word.as_str();
    if !clean(n) || !["偶数", "奇数", "素数", "平方数", "合成数", "even", "odd", "prime", "正", "負", "正の数", "負の数", "完全平方数"].contains(&word) {
        return Ok(None);
    }
    let kind = sheet.kind(n);
    if kind != Kind::Number {
        return Ok(None);
    }
    let w = wrap(n);
    Ok(Some(match word {
        "偶数" | "even" => format!("2∣{w}"),
        "奇数" | "odd" => format!("2∤{w}"),
        "素数" | "prime" => format!("{w}∈ℙ"),
        "合成数" => {
            let l = sheet.fresh(&["a", "b", "p", "q", "m", "k"], 2, &[n])?;
            format!("@exists({0}∈ℕ) @exists({1}∈ℕ) {0}>1∧{1}>1∧{w}={0}*{1}", l[0], l[1])
        }
        "平方数" | "完全平方数" => {
            let k = sheet.fresh(&["k", "m", "j", "l"], 1, &[n])?.remove(0);
            sheet.by(format!("∃{k} ∈ ℤ {} = {k}^2", show(n)));
            format!("@exists({k}∈ℤ) {w}={k}^(2)")
        }
        "正" | "正の数" => format!("{w}>0"),
        _ => format!("{w}<0"),
    }))
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    if ["平行", "直交する", "直交", "垂直", "垂直に交わる", "parallel", "perpendicular"].contains(&s.word.as_str()) {
        let v = listed(s.subject);
        let sets = v.len() > 1 && v.iter().all(|x| matches!(curve(sheet, x), Some(c) if c.contains('⦃') || sheet.kind(x) == Kind::Set));
        return if sets { lines(sheet, &v, matches!(s.word.as_str(), "平行" | "parallel")) } else { Ok(None) };
    }
    for f in [on, apart, orders, integers] {
        if let Some(x) = f(sheet, s)? {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
