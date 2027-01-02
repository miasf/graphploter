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

- 2026-12-29（core のテストの実行ファイル 493 個のころ）: 全部を 1 回で組み立てると、実行ファイルだけで 58 GB になり、容量を使い切ってリンクが落ちる。
  100 個ずつ `cargo test --no-run --profile fasttest --test 名前 …` で組み立て、流したら消す（5 組で 12 分ほど）
- `--example` と `--test` を 1 つの命令に並べると、パニックの扱いが違うのでライブラリが 2 つ同時に組み立てられ、メモリ不足で落ちる。別々に流す（1 つ 9 分）。
  `cargo test --lib` は `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1` なら通る（33 分）。sympy は `pip install sympy` で入る
- 2026-12-29（rustc 1.100）: ライブラリの組み立てが 12〜13 GB を使う。`CARGO_INCREMENTAL=0` が無いと落ち、テスト用（巻き戻しつき）は 4 並びでも落ちた。
  スワップを足せる（`fallocate -l 12G F && chmod 600 F && mkswap F && swapon F`）。`CARGO_BUILD_JOBS=2` で 1 回 20 分ほど。一度できれば、結合テストは 90 個ずつ 6 組で 20 分

- 2026-12-29: `npm run wasm -- --fast` が 15 GB では足りずに止まることがある。CI と同じように予備のメモリを足すと通る:
  `fallocate -l 12G /swap-build && chmod 600 /swap-build && mkswap /swap-build && swapon /swap-build`。並べる数を 2・最適化を 1 に下げて 16 分 30 秒だった
  （`CARGO_BUILD_JOBS=2 CARGO_PROFILE_WASM_FAST_OPT_LEVEL=1 npm run wasm -- --fast`）
- 今の cargo は、テストの実行ファイルを `target/fasttest/deps/` でなく `target/fasttest/build/graph-core/<番号>/out/名前-<番号>` に置く。
  60 個ずつ `cargo nextest run --cargo-profile fasttest --test 名前 …` で流すと 1 組 2 分ほど（初めの 1 組だけ本体の組み立てに 15 分）で、流したら out/ の実行ファイルを消す（1 組 5.5 GB）
- 2026-12-29（xv3）: 途中の確かめは、予備のメモリを足し、`CARGO_INCREMENTAL=0 CARGO_PROFILE_FASTTEST_OPT_LEVEL=1 CARGO_PROFILE_FASTTEST_LTO=off CARGO_PROFILE_FASTTEST_CODEGEN_UNITS=64` で
  本体と触ったテスト 5〜6 個が 9〜12 分（4 並べで 11 GB）。型の誤りだけなら `cargo check` が 3 分。`--example` の道具は本体がもう 1 回要るので、`core/tests/` に一時の写しを置いて `--test` で組み立てると 1 回で済む
- 2026-12-30（tp8）: 予備のメモリ 12 GB を足し、差分の組み立て（incremental）を切らずに
  `CARGO_PROFILE_FASTTEST_OPT_LEVEL=1 CARGO_PROFILE_FASTTEST_LTO=off CARGO_PROFILE_FASTTEST_CODEGEN_UNITS=64` で組み立てると、初回 13 分・`core/src` を直した後は 6 分ほど
  （ほかの重い仕事と同時だと 12 分）。式だけの読みと計算は、`#[path]` で自分のファイルを読む小さな箱を一時置き場に作れば、数秒で試せる
- 2026-12-31（ka1）: `Cargo.toml` に一時の `[[test]] name = "zz_answers" path = "examples/row_answers.rs" harness = false`（`row_digest.rs` も）を足すと、道具とテストが同じ本体を使い、組み立てが 1 回で済む
  （コミットには入れない）。直す前の実行ファイルを取っておけば、`core/tests/data/*.txt` の行の答えを前後で比べられる（4,178 行を 4 並べで 2 分ほど）。型の誤りだけなら、差分の `cargo check --lib` が 35 秒ほど。
  組み立てを途中で止めたときは、cargo だけでなく rustc も残っていないかを見る（10 GB を持ったまま残る）
- 2027-01-01（kc5）: 途中の確かめだけなら最適化を切ると速い。`CARGO_PROFILE_FASTTEST_OPT_LEVEL=0`（LTO off・64 単位）で、`core/src` を直した後の本体と `row_answers` が 3〜4 分・8 GB ほど
  （行の答えは同じ。1 行の時間は 2〜3 倍）。速さと全体のテストは、最適化を付けた版で見る。流している実行ファイルは上書きできないので、写しを流す
- 2027-01-01（kc23）: core の結合テストの全部は、CI と同じ分け方で 1 回で流せる: `core/` で `CARGO_PROFILE_FASTTEST_LTO=off bash ../.github/test-part.sh 2 2`
  （組み立て 17 分・流す 13 分。8,511 個）。終わったら `core/tests/zz_group_*.rs` を消す。本体の中のテストは `1 2`
- 2027-01-02（kc24）: 全部の表（2 万 8 千行）の前後比べは、1 回目だけ両方の版で流し、2 回目からは、前の版で「成り立つ（真）」と言い切っていない行（1 万 4 千行）だけを流すと 1 分 40 秒で済む
  （新しい段が、ほかの段の答えの無い行だけを受けるとき）。全部のテスト（実行ファイル 642 個）は、60 個ずつ流して消すと 11 組で 28 分
- 2027-01-02（kc37）: 途中の確かめ用に、最適化なし（`CARGO_PROFILE_FASTTEST_OPT_LEVEL=0`・LTO off・64 単位）の組み立てを `CARGO_TARGET_DIR=target/dbg` に分けて持つと、
  `core/src` を直した後の `--example row_table` が 2 分〜2 分半（最適化ありの組み立てとテストの結果を消さない）。答えの表の全部（2 万 9 千行）は 4 並べで 13 分、最適化ありなら 5 分
- 2027-01-02（kc37）: `view_steps::other_ways_to_write_it` は終わらない（`G_1(t)=t`・`G_(k)(s)=G_(k-1)(s)+k` の下の `y=G_4(x)`。`textbook/subscripted_maps.rs` の `opened` が、自分を使う定義を開き続ける。
  既定の枝 d0014c241 でも同じ）。全体のテストは、その処理だけを止めると終わりまで進む

## 共通の決まり（実装の担当はここを読む。2026-12-23）

一人で最後まで進め、途中で質問せずに、決められない所は指示書のおすすめの側に決めて記録する。

**始め方**: CLAUDE.md → AGENTS.md → このファイル → 担当のステップの指示と、そこに出てくる記録 → 触る所のコードと、その頭の説明 → `docs/ui-layout.md`。

**守ること**

- 同じころに、ほかの担当も動いている。`latex.ts`・`parser/`・`expand.rs`・`views/mod.rs`・`App.svelte` は、読みや口が足りないときだけ、小さく、まとまった 1 か所に足す。新しい中身は新しいファイルに置く
- 今までの読み方・図を変えない。変えるのは、指示に書いてある所と、今は誤りの行だけ。`core/examples/row_digest.rs` で、今あるサンプルの行の図と種類の文が変わらないことを確かめる
- 1 つの題材だけの機能にしない。自分の式を入れても動き、ほかの機能（∈・∪・測度・スライダー・▶・表・名前を付ける）と組み合わせられる形にする
- テストを先に書く。答えは手計算で。指示の例のほかに、自分の例を 15 以上（名前・同名のスライダー・端の開閉・空・退化した形を変えて）
- 新しく打った行は、画面からは少し違う文（集合の印のある `A=⦃x∣x∈([0,2])⦄` など。`latex.ts` の `latexToSetText`）で届く。保存した行の文と両方でテストする
- 数に上限を付けない。長くかかる計算は時間で区切って続きを足す（`core/src/timing.rs`）。時計に頼るテストは書かない（機械の速さで結果が変わる）
- 途中までの調べで「真」「偽」と言わない。黙って違う答えを出さず、分からなければ「数値では決められません」と書く
- 仮の値を入れて試し読みするときは、その文字を「使ったスライダー」に数えない（`expand::without_param`）
- スライダーを動かすたびに GLSL が変わらないようにする（変わる数は uniform で。`equation.rs` の `LooseNumbers`）。領域を描く機能は、スライダーの範囲の全部で `gpu2d_glsl()` が 1 通りかをテストで見る（例: `set_math.rs` の `sliders_do_not_rebuild_the_shader`）。クラウドの Chrome では遅さで気づけない
- 足した記法・関数には、キーか長押しの入れ口を必ず置く。押して入る式で本当に描けることを確かめる
- サンプル: スライダーの名前に w・x・y・z・t・r を使わない／開いたときに図が画面に大きく映る／ほかの行の塗りに隠れない／題は自分の言葉／動かせるものがある／スライダーの動く範囲の全部で誤りが無い。README と `sampleTopics.test.ts` の数も直す
- ⚙ や説明を足しても、押す前後でほかの欄の位置が動かない。幅 390 の画面ではみ出さない
- LaTeX やバックスラッシュを含むファイルは、Bash のヒアドキュメントで書かずに Write で書く
- 重い組み立てを 2 つ同時に流さない（メモリが足りなくなる）。`cargo nextest run` を 1 回で流すと、ライブラリの組み立てが 2 つ並んでメモリ不足（15 GB）で落ちることがある。`cargo nextest run … --lib` と `--test '*'` に分けるか `CARGO_BUILD_JOBS=1` を付ける（2026-12-25）。途中は触った所のテストだけ。最後に 1 回、全部を流す: core は `cargo nextest run --cargo-profile fasttest < /dev/null`、web は `npm run wasm -- --fast`・`npm run check`・`npm test`。長いテストを裏で流したときも、結果を見るまで返事を終えない
- Chrome で絵を撮って、自分の目で見る（上の `xvfb-run`）
- push するのは自分の枝だけ。既定の枝・main・ほかの枝には push しない。PR・issue・コメントは作らない。`git stash` は使わない。動いた所で一度 push しておく
- 個人の情報や、外の資料の文・題・例の番号を書かない。コミットの文は日本語で、終わりに `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`

**終わり方**: 文書の進み具合の表の自分の行を「済み」（一部なら、どこまでか）にし、記録に自分のステップの節を作って、作ったもの・計画との違い・足りない口・測った数・手元で見る式を書く。push して、最後に何をしたかを短く報告する。
