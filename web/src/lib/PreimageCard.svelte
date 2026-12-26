<script lang="ts">
  // 複素数の行の、逆像の札（complexBranch.ts。文書 44 の CN8）: ［写像］の右の平面で押した w へ行く z の、個数・確かさ・一覧。
  // ComplexCard の上に積む。高さは解の数によらず同じ（多ければ中をスクロール）
  import { solutionText, type Solution } from './complexBranch'

  interface Props {
    width: number
    small: boolean
    head: string
    note: string
    solutions: readonly Solution[]
    onClose: () => void
  }
  let { width, small, head, note, solutions, onClose }: Props = $props()
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="preimage-card" class:small style:width="{width}px" onpointerdown={(e) => e.stopPropagation()}>
  <div class="head" title={head} aria-live="polite">{head}</div>
  <div class="note" title={note}>{note}</div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <ul tabindex="0" aria-label="解の一覧">
    {#each solutions as s, k (k)}<li>{solutionText(s)}</li>{/each}
  </ul>
  <button type="button" aria-label="逆像を閉じる" title="逆像を閉じる" onclick={onClose}>×</button>
</div>

<style>
  .preimage-card {
    position: relative;
    box-sizing: border-box;
    padding: 4px 8px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
    font-size: 13px;
  }
  .head,
  .note {
    height: 19px;
    padding-right: 40px;
    overflow: hidden;
    line-height: 19px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .head {
    color: #b3152f;
    font-weight: 600;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 2px 14px;
    height: 42px;
    margin: 4px 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
    font-variant-numeric: tabular-nums;
  }
  li {
    height: 20px;
    line-height: 20px;
    white-space: nowrap;
  }
  button {
    position: absolute;
    top: 0;
    right: 0;
    width: 44px;
    height: 40px;
    border: 0;
    background: none;
    color: var(--text);
    font-size: 18px;
    cursor: pointer;
  }
  .small {
    padding: 2px 6px 4px;
    font-size: 12px;
  }
  /* 狭い窓では、個数の文が切れないように 2 行に */
  .small .head {
    height: 32px;
    line-height: 16px;
    white-space: normal;
  }
  .small .note {
    height: 28px;
    padding-right: 0;
    font-size: 11px;
    line-height: 14px;
    white-space: normal;
  }
  .small ul {
    height: 40px;
    margin-top: 2px;
  }
  :global(:root[data-theme='dark']) .head {
    color: #ff8fa3;
  }
</style>
