# クラウドの作業者の環境（2026-12-22 に確かめた）

Claude Code のクラウドの実行環境（人の見ていない予定の実行）で、実装・テストがどこまでできるかの下調べ。
`uname -a`: `Linux vm 6.18.44-fc-v3140 #1 SMP PREEMPT_DYNAMIC x86_64 GNU/Linux`。リポジトリは `/home/user/graphploter`（既定のブランチが取り出してある）

| 項目 | 使えるか | 時間・結果 |
|---|---|---|
| CPU・メモリ・ディスク | 4 個（Xeon 2.1 GHz）・15 GB（スワップなし）・空き 60 GB | — |
| Rust（stable） | 入っている（1.97.0） | wasm32 の標準ライブラリは無く、`rustup target add wasm32-unknown-unknown` が 4 秒 |
| cargo-nextest | 無い → 入れた（0.9.154） | `cargo install --locked` は 3 分 37 秒。GitHub の配布のバイナリなら 1 秒で落とせる（get.nexte.st は 403） |
| core の組み立て（fasttest。初回） | できる | 5 分 58 秒（始めのうち npm ci などの軽い作業と同時） |
| core のテスト（nextest） | できる | 253 秒。2305 個通過・落ちた 0・飛ばした 118（Windows の手元と同じ数） |
| wasm-pack | 無い → 入れた（0.15.2） | GitHub の配布のバイナリで 1 秒 |
| `npm ci` | できる | 3 秒 |
| `npm run wasm -- --fast`（初回） | できる | 4 分 41 秒（wasm-bindgen-cli の組み立てを含む） |
| `npm run check` | できる | 27 秒。誤り 0・警告 0 |
| `npm test` | できる | 14 秒（check と同時）。115 ファイル全部通過 |
| 画面の確かめ（`check.cjs`） | `xvfb-run -a` を付ければ動く | 15 秒。$z = x^2 - y^2$ が描け、console の誤り 0、絵も撮れた |
| WebGL2 | 動く（ソフトウェアの描画 SwiftShader） | 本物の GPU ではない |
| 作業用のブランチの push | できる | `claude/fix-376`（このファイルのコミット） |

## 注意

- `check.cjs` は画面ありの Chrome（`/usr/bin/google-chrome`）を起こすので、そのままでは「Missing X server or $DISPLAY」で止まる。
  例: `xvfb-run -a node scripts/check.cjs --base http://localhost:5191 --type 'z=x^2-y^2' --wait 3000 --rows --shot a.png`
- `npm run test:gpu` と、描く時間・GPU の測りは、クラウドの結果を手元の数と比べない（SwiftShader。test:gpu は試していない）
- 環境は毎回作り直しになる。nextest と wasm-pack は GitHub の配布のバイナリを `~/.cargo/bin` に置くのが速い
  （`github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.154/cargo-nextest-0.9.154-x86_64-unknown-linux-gnu.tar.gz`・
  `github.com/wasm-bindgen/wasm-pack/releases/download/v0.15.2/wasm-pack-v0.15.2-x86_64-unknown-linux-musl.tar.gz`）
- 最初の準備から全体のテストが終わるまで 10〜12 分、WASM と画面の確かめまで入れて 20 分ほど。残るのは push したブランチだけ
- 1 つのコマンドは 10 分までなので、組み立てと全体のテストは裏で流す
- ヒアドキュメントのバックスラッシュを止めるフック（`.claude/hooks/heredoc-backslash.cjs`）はクラウドでも効く
