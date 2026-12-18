<script lang="ts">
  // 数の欄を式で決めているときの、まとまりの下の 1 行（文書 20 の D4・D5）。
  // 値: 「x の最小 = −2（a で動きます）」。誤り: 理由と、決めていない名前の「a のスライダーを追加」（BF23 の addButtons。押すと一覧の一番上に a = 1）
  import { valueLine, type FieldState } from './fieldExprs'
  import { addButtons, prettyName } from './params'

  interface Props {
    /** 欄の名前（「x の最小」） */
    label: string
    /** 書いた式（LaTeX。「f(x) の定義を追加」を見分ける） */
    latex: string
    /** App が計算した結果（まだなら無し） */
    state?: FieldState
    /** 「a のスライダーを追加」: 一覧の一番上に a = 1 の行を足す（App の addSliderTop。式の行の中の欄は行のすぐ上。PF2） */
    onAddSlider: (name: string) => void
    /**
     * 2 行の高さを取る（文書 20 の PF1）。狭いパネル（回転・次元・座標系・設定のカード）では誤りの行が 2 行に折れ、ボタンを押して値の行に
     * なると 1 行に縮むので、下にある操作が動く・下まで送ったカードの中身が送り直される。その所では誤りと値の行を同じ 2 行の高さにする
     */
    twoLines?: boolean
    /**
     * 値の行の後ろに「a のスライダーは式の一覧にあります」を足す（文書 20 の D10。式の ⚙ の欄: PC でも ⚙ を開くと一覧が隠れ、
     * ⚙ の中にスライダーは置かないので、動かす所を言う）
     */
    listNote?: boolean
  }
  let { label, latex, state, onAddSlider, twoLines = false, listNote = false }: Props = $props()
</script>

{#if state && 'error' in state}
  <p class="field-line error" class:two={twoLines}>
    <!-- 追加のボタンがあれば、ボタンがすることの言い直し（「パラメータとして定義してください」）は省いて 1 行に収める -->
    <span>{label}: {state.missing.length > 0 ? state.error.replace(/（パラメータとして定義してください）$/, '') : state.error}</span>
    <!-- 一覧の一番上に足すので、後ろの名前から足す（SpacePanel と同じ） -->
    {#each addButtons(state.missing, latex) as b (b.label)}
      <button type="button" onclick={() => [...b.names].reverse().forEach((n) => onAddSlider(n))}>{b.label}</button>
    {/each}
  </p>
{:else if state}
  <p class="field-line" class:two={twoLines}>
    {valueLine(label, state, state.uses.map(prettyName))}{listNote && state.uses.length > 0 ? `。${state.uses.map(prettyName).join(', ')} のスライダーは式の一覧にあります` : ''}
  </p>
{/if}

<style>
  /* 値の行と誤り（ボタン付き）の行を同じ高さにする（ボタンを押して行が替わっても、下へ送った設定のカードの中身が動かない） */
  .field-line {
    min-height: 24px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
  }
  .field-line.two {
    min-height: 48px;
    align-content: flex-start;
  }
  .field-line.error {
    color: var(--error);
  }
  .field-line button {
    padding: 2px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    font-size: 12px;
    line-height: 18px;
    cursor: pointer;
  }
</style>
