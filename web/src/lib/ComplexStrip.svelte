<script lang="ts">
  // 複素数の関数の行の、式のすぐ下の帯（complexRow.ts）: ℂ と、押した後の［色］［高さ］［写像］［断面］、押した点の値。
  // 高さは押す前から後まで同じ（出入りする物は、取ってある場所の中だけで替える。docs/ui-layout.md）
  import type { ComplexView } from './complexRow'

  interface Props {
    /** 今の見方（null なら ℂ を押していない） */
    view: ComplexView | null
    /** 一覧に z ∈ ℂ の行がある */
    hint: boolean
    /** 押した点の値の文（まだ押していなければ空） */
    readout: string
    /** f(z) と読まないので描けていない行（ℂ を押せば描ける） */
    unread: boolean
    onSwitch: (on: boolean) => void
    onView: (view: ComplexView) => void
  }
  let { view, hint, readout, unread, onSwitch, onView }: Props = $props()

  const VIEWS: { view: ComplexView; label: string; title: string }[] = [
    { view: 'color', label: '色', title: '偏角の色の図（赤: 正の実数、水色: 負の実数）' },
    { view: 'height', label: '高さ', title: '|f|・Re f・Im f・arg f を高さにした曲面' },
    { view: 'map', label: '写像', title: '格子・円・線分と、その像を左右に並べる' },
    { view: 'section', label: '断面', title: '線の上の Re f・Im f・|f| のグラフ' },
  ]
  const text = $derived(view === null ? (unread ? '複素関数 f(z) と読むなら ℂ を押す' : '') : readout || '図の点を押すと、その点の値が出ます')
</script>

<div class="complex-strip" role="group" aria-label="複素数の関数の見方">
  <div class="buttons">
    <button
      type="button"
      class="field"
      aria-pressed={view !== null}
      aria-label="複素平面で見る"
      title={view === null ? 'z を複素平面の点として見る（もう 1 回で元に戻る）' : '元の読み方に戻す'}
      onmousedown={(e) => e.preventDefault()}
      onclick={() => onSwitch(view === null)}>ℂ</button
    >
    {#if view !== null}
      {#each VIEWS as v (v.view)}
        <button type="button" aria-pressed={view === v.view} title={v.title} onmousedown={(e) => e.preventDefault()} onclick={() => onView(v.view)}>{v.label}</button>
      {/each}
    {:else if hint}
      <span class="hint-text">← 複素平面で見る</span>
    {/if}
  </div>
  <div class="read" class:empty={view === null || !readout} title={text} aria-live="polite">{text}</div>
</div>

<style>
  .complex-strip {
    margin-top: 4px;
  }
  .buttons {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
  }
  button {
    flex: 1 1 0;
    min-width: 0;
    max-width: 64px;
    height: 100%;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    cursor: pointer;
  }
  button.field {
    flex: 0 0 44px;
    font-size: 16px;
  }
  button:hover {
    background: var(--hover);
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .hint-text {
    font-size: 12px;
    color: var(--muted);
  }
  .read {
    height: 20px;
    margin-top: 2px;
    overflow: hidden;
    font-size: 13px;
    line-height: 20px;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .read.empty {
    font-size: 12px;
    color: var(--muted);
  }
  @media (pointer: coarse) {
    .buttons {
      height: 44px;
    }
  }
</style>
