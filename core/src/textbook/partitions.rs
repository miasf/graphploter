//! 分割から決まる関係 $x\sim y\iff\exists A\in P\,(x\in A\land y\in A)$（文書 42 の ST7）。$P=\{\{1,2\},\{3\}\}$ が集合を並べたものなら、$A$ を 1 つずつ入れた
//! 「または」に開く。関係の定義の中でも使えるので、$X/{\sim}=P$ と、商から元の分割に戻ることも確かめられる

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 開く集合の数の上限（これより多いと、条件の文が大きくなりすぎる）
const MOST: usize = 60;

/// 集合を並べた集合の、元の集合
fn blocks(text: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let t = bare(text);
    let inner = match name_of(t) {
        Some(n) => {
            let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|p| p.1))?;
            braced(bare(right))?
        }
        None => braced(t)?,
    };
    if !split(inner, |c| c == '∣').len().eq(&1) {
        return None;
    }
    let list = split(inner, |c| c == ',');
    let set = |t: &&str| bare(t) == "∅" || braced(bare(t)).is_some_and(|i| !i.contains(['⦃', '∣']));
    (list.len() <= MOST && list.iter().all(set)).then(|| list.iter().map(|t| bare(t).to_string()).collect())
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const HEAD: &str = "@exists(";
    if !line.contains(HEAD) || !line.contains('⇔') || crate::parser::relation_head(line).is_none() {
        return Ok(None);
    }
    let Some(k) = line.find(HEAD) else { return Ok(None) };
    let open = k + HEAD.len() - 1;
    let one = || {
        let end = open + matching(&line[open..])?;
        let (v, set) = line[open + 1..end].split_once('∈')?;
        let list = blocks(set, sheet)?;
        // ∃ の届く所は、囲む括弧の終わりか、行の終わりまで
        let rest = &line[end + 1..];
        let mut depth = 0i32;
        let stop = rest.char_indices().find(|(_, c)| {
            depth += i32::from("([⦃{".contains(*c)) - i32::from(")]⦄}".contains(*c));
            depth < 0
        });
        let stop = stop.map_or(rest.len(), |p| p.0);
        let (body, v) = (&rest[..stop], v.trim().to_string());
        let all = list.iter().map(|b| crate::algebra::put(body, &[&v], &[b.clone()]).map(|t| format!("({})", t.trim()))).collect::<Option<Vec<_>>>()?;
        let all = if all.is_empty() { "(0=1)".into() } else { all.join("∨") };
        Some((format!("{}({all}){}", &line[..k], &rest[stop..]), name_of(bare(set))))
    };
    let Some((out, name)) = one() else { return Ok(None) };
    super::depends(&out, name.into_iter().collect());
    Ok(Some(out))
}
