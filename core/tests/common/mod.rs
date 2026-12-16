//! テストで共有する道具（`mod common;` で読む。これ自体はテストの実行ファイルにならない）
#![allow(dead_code)]

/// 互いに独立な `items` を CPU の数のスレッドに分けて `f` にかけ、結果を `items` の順に返す。
/// 各スレッドの始めに `init` を 1 回呼び、その値（定義を入れた印など、スレッドごとの状態）を `f` に渡す。
/// 順に 1 本で回すのと確かめる中身は同じで、時間だけを縮める（1 つのテストが長いと、nextest でもそのテストが全体の時間を決めるため）。
/// 時間で描き方を変える所（メッシュの `base_ms`）を通るテストには使わない（並べると CPU の取り合いで結果が変わりうる）。
/// 空いたスレッドが次の項目を取る（重い項目が固まっていても偏らない）。スレッドの中のパニックは、そのまま呼んだ側に伝える
pub fn in_parallel<T: Sync, S, R: Send>(items: &[T], init: impl Fn() -> S + Sync, f: impl Fn(&S, &T) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, items.len().max(1));
    let next = AtomicUsize::new(0);
    let mut out: Vec<Option<R>> = (0..items.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let (init, f, next) = (&init, &f, &next);
        let handles: Vec<_> = (0..n)
            .map(|_| {
                s.spawn(move || {
                    let state = init();
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(i) else { break done };
                        done.push((i, f(&state, item)));
                    }
                })
            })
            .collect();
        for h in handles {
            for (i, r) in h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)) {
                out[i] = Some(r);
            }
        }
    });
    out.into_iter().map(|r| r.expect("結果が無い")).collect()
}
