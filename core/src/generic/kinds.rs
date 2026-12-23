//! 引数の種類の表（文書 29）。種類を足すときは、[`KINDS`] に 1 項目を足す: 本体でどう使われていればこの種類か・何を渡せるか・
//! どう具体化するか。呼び出しを探す所・束縛の付け替え・名前付けは、種類を知らずに動く

use super::body::Scan;
use super::{World, MARK};
use crate::parser::Tok;

/// 引数の種類
pub(crate) struct Kind {
    /// 説明と誤りの文での呼び名
    pub label: &'static str,
    /// 使い方の例で渡すもの
    pub example: &'static str,
    /// 本体で、この文字がこの種類として使われているか（数としても読めてよい）
    pub(super) used: fn(&Scan, &str) -> bool,
    /// 使われ方だけで、この種類と決まるか（渡していなくても、数の関数として描かない）
    pub(super) sure: fn(&Scan, &str) -> bool,
    /// 渡した文を、この種類で受ける（受けないなら None。次の種類か、数として見る）
    pub(super) take: fn(&mut World, &str, &[String]) -> Result<Option<Taken>, String>,
}

/// 渡したものの具体化
#[derive(Debug, Clone, Default)]
pub(super) struct Taken {
    /// 本体の文字に替わる文（名前 1 つか、括弧で囲ったまとまり）
    pub text: String,
    /// 隠れた名前に入る字（同じものを渡した呼び出しは、同じ定義を使う）
    pub key: String,
    /// 引数として残す数（点の成分）。空なら `text` を入れる
    pub numbers: Vec<String>,
    /// 文の中の名前と、そのうち呼び出した所だけの文字（具体化した定義の引数に足す）
    pub names: Vec<String>,
    pub locals: Vec<String>,
}

impl Taken {
    /// 文をそのまま入れる
    pub(super) fn text(world: &World, text: String, locals: &[String]) -> Taken {
        let scan = Scan::new(&text);
        let names = scan.as_ref().map_or(Vec::new(), Scan::names);
        let mut own = scan.as_ref().map_or(Vec::new(), |s| world.local_letters(s));
        own.extend(locals.iter().filter(|l| names.contains(l) && !own.contains(l)).cloned().collect::<Vec<_>>());
        Taken { key: key(&text), text, numbers: Vec::new(), names, locals: own }
    }

    /// 数の式を、括弧で囲って入れる
    pub(super) fn inline(world: &World, text: &str, locals: &[String]) -> Taken {
        Taken::text(world, format!("({text})"), locals)
    }
}

/// 種類の表（上から順に、受けたものに決まる）
pub(super) const KINDS: &[Kind] = &[Kind { label: "関数", example: "g", used: called, sure: surely_called, take: function }];

/// 隠れた名前に入れる字: 英字だけの短い文はそのまま、ほかは文のハッシュを英字で
fn key(text: &str) -> String {
    let bare = text.trim().trim_matches(['{', '}']);
    if !bare.is_empty() && bare.chars().all(char::is_alphabetic) {
        return bare.to_string();
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes().filter(|b| !b.is_ascii_whitespace()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    let mut out = String::from("h");
    for _ in 0..13 {
        out.push(char::from(b'a' + (h % 26) as u8));
        h /= 26;
    }
    out
}

// ---------------------------------------------------------------------------
// 関数
// ---------------------------------------------------------------------------

/// 文字が呼び出し `f(…)`・`f'`・`f∘g`・`f^(-1)`・命令の引数（`@taylor(f,…)`）に使われているか
fn called(body: &Scan, f: &str) -> bool {
    body.uses(f).any(|k| matches!(body.tok(k + 1), Some(Tok::LParen)) || operated(body, k))
}

/// 積には読めない使われ方か
fn operated(body: &Scan, k: usize) -> bool {
    matches!(body.tok(k + 1), Some(Tok::Prime | Tok::Compose))
        || k > 0 && body.tok(k - 1) == Some(&Tok::Compose)
        || k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && matches!(body.tok(k - 2), Some(Tok::Op(o)) if matches!(o.as_str(), "taylor" | "fourier"))
}

/// 関数と決まる使われ方: 積に読めないもの・入れ子の呼び出し `f(f(x))`・関数によく使う文字
fn surely_called(body: &Scan, f: &str) -> bool {
    let usual = matches!(f, "f" | "g" | "h" | "F" | "G" | "H" | "phi" | "varphi" | "psi" | "Phi" | "Psi");
    body.uses(f).any(|k| {
        operated(body, k)
            || body.tok(k + 1) == Some(&Tok::LParen) && (usual || body.close(k + 1).is_some_and(|end| body.uses(f).any(|j| k < j && j < end && body.tok(j + 1) == Some(&Tok::LParen))))
    })
}

fn function(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    if scan.len_tokens() == 1 {
        match scan.tok(0) {
            Some(Tok::Var(v)) if world.functions.contains(v) && !locals.contains(v) => return Ok(Some(Taken::text(world, arg.trim().into(), locals))),
            // 組み込みの関数は、隠れた定義 1 つに
            Some(Tok::Func(_) | Tok::Recip(..)) => {
                let name = arg.trim();
                let key = format!("{name}{MARK}").chars().filter(|c| c.is_alphabetic()).collect();
                let text = world.hide(key, "x", &format!(" {name} (x)"), true);
                return Ok(Some(Taken::text(world, text, locals)));
            }
            _ => return Ok(None),
        }
    }
    let functions = world.functions.iter().filter(|f| !locals.contains(f)).cloned().collect();
    if !scan.uncalled(&functions) {
        return Ok(None);
    }
    // 関数の式 `f∘g`・`2f+g`・`f'` は、引数の無い定義 `h=f∘g` と同じ
    let own = Taken::text(world, arg.trim().into(), locals);
    if !own.locals.is_empty() {
        return Err(format!("関数の式 {} の {} は、この場所だけの文字です。関数を先に定義してください", arg.trim(), own.locals.join(", ")));
    }
    let text = world.hide(format!("{}{MARK}", own.key), "", arg.trim(), true);
    let mut out = Taken::text(world, text, locals);
    out.names.extend(own.names);
    Ok(Some(out))
}
