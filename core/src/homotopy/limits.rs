//! 極限の構成と写像の列: 組の条件で書いた逆極限・$\mathbb Z_p$ との比べ・ファイバー積・完全列と鎖複体。
//!
//! 逆極限の元の所属は、`@invlim(n) ℤ/3^(n)ℤ` の文に直して、前からある道（`views/unbounded/inverse.rs`）に渡す

use super::claims::{group, residue};
use super::complex::{quotient, Arrow};
use super::groups::{cokernel, lowered, same, G};
use super::page::{shown, Page};
use super::space::{bare, name, split, tight, World};
use super::Shown;
use dashu::integer::IBig as Int;

type Read<T> = Result<Option<T>, String>;

fn braced(t: &str) -> Option<&str> {
    bare(t).strip_prefix('⦃')?.strip_suffix('⦄')
}

/// 組の条件 $\{(x_n)\mid x_n\in\mathbb Z/p^n\mathbb Z,\ \pi_n(x_{n+1})=x_n\}$ の、番号と族
fn threads(set: &str) -> Option<(String, String)> {
    // 名前を付けた逆極限 Z=\varprojlim_n\mathbb Z/3^n\mathbb Z
    if let Some((n, f)) = tight(bare(set)).strip_prefix("@invlim(").and_then(|t| t.split_once(')')) {
        return (name(n).is_some() && f.starts_with("ℤ/") && f.ends_with(&format!("^({n})ℤ"))).then(|| (n.to_string(), f.to_string()));
    }
    let [head, cond] = split(braced(set)?, |c| c == '∣')[..] else { return None };
    let head = tight(bare(head));
    let (x, n) = head.split_once("_(").map(|(x, n)| (x.to_string(), n.trim_end_matches(')').to_string()))?;
    if name(&x).is_none() || name(&n).is_none() {
        return None;
    }
    let (now, next) = (format!("{x}_({n})"), format!("{x}_({n}+1)"));
    let (mut family, mut bond) = (None, None);
    for c in split(cond, |c| c == '∧' || c == ',') {
        let mut c = tight(bare(c));
        // どの番号 n でも
        for q in [format!("@forall({n})"), format!("@forall({n}∈ℕ)"), format!("@forall({n}∈ℤ∩[1,∞))"), format!("@forall({n}>=1)")] {
            c = c.strip_prefix(&q).map_or(c.clone(), |r| tight(bare(r)));
        }
        let member = c.strip_prefix(&format!("({now})∈@prod({n},1,∞)")).or_else(|| c.strip_prefix(&format!("{now}∈")));
        if let Some(f) = member {
            if family.replace(f.to_string()).is_some() {
                return None;
            }
        } else if bond.replace(c.replace(&format!("({next})"), "B").replace(&next, "B").replace(&format!("({now})"), "A").replace(&now, "A")).is_some() {
            return None;
        }
    }
    let (family, bond) = (family?, bond?);
    let modulus = bare(&family).strip_prefix("ℤ/").and_then(|t| t.strip_suffix('ℤ')).map(str::to_string);
    let project = [format!("{{pi}}_({n})B=A"), format!("{{pi}}_({n}+1)B=A"), format!("A={{pi}}_({n})B"), format!("{{phi}}_({n})B=A"), format!("f_({n})B=A")];
    let fits = match modulus {
        Some(m) => project.contains(&bond) || [format!("mod(B-A,{m})=0"), format!("mod(A-B,{m})=0")].contains(&bond),
        None => ["A=B", "B=A"].contains(&bond.as_str()),
    };
    fits.then_some((n, family))
}

/// 「∈ L」の L が、組の条件で書いた逆極限なら、行の文を書き直す
pub(super) fn rewritten(line: &str, page: &Page) -> Option<(String, Vec<String>)> {
    if let Some(t) = residues(line, page) {
        return Some((t, vec!["剰余の類は、0 から始まる代表の数で数えました（条件は、代表の取り方によりません）".into()]));
    }
    let k = line.rfind(['∈', '∉'])?;
    let sign = line[k..].chars().next()?;
    let right = line[k + sign.len_utf8()..].trim();
    // 中の ∈ でなく、行の一番外の ∈
    if split(line, |c| c == '∈' || c == '∉').len() != 2 && name(right).is_none() {
        return None;
    }
    let set = match name(right) {
        Some(n) => page.named(&n)?,
        // その場に書いた lim は、もう前からある道の文
        None if right.starts_with("@invlim(") => return None,
        None => split(line, |c| c == '∈' || c == '∉').last()?.to_string(),
    };
    let (n, family) = threads(&set)?;
    let head = split(line, |c| c == '∈' || c == '∉')[0];
    let base = bare(&family).trim_start_matches("ℤ/").to_string();
    let note = if base.starts_with(|c: char| c.is_alphanumeric()) && family.starts_with("ℤ/") { format!("{}は、逆極限 lim {} です（π は、余りを取り直す写像と読みました）", if name(right).is_some() { format!("{} ", shown(right)) } else { "右の集合".into() }, family_text(&family, &n)) } else { String::new() };
    Some((format!("{head}{sign} @invlim({n}) {family}"), if note.is_empty() { Vec::new() } else { vec![note] }))
}

fn family_text(f: &str, n: &str) -> String {
    let small = match n {
        "k" => "ᵏ",
        "m" => "ᵐ",
        _ => "ⁿ",
    };
    shown(&f.replace(&format!("^({n})"), small))
}

/// $\{(a,b)\in\mathbb Z/m\times\mathbb Z/n\mid a\equiv b\pmod d\}$（$d\mid m$・$d\mid n$ なら、類の取り方によらない）を、代表の数の組に
fn residues(line: &str, page: &Page) -> Option<String> {
    if !line.contains("∈ℤ/") || !line.contains("mod(") {
        return None;
    }
    let k = line.find("∈ℤ/")?;
    let rest = &line[k + '∈'.len_utf8()..];
    let end = rest.char_indices().scan(0i32, |d, (j, c)| {
        *d += i32::from("([⦃".contains(c)) - i32::from(")]⦄".contains(c));
        Some((j, c, *d))
    }).find(|(_, c, d)| *d < 0 || *d == 0 && "∧∣,=".contains(*c)).map_or(rest.len(), |x| x.0);
    let sizes: Vec<i64> = split(&rest[..end], |c| c == '×').into_iter().map(|f| page.number(&residue(f)?).filter(|n| *n >= 1.0 && n.fract() == 0.0 && *n <= 1000.0).map(|n| n as i64)).collect::<Option<_>>()?;
    if sizes.len() < 2 {
        return None;
    }
    // 合同式の法が、どの因子の法も割り切るとき
    let tail = &rest[end..];
    for (j, _) in tail.match_indices("mod(") {
        let inner = &tail[j + 3..];
        let stop = inner.char_indices().scan(0i32, |d, (j, c)| {
            *d += i32::from(c == '(') - i32::from(c == ')');
            Some((j, *d))
        }).find(|x| x.1 == 0)?.0;
        let d = page.number(split(&inner[1..stop], |c| c == ',').last()?)? as i64;
        if d < 1 || sizes.iter().any(|n| n % d != 0) {
            return None;
        }
    }
    let sets: Vec<String> = sizes.iter().map(|n| format!("⦃{}⦄", (0..*n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))).collect();
    Some(format!("{}∈{}{}", &line[..k], sets.join("×"), tail))
}

/// 自然な射影によるファイバー積 $\mathbb Z/m\times_{\mathbb Z/d}\mathbb Z/n$
pub(super) fn fibred(t: &str, page: &Page) -> Read<G> {
    let Some(k) = t.find("×_(") else { return Ok(None) };
    let rest = &t[k + "×_".len()..];
    let Some(e) = rest.char_indices().scan(0i32, |d, (j, c)| {
        *d += i32::from(c == '(') - i32::from(c == ')');
        Some((j, *d))
    }).find(|x| x.1 == 0).map(|x| x.0) else { return Ok(None) };
    let of = |t: &str| residue(t).and_then(|n| page.number(&n)).filter(|n| *n >= 1.0 && n.fract() == 0.0 && *n < 1e9).map(|n| n as i64);
    let (Some(m), Some(d), Some(n)) = (of(&t[..k]), of(&rest[1..e]), of(&rest[e + 1..])) else {
        return Err("ファイバー積 A ×_C B は、ℤ/6ℤ ×_{ℤ/2ℤ} ℤ/4ℤ の形だけ読めます。ほかは、写像 f・g を決めて {(x, y) ∈ A × B ∣ f(x) = g(y)} と書いてください".into());
    };
    if m % d != 0 || n % d != 0 {
        return Err(format!("ℤ/{m}ℤ・ℤ/{n}ℤ から ℤ/{d}ℤ への「余りを取り直す写像」は、{d} が両方の数を割り切るときだけ決まります"));
    }
    // {(x, y) ∈ ℤ² ∣ x ≡ y (mod d)} の基底 (1, 1), (0, d) で、(m, 0) と (0, n) を書く
    let i = |v: i64| Int::from(v);
    Ok(Some(G::Ab(cokernel(2, vec![vec![i(m), i(-(m / d))], vec![i(0), i(n / d)]]))))
}

/// $\varprojlim\mathbb Z/p^n\mathbb Z=\mathbb Z_p$・逆極限と名前の付いた逆極限の定義の行
pub(super) fn read(line: &str, page: &Page) -> Read<Shown> {
    if let Some(r) = line.trim().strip_prefix("@sequence(") {
        return chain(r, page).map(Some);
    }
    if line.contains("×_(") && !line.contains(['=', '≅', '∈']) {
        let Some(g) = fibred(line.trim(), page)? else { return Ok(None) };
        let G::Ab(a) = &g else { return Ok(None) };
        let count = a.torsion.iter().fold(Int::ONE, |s, d| s * d);
        return Ok(Some(Shown::new(format!("{} ≅ {}（{count} 個の元）", shown(line).replace("×_", " ×_"), g.text())).note("元は、ℤ/dℤ で同じ類になる組 (x, y) です（写像は、余りを取り直す写像と読みました）")));
    }
    let [l, r] = split(line, |c| c == '=')[..] else { return Ok(None) };
    if let (Some(n), Some((k, f))) = (name(l), threads(r)) {
        let mut out = Shown::new(format!("逆極限 lim {}", family_text(&f, &k))).note("元は、どの番号 n でも xₙ₊₁ を写すと xₙ になる組 (x₁, x₂, …) です。(1, 1, 1, …) ∈ … のように、元の所属を確かめられます");
        out.defines = Some(crate::expand::set_def_name(&n));
        return Ok(Some(out));
    }
    // ℤ_p は、どちら側に書いても
    let (l, r) = (tight(l), tight(r));
    let (lim, ring) = if l.starts_with("@invlim(") { (l, r) } else { (r, l) };
    let Some(p) = ring.strip_prefix("@adic(ℤ,").and_then(|t| t.strip_suffix(')')) else { return Ok(None) };
    let Some((n, f)) = lim.strip_prefix("@invlim(").and_then(|t| t.split_once(')')) else { return Ok(None) };
    let Some(m) = bare(f).strip_prefix("ℤ/").and_then(|t| t.strip_suffix(&format!("^({n})ℤ"))) else { return Ok(None) };
    let (a, b) = (page.number(m), page.number(p));
    Ok(Some(match (a, b) {
        _ if m == p => Shown::truth(Some(true), &format!("{p} 進の整数は、mod {p}ⁿ の余りの整合する列 (a₁, a₂, …) と 1 対 1 で、和と積も合います")),
        (Some(a), Some(b)) if a != b => {
            let prime = |v: f64| v >= 2.0 && v.fract() == 0.0 && v < 1e6 && (2..).take_while(|d| d * d <= v as u64).all(|d| v as u64 % d != 0);
            if prime(a) && prime(b) {
                Shown::truth(Some(false), &format!("左では {a} で割れない整数がすべて可逆で、{b} も可逆ですが、右の {b} は可逆ではありません"))
            } else {
                Shown::truth(None, "法の底が素数でないものは、比べられません")
            }
        }
        _ => Shown::truth(None, &format!("{m} と {p} が同じ数かが決まりません")),
    }))
}

/// 列 `0;;ℤ;2;ℤ;;ℤ/2ℤ;;0) は完全`: 群と写像を交互に並べたもの
fn chain(rest: &str, page: &Page) -> Result<Shown, String> {
    let mut depth = 1;
    let end = rest.char_indices().find(|(_, c)| {
        depth += i32::from("([⦃⟦".contains(*c)) - i32::from(")]⦄⟧".contains(*c));
        depth == 0
    }).map(|x| x.0).ok_or("写像の列の括弧が閉じていません")?;
    let words = tight(rest[end..].trim_start_matches([')', ']', '⦄', '⟧']));
    let parts = split(&rest[..end], |c| c == ';');
    let (objects, labels): (Vec<_>, Vec<_>) = (parts.iter().step_by(2).copied().collect(), parts.iter().skip(1).step_by(2).copied().collect());
    let t = words.strip_prefix('は').map_or(words.as_str(), |w| ["です", "である"].iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w));
    let (t, not) = ["ではない", "でない", "ではありません"].iter().find_map(|e| t.strip_suffix(e)).map_or((t, false), |t| (t, true));
    let exact = match t {
        "" => None,
        "完全" | "完全列" | "短完全列" | "短完全系列" | "isexact" | "exact" | "isashortexactsequence" => Some(!not),
        "isnotexact" => Some(false),
        w => return Err(format!("列の後ろの「{w}」を読めません。「は完全」と書くと、完全列かを答えます")),
    };
    let zero = |t: &str| matches!(tight(t).as_str(), "0" | "1" | "⦃0⦄" | "@fracpart(0)");
    // 名前だけの群 C_2 は、行列の大きさから
    let groups: Vec<Option<G>> = objects.iter().map(|o| if zero(o) { Ok(Some(G::trivial())) } else if *o == "…" { Ok(None) } else { group(o, page, 0).map(|g| g.map(|g| g.g)) }).collect::<Result<_, String>>()?;
    let mut arrows: Vec<Option<Arrow>> = Vec::new();
    for (k, l) in labels.iter().enumerate() {
        arrows.push(if zero(objects[k]) || zero(objects[k + 1]) {
            Some(Arrow::Zero)
        } else if l.is_empty() {
            None
        } else {
            Some(page.arrow(l).ok_or_else(|| format!("写像「{}」の行がありません（行列か 0 の行を足すか、×n の n を書いてください）", shown(l).replace("∂(", "∂_(")))?)
        });
    }
    let named = |k: usize| if labels[k].is_empty() { format!("{} 番目の写像", k + 1) } else { shown(labels[k]).replace("{partial}_", "∂_") };
    // 行列の大きさと、群の階数
    for (k, a) in arrows.iter().enumerate() {
        let free = |g: &Option<G>| if let Some(G::Ab(a)) = g { a.torsion.is_empty().then_some(a.free) } else { None };
        if let Some(a) = a.as_ref().filter(|a| **a != Arrow::Zero) {
            for (size, g, o) in [(a.cols(), &groups[k], objects[k]), (a.rows(), &groups[k + 1], objects[k + 1])] {
                if let (Some(n), Some(m)) = (size, free(g)) {
                    if n != m {
                        return Err(format!("{} の行列の大きさが、{} の階数 {m} と合いません（行列の側は {n}）", named(k), shown(o)));
                    }
                }
            }
        }
    }
    let free = |k: usize| groups[k].as_ref().is_none_or(|g| matches!(g, G::Ab(a) if a.torsion.is_empty()));
    let mut told: Vec<(usize, G)> = Vec::new();
    for k in 1..objects.len() - 1 {
        let (Some(Some(b)), Some(Some(a))) = (arrows.get(k - 1), arrows.get(k)) else { continue };
        if zero(objects[k]) || !free(k) || !free(k + 1) || !free(k - 1) {
            continue;
        }
        let h = match (a, b, &groups[k]) {
            // 両側とも 0 の写像
            (Arrow::Zero, Arrow::Zero, Some(g)) => g.clone(),
            _ => match quotient(a, b, [&named(k), &named(k - 1)]) {
                Ok(h) => G::Ab(h),
                Err(why) if exact.is_some() && why.contains("≠ 0") => return Ok(Shown::truth(Some(exact == Some(false)), &why)),
                Err(why) => return Err(why),
            },
        };
        told.push((k, h));
    }
    let Some(want) = exact else {
        if told.is_empty() {
            return Err("写像の列から計算できる所がありません。写像の行列を矢印の上に書くか、∂_1=… の行を足してください。「は完全」と書くと、完全列かを答えます".into());
        }
        // 右から 0, 1, 2, … の次数（右の端の 0 は数えない）
        let last = if zero(objects[objects.len() - 1]) { objects.len() - 2 } else { objects.len() - 1 };
        let list: Vec<String> = told.iter().rev().map(|(k, g)| format!("H{} ≅ {}", lowered(last.saturating_sub(*k)), g.text())).collect();
        return Ok(Shown::new(format!("鎖複体のホモロジー: {}", list.join("、"))).note("となり合う写像の積が 0 なので鎖複体です。Hₖ は、右へ出る写像の核を、左から入る写像の像で割った群（右の端を 0 次とします）"));
    };
    let answer = |v: bool, why: String| Ok(Shown::truth(Some(v == want), &why));
    if let Some((k, g)) = told.iter().find(|x| !x.1.is_trivial()) {
        return answer(false, format!("{} の所で、核を像で割った群が {} になり、0 ではありません", shown(objects[*k]), g.text()));
    }
    if told.len() == objects.iter().filter(|o| !zero(o)).count() {
        return answer(true, "どの所でも、右へ出る写像の核が、左から入る写像の像と同じです".into());
    }
    let ab = |k: usize| if let Some(Some(G::Ab(a))) = groups.get(k) { Some(a.clone()) } else { None };
    // 0 → A → B → 0・0 → A → B → C → 0
    let ends = zero(objects[0]) && zero(objects[objects.len() - 1]);
    if ends && objects.len() == 4 {
        if let (Some(x), Some(y)) = (&groups[1], &groups[2]) {
            if let (Some(false), why) = same(x, y) {
                return answer(false, format!("完全なら 2 つの群は同型ですが、{why}"));
            }
        }
    }
    if ends && objects.len() == 5 {
        if let (Some(a), Some(b), Some(c)) = (ab(1), ab(2), ab(3)) {
            if a.free + c.free != b.free {
                return answer(false, format!("完全なら階数の交代和が 0 ですが、{} − {} + {} ≠ 0 です", a.free, b.free, c.free));
            }
            if let (Some(Arrow::Matrix(f)), None) = (&arrows[1], &arrows[2]) {
                if a.torsion.is_empty() && b.torsion.is_empty() {
                    if arrows[1].as_ref().map(Arrow::rank) != Some(a.free) {
                        return answer(false, format!("{} が単射ではありません", named(1)));
                    }
                    let columns = (0..f[0].len()).map(|j| f.iter().map(|r| r[j].clone()).collect()).collect();
                    let q = G::Ab(cokernel(b.free, columns));
                    let ok = same(&q, &G::Ab(c)).0 == Some(true);
                    return answer(ok, format!("{} は単射で、{}/im は {} です（{} への写像は、商の写像と読みます）", named(1), shown(objects[2]), q.text(), shown(objects[3])));
                }
            }
            // 有限群どうしなら、位数の積
            let order = |g: &super::groups::Ab| (g.free == 0).then(|| g.torsion.iter().fold(Int::ONE, |s, d| s * d));
            if let (Some(x), Some(y), Some(z)) = (order(&a), order(&b), order(&c)) {
                if &x * &z != y {
                    return answer(false, format!("完全なら位数は {x}·{z} = {} ですが、間の群の位数は {y} です", &x * &z));
                }
            }
        }
    }
    Ok(Shown::truth(None, "写像が書いていない所があります。矢印の上に、行列か ×n の n を書いてください（\\xrightarrow{2}）"))
}
