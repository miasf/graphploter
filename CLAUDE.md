# Claude Code への決まり

@AGENTS.md

## 続けて進める

- ステップ（または「続き」と頼まれた作業）が終わったら、テスト・手元のブラウザでの確認・コミット・マージ（`AGENTS.md`）まで済ませ、
  **聞かずに、次に実装できるステップへ進む**。次のステップは `docs/plan-roadmap.md` の進み具合と、各指示書の「おすすめの順番」で決める
- 利用者の判断が要るステップ（指示書に「始める前に利用者に確かめる」とあるもの・決めごとが決まっていないもの）は飛ばして、ほかのステップへ進む。
  質問は区切り（下）でまとめて、おすすめを付けて聞く
- 止まるのは次のときだけ: 実装できるステップが残っていない・判断待ちのステップだけになった・マージが衝突した・push が拒まれた・
  自分の変更で落ちたテストが直せない
- 進み具合（指示書の 0 章の表、`docs/plan-roadmap.md` の進み具合の行）は、ステップごとに書く（会話が切れても「続き」の一言で再開できるように）

## ステップの担当（モデルと effort）

- 実装のステップは、指示書の「担当」の段階を `docs/agent-tiers.md` の表で引き、そのモデル・effort の作業者（サブエージェント）に任せる
  （A: Opus 5.5・xhigh、B: Opus 5.5・high、C: Sonnet 5.5・medium、P: Fable 5.2・high。使えなければ表の第 2 候補と「下げるときの決まり」）。
  **ただし `docs/agent-tiers.md` の 2.1 を優先する**: Opus 5.5 が中心で、Fable は迷いの大きい計画・分析だけ、同時に 1 本まで（2026-12-03 に利用者が決めた）
- 作業者には、作業ブランチの名前・指示書の節・完了の条件・壊してはいけないものを渡し、テストとコミットまでさせる（push・マージはさせない）。
  作業者が動いている間、この会話では同じ作業ツリーのファイルを触らない
- 作業者が終わったら、この会話で結果を読み、テストを流し直し、手元のブラウザで確かめてからマージする。小さな直しは、この会話で直接してよい

## 一区切りのデバッグ

区切り = 指示書の系列（文書 4 の B 系列など）か、文書 1 つが全部終わったとき。次のステップへ進む前に:

1. `core/` で `cargo test --profile fasttest --no-fail-fast`、`web/` で `npm run check` と `npm test`
   （fasttest は release から LTO を切った版。組み立てが 1673 → 149 秒。2026-12-09。`core/Cargo.toml`）
2. 手元のブラウザ（Chrome。Playwright の `channel: 'chrome'`、画面ありで本物の GPU を使う）で全部のサンプルを一巡し、
   誤り・console のエラー・落ち着くまでの時間を見る。`web/` で `npm run wasm`（`--fast` を付けない。時間を残すため）、vite を 5173 以外で立て、
   `node ../tools/motion-check/check.cjs --url http://localhost:ポート --fast`（`?bench=1&set=samples&motion=0`。視点を回す測り・
   Q10 の絵・カーソルの応答を飛ばす。317 個で 20.8 → 12.8 分。2026-12-16）。表と時間の内訳は OS の一時置き場の
   `graphploter-motion-check/fast.md`（終わりに場所を出す）。Q10 の記録（`docs/visual/motion/`）を取り直すときだけ `--fast` を外す
3. その系列で足した機能を、実際に操作して確かめる（スライダー・▶・⚙ の項目・保存して開き直す）
4. 見つけた不具合を直し、再発を防ぐテストを足す。すぐ直せないものは、まず今も再現するかを確かめ、再現すれば
   GitHub の issue（`gh issue create`。再現の式・期待と実際・原因の見込み）と、失敗するテスト（`#[ignore = "#番号: …"]`）に残す。
   `docs/debug-log.md` にも番号を書いて、区切りの報告で伝える（debug-log だけだと埋もれる。2026-12-10 に利用者と決めた）
5. この会話（本体）は effort high で動いている。原因が 1 時間ほど追っても分からない不具合は、本体で抱えずに Opus 5.5・xhigh の作業者に調査を任せる
   （再現の手順・分かったこと・試したことを渡す）

開発サーバーは 5173 以外のポートで立てる（5173 は利用者が使っていることがある）。終わったら止める。

## 道具

- 画面の確かめは、毎回 Playwright の台本を書かずに `web/scripts/check.cjs` を使う（使い方はファイルの頭。
  例: `node scripts/check.cjs --base http://localhost:5185 --sample ガウス --wait 3000 --rows --scene`）。絵は要るときだけ撮る
- LaTeX・正規表現（`\sqrt`・`\d` など）を含むスクリプトや文書は、Bash のヒアドキュメントで書かずに Write でファイルにしてから実行する
  （この環境ではバックスラッシュが減ることがある。`.claude/hooks/heredoc-backslash.cjs` が止める）

## 知っている揺れ

- 時間だけを測るテスト（`measuring_is_fast`・`lic_time`・`sl6_is_fast` など）は、ふだんの `cargo test` では飛ばす
  （`#[cfg_attr(not(feature = "timing"), ignore = …)]`。2026-12-04 に利用者が決めた。作業者が何人も同時にビルドすると CPU が埋まって落ち、流し直しが無駄だったため）。
  区切りの静かなときに `cargo test --release --features timing` で流す（時間の上限は release で決めたので、fasttest にしない）。新しく時間だけを測るテストを足すときも、同じ印を付ける。
  正しさのテストの中でついでに時間を見ているもの（`completion_problems_agree_to_60_digits` など）は飛ばさない。落ちたら単独で流し直す
- 作業者は、途中では触った所のテストだけを流し、全体（`cargo test --profile fasttest --no-fail-fast`・`npm run check`・`npm test`）は最後に 1 回だけ流す。
  マージの後に本体でもう一度全体を流す
- 時間で描き方を変える所（`mesh.rs` の `base_ms`）があるので、2 つのメッシュを比べるテストは `graph_core::mesh::set_fixed_timing(true)` を立てる
- `npm run test:gpu` は手元の Chrome と GPU を使うので、**同時に 2 つ流さない**（2026-12-11 に 2 人の作業者が同時に流し、G3 の `complex.cjs` で何も出さずに止まった）。
  流す前に、ほかの作業ツリーの test:gpu が動いていないかを確かめる（PowerShell: `Get-CimInstance Win32_Process -Filter "name='node.exe'" | ? CommandLine -match 'gpu-'`）。
  動いていれば終わるのを待つ。止まったら自分の分のプロセス（node・Chrome）だけを止めて流し直す
  （原因の 1 つは、ほかの画面ありの Chrome の裏に回った検査の窓の描画が止まることだった。`tools/gpu-g3/browser.cjs` に裏に回っても遅くしない指定を足した）
