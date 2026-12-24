<script lang="ts">
  // 文章だけの行（メモ）。グラフには何も描かない。`$…$` は数式で見せる。
  // 打つ欄と見せる字を同じ升に重ね、行の高さは高いほうに合わせる: 押して打ち始めても、下の行が動かない（docs/ui-layout.md）
  import { convertLatexToMarkup } from 'mathlive'
  import 'mathlive/static.css'
  import { mathPieces } from './noteText'
  import type { PlotItem } from './types'

  let { item, index, dragging, onInput, onRemove, onDuplicate, onDrag, onStep }: {
    item: PlotItem
    index: number
    dragging: boolean
    onInput: (text: string) => void
    onRemove: () => void
    onDuplicate: () => void
    onDrag: (phase: 'start' | 'move' | 'end', e: PointerEvent) => void
    onStep: (dir: -1 | 1) => void
  } = $props()

  const text = $derived(item.note ?? '')
  const pieces = $derived(
    mathPieces(text).map((p) => {
      if (!p.math) return { text: p.text, markup: '' }
      try {
        return { text: p.text, markup: convertLatexToMarkup(p.text, { defaultMode: 'inline-math' }) }
      } catch {
        return { text: `$${p.text}$`, markup: '' }
      }
    }),
  )
</script>

<li class="note-item" class:dragging class:in-folder={!!item.folder} data-item-id={item.id}>
  <div class="gutter">
    <span
      class="index"
      role="button"
      tabindex="0"
      aria-label="メモ {index + 1} を動かす（上下にドラッグ・Alt+↑↓）"
      title="上下にドラッグして並べ替え（Alt+↑↓ でも動きます）"
      onpointerdown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId)
        onDrag('start', e)
      }}
      onpointermove={(e) => onDrag('move', e)}
      onpointerup={(e) => onDrag('end', e)}
      onpointercancel={(e) => onDrag('end', e)}
      onkeydown={(e) => {
        if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return
        e.preventDefault()
        onStep(e.key === 'ArrowUp' ? -1 : 1)
      }}
    >
      <span class="grip">⋮⋮</span>
      {index + 1}
    </span>
  </div>
  <div class="sheet">
    <!-- 打つ字と同じ折り返しで、欄の高さを決める（終わりの改行の分も 1 行とる） -->
    <div class="layer size" aria-hidden="true">{text}{'\u200b'}</div>
    <div class="layer shown" aria-hidden="true">{#each pieces as p, k (k)}{#if p.markup}<span class="math">{@html p.markup}</span>{:else}{p.text}{/if}{/each}</div>
    <textarea
      class="layer"
      rows="1"
      value={text}
      placeholder="メモ（$x^2$ のように $ ではさむと数式）"
      aria-label="メモ {index + 1}"
      oninput={(e) => onInput(e.currentTarget.value)}
    ></textarea>
  </div>
  <div class="actions">
    <button class="icon" title="複製" aria-label="メモを複製" onclick={onDuplicate}>⧉</button>
    <button class="icon" title="削除" aria-label="メモを削除" onclick={onRemove}>×</button>
  </div>
</li>

<style>
  .note-item {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  /* フォルダの中の式の行（ExpressionItem の .in-folder）とそろえる */
  .note-item.in-folder {
    margin-left: 10px;
    border-left: 1px solid var(--border);
  }
  .note-item.dragging {
    position: relative;
    z-index: 2;
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.2);
    opacity: 0.95;
  }
  .gutter {
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 8px 0;
    background: var(--gutter);
    border-left: 3px solid transparent;
  }
  .index {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 2px 6px;
    font-size: 11px;
    line-height: 1.1;
    color: var(--muted);
    cursor: grab;
    touch-action: none;
    user-select: none;
    border-radius: 4px;
  }
  .index:hover { background: var(--hover); }
  .index:active { cursor: grabbing; }
  .grip {
    font-size: 9px;
    letter-spacing: -2px;
    opacity: 0.6;
  }
  @media (pointer: coarse) {
    .index::before {
      content: '';
      position: absolute;
      top: -8px;
      bottom: -8px;
      left: 50%;
      width: 44px;
      min-height: 44px;
      transform: translateX(-50%);
    }
  }
  .sheet {
    display: grid;
    min-width: 0;
  }
  .layer {
    grid-area: 1 / 1;
    box-sizing: border-box;
    min-width: 0;
    margin: 0;
    padding: 10px 4px 10px 8px;
    font: inherit;
    font-size: 14px;
    line-height: 1.6;
    color: var(--text);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .size { visibility: hidden; }
  .shown { pointer-events: none; }
  .math { white-space: nowrap; }
  textarea.layer {
    width: 100%;
    height: 100%;
    border: 0;
    border-radius: 0;
    outline: none;
    resize: none;
    overflow: hidden;
    background: transparent;
  }
  /* 打っていない間は、欄の字だけを消して、下の数式入りの字を見せる（押した所にカーソルが入る） */
  textarea:not(:focus):not(:placeholder-shown) { color: transparent; }
  .sheet:focus-within .shown { visibility: hidden; }
  .sheet:focus-within { box-shadow: inset 0 0 0 2px var(--accent, #2d70b3); }
  /* iOS は 16px より小さい欄を押すと画面を拡大する。字が大きい分、行の間はつめる（幅 390 で、サンプルの説明の下に初めの式が見えるように） */
  @media (pointer: coarse) {
    .layer { font-size: 16px; line-height: 1.45; }
  }
  .actions {
    display: flex;
    align-items: flex-start;
    padding: 4px 4px 0 0;
  }
  .icon {
    min-width: 32px;
    min-height: 32px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    color: var(--muted);
    background: transparent;
    font-size: 16px;
    cursor: pointer;
  }
  .icon:hover { background: var(--hover); }
  @media (pointer: coarse) {
    .icon { min-width: 44px; min-height: 44px; }
  }
</style>
