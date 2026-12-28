//! 集合を値に持つ関数 $h(S)=S\cap\{1,2\}$・$a(x)=\{p\in P\mid p\mid x\}$ を使う文（文書 32 の BA6）: $h(\varnothing)=\varnothing$・
//! $\forall A,B\in\mathcal P(X)\ (h(A\cup B)=h(A)\cup h(B))$。∀ の中に直に並べた集合 $(A\cup B)\cap\{1,2\}=\dots$ も。
//!
//! 今までの道は、部分集合を動く文を点ごとの論理の式に直して調べるので、集合を引数に取る関数の値を読めない。ここは文字に集合を入れて、両側の集合を
//! そのまま計算して比べる（[`super::read`] の式の木）。動く範囲が有限の文だけを受け、ほかは今までの道のまま。
//! 外側の ∀・∃ は時間で区切って続きを足す

use super::read::{condition, node, Cond, Env};
use super::{bare, matching, name_of, outside, split, with_letters, CALLS, OPERATIONS, RELATIONS, ROWS};

/// 名前の頭 `h`・`{hǀAǀ}` の始まりの位置（`open` は、後ろの開き括弧の位置）
fn name_start(text: &str, open: usize) -> usize {
    let before = &text[..open];
    if before.ends_with('}') {
        return before.rfind('{').unwrap_or(open);
    }
    before.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map_or(open, |p| p.0)
}

/// 値が集合の関数の定義の行 `h(S)=S∩⦃1,2⦄` を引く: 引数の名前と右辺
pub(super) fn function(name: &str) -> Option<(Vec<String>, String)> {
    // 上線 `conj(A)=A` は閉包についての主張で、関数 conj の定義ではない
    if name == "conj" || CALLS.with(|c| c.borrow().iter().any(|n| n == name)) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let rows: Vec<String> = ROWS.with(|r| r.borrow().clone());
    let rows: Vec<&str> = if rows.is_empty() { defs.views.lines() } else { rows.iter().map(String::as_str).collect() };
    let (params, body) = rows.iter().find_map(|l| {
        let (head, body) = l.split_once('=')?;
        let head = head.trim();
        let k = head.find('(').filter(|k| !head[..*k].ends_with('_'))?;
        (name_of(&head[..k])? == name && matching(&head[k..]) == Some(head.len() - 1 - k)).then_some(())?;
        let params: Vec<String> = split(&head[k + 1..head.len() - 1], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
        Some((params, body.trim().to_string()))
    })?;
    // 区間 [0,x] を値に書いた関数は、数の並びの関数でもあるので、今までの道
    let b = bare(&body);
    if super::interval(b) || !outside(b, |c| RELATIONS.contains(&c)).is_empty() {
        return None;
    }
    CALLS.with(|c| c.borrow_mut().push(name.into()));
    let set = with_letters(&params, || super::sure_set(b)) || call(b).is_some();
    CALLS.with(|c| c.borrow_mut().pop());
    set.then_some((params, body))
}

/// `text` の全体が、値が集合の関数の呼び出しなら、引数の名前・渡した文・右辺の文
pub(super) fn call(text: &str) -> Option<(Vec<String>, Vec<String>, String)> {
    let t = bare(text);
    let open = t.find('(').filter(|k| *k > 0 && !t[..*k].ends_with('_') && matching(&t[*k..]) == Some(t.len() - 1 - k))?;
    let (params, body) = function(&name_of(&t[..open])?)?;
    let args: Vec<String> = split(&t[open + 1..t.len() - 1], |c| c == ',').into_iter().map(String::from).collect();
    (params.len() == args.len()).then_some((params, args, body))
}

/// 文のどこかに、値が集合の関数の呼び出しがあるか
pub(super) fn calls(text: &str) -> bool {
    text.char_indices().filter(|(_, c)| *c == '(').any(|(k, _)| {
        let from = name_start(text, k);
        from < k && !text[..from].ends_with('@') && !text[..k].ends_with('_') && name_of(&text[from..k]).is_some_and(|n| n.chars().count() < 80 && function(&n).is_some())
    })
}

/// 呼び出し `h(∅)` の引数に、まだ決まっていない文字だけのものが無いか（`h(S)` は定義の頭）
pub(super) fn closed(text: &str) -> bool {
    let Some(open) = text.find('(') else { return true };
    let args = split(text[open + 1..].trim_end_matches(')'), |c| c == ',');
    !args.iter().all(|a| name_of(a).is_some_and(|n| !super::is_set(&n) && !crate::expand::sliders().contains_key(&n)))
}

/// ∀・∃ の頭の並び: 範囲の文と、中身
fn ranges(text: &str) -> (Vec<&str>, &str) {
    let mut out = Vec::new();
    let mut t = text.trim();
    while let Some(rest) = ["@forall", "@exists"].iter().find_map(|q| t.strip_prefix(q)).map(str::trim_start) {
        let Some(end) = matching(rest).filter(|_| rest.starts_with('(')) else { break };
        out.push(rest[1..end].split_once('∈').map_or("", |p| p.1));
        t = rest[end + 1..].trim_start_matches([' ', ',']);
    }
    (out, t)
}

/// ここで受ける文か: 集合を値に持つ関数を使うか、部分集合を動く文の中に集合を直に並べてあって、どの範囲も有限
pub(super) fn takes(text: &str) -> bool {
    let (over, body) = ranges(text);
    if over.is_empty() {
        return false;
    }
    let sets = outside(bare(body), |c| "=≠⊆⊂⊊⊇⊃⊋∈∉".contains(c)).into_iter().next().is_some() || body.contains(['∪', '∩', '∖', '△']);
    let listed = || over.iter().any(|o| super::power(bare(o)).is_some()) && body.contains(['⦃', '∅']);
    // もとの集合の元が札の、部分集合
    let tagged = || {
        over.iter().filter_map(|o| super::power(bare(o))).any(|b| node(b, &[], 0).and_then(|n| n.value(&mut Vec::new())).is_ok_and(|s| s.items().is_some_and(|v| v.iter().any(|i| matches!(i, super::Item::Tag(_))))))
    };
    // 条件で決めた集合どうしの等式 ∃a∈X ({y∈X ∣ …} = {1,3})
    let chosen = || {
        let sides = split(bare(body), |c| "=≠⊆⊂⊊⊇⊃⊋".contains(c));
        sides.len() == 2 && sides.iter().all(|s| super::braced(bare(s)).is_some() || s.trim() == "∅") && sides.iter().filter_map(|s| super::braced(bare(s))).any(|i| !outside(i, |c| c == '∣').is_empty())
    };
    sets && (listed() || calls(body) || tagged() || chosen()) && over.iter().all(|o| node(o, &[], 0).and_then(|n| n.value(&mut Vec::new())).is_ok_and(|s| s.count().is_some_and(|n| n <= f64::from(1 << 20))))
}

/// 有限か無限かだけの文 $|A|<\infty\lor|\mathbb N\setminus A|<\infty$（文字の無いもの）の真偽。個数を ∞ とだけ比べ、決められなければ None
pub(super) fn endless(text: &str) -> Option<bool> {
    if !text.contains('∞') || !(text.contains("abs(") || text.contains("{count}")) || text.starts_with('@') {
        return None;
    }
    let sized = |t: &str| t.strip_prefix("abs").or_else(|| t.strip_prefix("{count}")).map(str::trim).is_some_and(|r| matching(r) == Some(r.len() - 1) || !r.contains(' '));
    let compared = |t: &str| {
        let sides = split(bare(t), |c| "=≠<>≤≥".contains(c));
        sides.len() == 2 && sides.iter().any(|s| s.trim() == "∞") && sides.iter().any(|s| sized(s.trim()))
    };
    split(text, |c| "∧∨⇒⇔".contains(c)).iter().all(|p| compared(bare(p).trim_start_matches('¬'))).then_some(())?;
    condition(text, &[], 0).ok()?.holds(&mut Vec::new()).ok()
}

/// 調べた答え
pub(super) enum Answer {
    Known(bool, Env),
    /// 外側の文字を、全部のうちここまで
    Partial(u64, u64),
}

/// 文の真偽と、∀ なら反例・∃ なら例
pub(super) fn answer(text: &str) -> Result<Answer, String> {
    let c = condition(text, &[], 0)?;
    let Cond::Quant { all, bind, body } = &c else { return c.holds(&mut Vec::new()).map(|v| Answer::Known(v, Vec::new())) };
    let over = bind.over.value(&mut Vec::new())?.listed()?;
    let items = over.items().ok_or_else(|| format!("∀・∃ の文字が動く集合は、{}ので、調べられません", over.unlisted()))?;
    let key = crate::timing::digest(&[&"set sentence", &text, &crate::expand::sliders(), &crate::expand::current_defs()]);
    let (from, paused) = match crate::timing::resume::<u64>(&key) {
        crate::timing::Resumed::Continue(k) => (k.unwrap_or(0), false),
        crate::timing::Resumed::Paused(k) | crate::timing::Resumed::Done(k) => (k, true),
    };
    let total = items.len() as u64;
    let job = crate::timing::job();
    let mut env: Env = Vec::new();
    for (k, i) in items.iter().enumerate().skip(from as usize) {
        if paused || k as u64 > from && job.out_of_time() {
            crate::timing::save(&key, k as u64, false);
            return Ok(Answer::Partial(k as u64, total));
        }
        bind.put(i.clone(), &mut env)?;
        if body.holds(&mut env)? != *all {
            // ∀ の反例は、中の ∀ の文字も
            let more = if *all { body.broken(&mut env) } else { Vec::new() };
            env.extend(more);
            return Ok(Answer::Known(!*all, env));
        }
        env.clear();
    }
    Ok(Answer::Known(*all, Vec::new()))
}

/// 文字と値の文「A = {1}、B = ∅」
pub(super) fn shown(env: &Env) -> String {
    env.iter().map(|(n, i)| format!("{} = {}", crate::expand::screen_name(n), i.text())).collect::<Vec<_>>().join("、")
}

/// 名前・集合の演算・並べた集合・関数の値だけでできた、集合の式か（等式のどちらの辺にもなれる）
pub(super) fn set_side(text: &str) -> bool {
    let t = bare(text);
    let parts = split(t, |c| OPERATIONS.contains(&c));
    if parts.len() > 1 {
        return parts.iter().all(|p| set_side(p));
    }
    super::sure_set(t) || super::settled(t) || call(t).is_some() || name_of(t).is_some_and(|n| super::is_set(&n))
}

/// 商 $D/R$ の関係が同値関係でない理由（同値関係なら None）。有限集合の全部の組で確かめる
pub(super) fn not_equivalence(d: &crate::textbook::cosets::Divided) -> Result<Option<String>, String> {
    let set = node(&d.set, &[], 0)?.value(&mut Vec::new())?.listed()?;
    let items = set.items().ok_or_else(|| format!("{} は、{}ので、類を 1 つずつ並べられません", set.text(), set.unlisted()))?;
    let scope = d.vars.clone();
    let c = condition(&d.body, &scope, 0)?;
    let mut table = Vec::with_capacity(items.len());
    for a in items {
        let mut row = Vec::with_capacity(items.len());
        for b in items {
            row.push(c.holds(&mut vec![(scope[0].clone(), a.clone()), (scope[1].clone(), b.clone())])?);
        }
        table.push(row);
    }
    Ok(fieldnum::congruence::not_equivalence(&table).map(|w| {
        let t = |k: usize| items[k].text();
        match w {
            fieldnum::congruence::Broken::Reflexive(a) => format!("反射律をみたしません（{} が自分と同じ仲間でない）", t(a)),
            fieldnum::congruence::Broken::Symmetric(a, b) => format!("対称律をみたしません（{} と {} の片方の向きだけ）", t(a), t(b)),
            fieldnum::congruence::Broken::Transitive(a, b, c) => format!("推移律をみたしません（{} と {}、{} と {} は仲間なのに、{} と {} は仲間でない）", t(a), t(b), t(b), t(c), t(a), t(c)),
        }
    }))
}
