//! 行の文の入れ子の深さ（スタックの守り）。
//!
//! 式の木は、括弧・関数・べきの中へ 1 段、和・積・「かつ」の項 1 つごとに 1 段深くなり（1+1+1 は (1+1)+1）、木をたどる関数はどれも、
//! 深さの分だけスタックを積む。スタックには限りがあり、あふれると WASM ごと止まって、ほかの行も計算できなくなる。
//! そこで、行を読む前に文だけから深さを見積もり、スタックに入らない行は理由を書いて断る（[`check`]）。
//!
//! 見積もりは多めでよいが、少なく見積もってはいけない。項の数でなくスタックの大きさで決まる限りなので、
//! 並べた一覧・組（コンマで区切ったもの）は、いくつ並んでいても 1 段と数える。

/// 木の 1 段でたどる関数が積む大きさの見積もり（バイト。いちばん積む集合・論理の読み取りの 1 段）
const LEVEL: usize = 4096;
/// 行を読む前と、図を作る所で使う分（木の深さによらない）
const SPARE: usize = 256 * 1024;

/// 使えるスタックの大きさ。WASM は組み立てのときに決めた大きさ（`web/scripts/wasm.mjs` の `STACK`）
const STACK: usize = 4 * 1024 * 1024;

/// 読める深さ
pub const DEEPEST: usize = (STACK - SPARE) / LEVEL;

/// 定義を開いた後の式の深さ（z_{500} を漸化式から式に開くと 1,500 段）。字句から読む段を通らないので、1 段で積む大きさは半分もない
pub const DEEPEST_OPENED: usize = 2 * DEEPEST;

/// 文の木の深さの見積もり
pub fn of(text: &str) -> usize {
    /// 括弧 1 つの中: 今の区切り（コンマなど）の中の項の数・その中でいちばん深い括弧・閉じた区切りの深さの最大
    #[derive(Default)]
    struct Level {
        terms: usize,
        inner: usize,
        done: usize,
    }
    impl Level {
        fn cut(&mut self) {
            self.done = self.done.max(self.terms + self.inner);
            (self.terms, self.inner) = (0, 0);
        }
    }
    let mut levels = vec![Level::default()];
    let mut deepest = 0;
    // 直前の字が、名前・数の続きか
    let mut word = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let at = levels.last_mut().expect("1 つはある");
        match c {
            '(' | '[' | '⟦' | '⦃' | '⟨' | '{' => {
                at.terms += 1;
                levels.push(Level::default());
                deepest = deepest.max(levels.len());
                word = false;
            }
            ')' | ']' | '⟧' | '⦄' | '⟩' | '}' => {
                at.cut();
                let d = at.done + 1;
                // 余分に閉じた括弧は、段を戻さない
                if levels.len() > 1 {
                    levels.pop();
                    let up = levels.last_mut().expect("1 つはある");
                    up.inner = up.inner.max(d);
                }
                word = false;
            }
            ',' | ';' | '\n' => {
                at.cut();
                word = false;
            }
            // 数は 1 つの項
            _ if c.is_ascii_digit() || c == '.' => {
                if !word {
                    at.terms += 1;
                }
                word = true;
            }
            // 1 文字ずつの名前の掛け算 abc は 3 項、sin( は 1 項
            _ if c.is_alphabetic() || c == '@' => {
                let mut run = 1;
                while chars.next_if(|c| c.is_alphabetic() || *c == '_').is_some() {
                    run += 1;
                }
                // sin( の名前の分は、括弧の 1 項に入っている
                at.terms += if chars.peek() == Some(&'(') { 0 } else if c == '@' { 1 } else { run };
                word = false;
            }
            // 前に付く記号は、それだけで 1 段
            '-' | '¬' | '∂' | '∁' | '\'' => {
                at.terms += 1;
                word = false;
            }
            _ => word = false,
        }
    }
    while let Some(mut l) = levels.pop() {
        l.cut();
        match levels.last_mut() {
            Some(up) => up.inner = up.inner.max(l.done + 1),
            None => deepest = deepest.max(l.done),
        }
    }
    deepest
}

/// スタックに入る深さか。入らなければ、行に出す誤り
pub fn check(text: &str) -> Result<(), String> {
    // 字の数より深くはならない
    if text.len() <= DEEPEST {
        return Ok(());
    }
    let d = of(text);
    if d > DEEPEST {
        return Err(format!("式の入れ子が深すぎます（括弧と、つないだ項を合わせて約 {d} 段。{DEEPEST} 段まで計算できます）。途中の式に名前を付けて、行を分けてください"));
    }
    Ok(())
}

/// 行を書き直してから読み直すことを、これより重ねない。ふつうは 2〜3 回で終わる。書き間違いの行は、書き直しても同じ形のまま残って
/// いつまでも続くことがある（1 回で 80 KB ほど積むので、50 回でスタックがあふれる）
const REWRITES: usize = 16;

thread_local! {
    static REWRITING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 書き直して読み直している間の印（捨てると 1 つ戻る）
pub(crate) struct Rewriting(());

impl Rewriting {
    /// 重ねすぎなら None
    pub(crate) fn enter() -> Option<Rewriting> {
        REWRITING.with(|r| {
            (r.get() < REWRITES).then(|| {
                r.set(r.get() + 1);
                Rewriting(())
            })
        })
    }
}

impl Drop for Rewriting {
    fn drop(&mut self) {
        REWRITING.with(|r| r.set(r.get() - 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nesting_and_chains() {
        assert_eq!(of("x"), 1);
        assert_eq!(of("1+1+1"), 3);
        assert_eq!(of("((x))"), of("(x)") + 2);
        assert_eq!(of("sin(sin(sin(x)))"), 7);
        // 一覧の長さは深さにならない
        assert!(of(&vec!["1"; 5000].join(",")) <= 2);
        assert!(of(&format!("⦃{}⦄", (0..5000).map(|k| k.to_string()).collect::<Vec<_>>().join(","))) <= 3);
        // 閉じていない・余分に閉じた括弧でも、落ちずに数える
        assert_eq!(of(&"(".repeat(500)), 1000);
        assert!(of(&"⦄".repeat(500)) <= 1);
        assert!(of(&"¬".repeat(700)) >= 700);
    }

    #[test]
    fn refuses_only_what_overflows() {
        let nested = |n: usize| format!("{}x{}", "(".repeat(n), ")".repeat(n));
        assert!(check(&nested(200)).is_ok());
        assert!(check(&nested(5000)).unwrap_err().contains("深すぎます"));
        assert!(check(&vec!["1"; 300].join("+")).is_ok());
        assert!(check(&vec!["1"; 20000].join("+")).is_err());
        assert!(check(&vec!["1"; 20000].join(",")).is_ok());
    }
}
