# 文書 17: サンプルの欄（折りたたみ・検索・自分のサンプル）

2026-12-10 に利用者が出した案（文書 3 などでサンプルがこれから増えるので、欄ごとの折りたたみ・検索窓。利用者がサンプルを足せるようにし、元からあるものと区別が付く形に）。
実装は今の大きな区切り（`plan-roadmap.md` の 0 章）の後。

**実装の土台は出発点で命令ではない**。合わなければ直し、0 章の表に「計画との違い」を書く。

## 0. 進み具合（実装の記録）

| ステップ | 状態 | 計画との違い・数 |
|---|---|---|
| SH0 | まだ | |
| SH1 | まだ | |
| SH2 | まだ | |

## 1. 調べた結果（2026-12-10。コードを読んで確かめた）

- サンプルは `web/src/lib/samples.ts` の `SAMPLE_GROUPS: SampleGroup[]`（`{ title, samples: Sample[] }`）。2026-12-10 の時点で **24 の欄・222 個**。文書 3 の残り（F3・F4・I2〜I4・K・Y）でさらに増える
- 画面は `App.svelte` の `<details class="samples" open>`（7798 行あたり）。欄の題（`.sample-title`）の下にボタン（`.chip`）を全部並べるだけで、欄ごとの開け閉め・検索は無い
- 押すと `addSample(sample)`（5921 行あたり）: 今の式の最後に足す（空の行 1 つなら置き換え、同じ名前のパラメータは足さない、式 3 つ以上はフォルダにまとめる、`view`・`coord`・`slice`・`regions` などで見え方も変える）
- `Sample` の項目は多い（`view`・`coord`・`slice`・`integral`・`integralView`・`cut` など）。式 1 つは `SampleItem = { latex, options?: Partial<PlotItem>, param?, mapRow? }`
- 保存は 2 つ: `lib/library.ts`（グラフの一覧。localStorage の `graphploter:graphs`・グラフごとの鍵）と `lib/persist.ts`（`SavedState`・`SavedItem`・`isState`・共有リンク）。式 1 つの保存の形 `SavedItem` と、壊れたデータを弾く `isState` がある
- `samples.test.ts` が組み込みのサンプルを全部確かめている。`?bench=1&set=samples` は `SAMPLE_GROUPS` を全部描いて測る

## 2. 全体の決めごと

### 2.1 自分のサンプルとは（利用者が決めた。2026-12-10）

- **グラフの保存（一覧）に左右されない、どのグラフを開いていても使える共通の棚**。登録したときの式と設定を写して持つ（元のグラフを消しても変えても残る）
- 元からあるサンプルと**区別が付けばよい**（自分のブラウザの中だけ。ほかの人と共有する仕組みは作らない）

### 2.2 実装の土台（全体の作り）

| ファイル | 中身 |
|---|---|
| `web/src/lib/sampleShelf.ts`（新） | 自分のサンプルの読み書き（localStorage の `graphploter:samples`）・形の確かめ・書き出しと読み込み |
| `web/src/lib/sampleSearch.ts`（新） | 検索の正規化と当たり判定（純粋な関数。テストしやすく） |
| `web/src/lib/SamplePanel.svelte`（新） | サンプルの欄を `App.svelte` から切り出す（検索窓・欄ごとの折りたたみ・自分のサンプル） |
| `App.svelte` | `<details class="samples">` を `SamplePanel` に置き換える。`addSample` はそのまま使う |
| `ExpressionItem.svelte`・フォルダの行 | 「サンプルに入れる」のボタン |

```ts
// sampleShelf.ts
export interface UserSample {
  id: string            // newId()（library.ts と同じ作り方）
  label: string
  created: number       // Date.now()
  /** 式と設定（SavedItem の形。persist.ts の写し方を使い回す） */
  items: SavedItem[]
  /** 足りなければ次元を増やす（Sample.dims と同じ） */
  dims?: number
  /** 範囲の欄の中身（式が範囲の名前を使っているときだけ写す） */
  regions?: Record<string, string>
}
interface Shelf { version: 1; samples: UserSample[] }
export function loadShelf(): { samples: UserSample[]; broken: { label: string; reason: string }[] }
export function saveShelf(samples: UserSample[]): boolean   // 容量いっぱいなら false（画面で知らせる）
export function toSample(u: UserSample): Sample             // addSample にそのまま渡せる形に
export function exportShelf(samples: UserSample[]): string  // JSON
export function importShelf(text: string): UserSample[]     // 形を確かめる。同じ id は上書きせず別の id で足す
```

- 書くのは式と式ごとの設定（色・範囲・スライダー・⚙）と、要る次元・範囲の欄だけ。**見え方（回転・表示範囲・2D/3D）は写さない**（3 章 D1）
- 読み込むときは 1 個ずつ確かめ、だめなものは消さずに「壊れたサンプル」として薄いボタンで出す（押すと理由。消すボタンつき）

### 2.3 画面

- 欄の頭に検索窓（固定）。その下に「自分のサンプル」→ 組み込みの欄の順
- 自分のサンプルのボタンは、形を変えて区別する（例: 枠だけのボタン＋頭に ★）。組み込みは今の見た目のまま
- 欄の開け閉めは `<details>` を欄ごとに。開いている欄の題は localStorage に覚える（`graphploter:sampleOpen`）
- `docs/ui-layout.md` のとおり、欄を開け閉めしても検索窓・ほかの欄の題の位置が跳ばない（押した欄より上は動かない）。検索窓に打っても窓自体は動かない

## 3. 決めたこと（2026-12-10。**D1〜D8 は全部おすすめどおりに決定**（利用者「おすすめどおりで」））

| # | 決めたこと | 内容 |
|---|---|---|
| D1 | 自分のサンプルに写すもの | 式と式ごとの設定・要る次元・使っている範囲の欄だけ。回転・表示範囲・2D/3D は写さない（組み込みの `view` のように今の画面を変えると、足したときに今の式が隠れて驚く）。要望があれば後で「見え方も一緒に」の切り替えを足す |
| D2 | どこから登録するか | 行の ⧉ の隣と、フォルダの行に「サンプルに入れる」（フォルダなら中の式をまとめて 1 つ）。自分のサンプルの欄の頭に「今の式を全部」も置く |
| D3 | 名前 | 既定はフォルダの名前、無ければ最初の式の LaTeX（40 文字で切る）。登録のときに名前の欄を出し、後で ✎ で変えられる |
| D4 | 並べ替え・消す | 自分のサンプルの欄の ✎ で編集の状態にし、ボタンごとに 名前を変える・消す・上下 を出す。消すときは確かめる |
| D5 | 書き出し・読み込み | 入れる（SH2）。localStorage はブラウザの掃除で消え、ほかのブラウザに持っていけないため。JSON のファイル 1 つ |
| D6 | 検索の範囲 | サンプルの名前と欄の題。NFKC と小文字にそろえて部分一致（`²` も `2` で当たる）。式の LaTeX は探さない（`x` でほぼ全部が当たる） |
| D7 | 初めの開け閉め | 自分のサンプルは開く、組み込みの欄は全部閉じる（初めて開いた人は欄の題の一覧が見える）。検索中は当たった欄だけを開き、消すと元の開け閉めに戻す |
| D8 | 自分のサンプルの上限 | 数は決めない。localStorage がいっぱいなら登録を断って知らせる（グラフの一覧と同じ道） |

## 4. ステップの一覧

| ステップ | 内容 | 担当 | 前提 |
|---|---|---|---|
| SH0 | 欄の切り出し・欄ごとの折りたたみ・検索窓 | C（画面だけで、形が決まっている） | 無し |
| SH1 | 自分のサンプル（棚・登録・区別の見た目・壊れたサンプル） | B（保存の形と `addSample` へのつなぎ） | SH0 |
| SH2 | 編集（名前・消す・並べ替え）・書き出しと読み込み | C | SH1 |

おすすめの順番: SH0 → SH1 → SH2。

## 5. ステップごとの指示書

### SH0: 折りたたみと検索

- 触るファイル: `SamplePanel.svelte`（新）・`sampleSearch.ts`（新）・`App.svelte`・`sampleSearch.test.ts`（新）
- やること: 2.3 のとおり。検索は `matches(query, sample.label, group.title)`。当たりが 0 のときは「見つかりません」を 1 行
- やらないこと: 自分のサンプル（SH1）。サンプルの中身・並びは変えない
- 完了の条件:
  - `sampleSearch.test.ts`: 「ガウス」で「ガウス曲面…」に当たる・「x2」で「z = (x² − y²)/4」に当たる・欄の題で探すとその欄の全部・空の問い合わせは全部
  - ブラウザ（`web/scripts/check.cjs`）で、欄の開け閉めの前後で検索窓と上の欄の題の位置が同じ（座標を比べる）・開け閉めを開き直しで覚えている・console の誤り 0
  - `?bench=1&set=samples` が今までどおり全部を描く（欄が閉じていても）
- 壊してはいけないもの: `addSample` の動き・`samples.test.ts`・ベンチ

### SH1: 自分のサンプル

- 触るファイル: `sampleShelf.ts`（新）・`SamplePanel.svelte`・`ExpressionItem.svelte`・フォルダの行・`App.svelte`・`sampleShelf.test.ts`（新）
- やること: 2.2 の `UserSample` と棚。行・フォルダの「サンプルに入れる」（D2）→ 名前の欄（D3）→ 棚に足す。自分のサンプルの欄に区別した見た目で並べ、押すと `addSample(toSample(u))`。壊れたものは薄いボタン（2.2）
- やらないこと: 見え方を写す（D1）・共有
- 完了の条件:
  - `sampleShelf.test.ts`: 書いて読むと同じ・壊れた 1 個があっても残りは読める・`toSample` の結果を `addSample` と同じ確かめ（`samples.test.ts` の確かめを関数にして使い回す）に通す
  - ブラウザで: 式 3 つのフォルダを登録 → グラフの一覧で別のグラフを開く → 自分のサンプルを押すと同じ式・色・スライダーで足される → 元のグラフを消しても残る → 開き直しても残る
  - 組み込みと見た目で区別が付く（絵を撮って見る）。console の誤り 0
- 壊してはいけないもの: グラフの一覧の保存（`library.ts` の鍵を触らない）・組み込みのサンプル・ベンチ（自分のサンプルは測らない）

### SH2: 編集・書き出しと読み込み

- やること: D4 の編集の状態。D5 の JSON の書き出し（ダウンロード）・読み込み（ファイルを選ぶ）
- 完了の条件: 書き出したファイルを、棚を空にしてから読み込むと同じ並び・同じ中身。同じ id を 2 回読み込んでも上書きせず 2 つになる。消すときに確かめる。編集の状態の出入りで欄の位置が跳ばない
- README: 自分のサンプルの段落（登録・区別・書き出し）

## 6. 危ない所

- 式の保存の形（`SavedItem`）が後で変わると、古い自分のサンプルが読めなくなる。`persist.ts` の古いデータの読み方（無い項目は既定）を使い回し、読めないものは消さずに薄く出す
- 自分のサンプルは利用者が書いた式なので、重い式・止まる式もある。足すときは組み込みと同じ道（描くのは Worker）なので画面は止まらない。`addSample` の中で同期の重い計算をしない
- 欄を切り出すと、`addSample` が見ている App の状態（`items`・`space` など）とのつなぎが変わる。`SamplePanel` は「押されたサンプルを返す」だけにして、足す処理は App に残す

## 7. ほかの計画との関係

- 文書 3 などで足すサンプルは、今までどおり `samples.ts` の欄に足すだけ（この計画の後も同じ）
- グラフの一覧（`library.ts`）とは独立（2.1）
