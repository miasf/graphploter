<script lang="ts">
  // 0・1 の波形と決定図の ⚙ の項目（文書 32 の BA9）。鍵の意味は core/src/views/waveform.rs の表。
  // - 決定図: 変数の順（1 つずつ上下に）と、道を光らせる割り当て。変数の名前・今の順・書いた順は、計算エンジンが絵に付けて渡す（scene.surface）
  // - 項目の数と行の高さは、順や割り当てを替えても変わらない（押したボタンの位置が動かないように。docs/ui-layout.md）
  import { bitOf, codeOf, flipBit } from '../cubeView'
  import { moved, sameOrder } from './bddOrder'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const names = $derived(item.scene?.surface?.names ?? [])
  const order = $derived(item.scene?.surface?.at ?? [])
  const written = $derived((item.scene?.surface?.ranges ?? []).map((r) => r[0]))
  const n = $derived(names.length)
  const at = $derived(codeOf(item.view?.bddat, n, 0))
  const size = $derived(item.scene?.notes[0] ?? '')
  const choices = $derived((item.scene?.actions ?? []).flatMap((a) => ('set' in a && a.set[0] === 'bddorder' ? [{ label: a.label, order: a.set[1] }] : [])))
  const put = (o: number[]) => onView({ bddorder: sameOrder(o, written) ? undefined : o.join(' ') })
</script>

{#if n > 0}
  <p class="sizes">{size}</p>
  <div class="order">
    <span class="label">上の段から使う変数</span>
    <ol>
      {#each order as k, i (i)}
        <li>
          <span class="name">{names[k]}</span>
          <button type="button" disabled={i === 0} aria-label={`${names[k]} を 1 つ上の段へ`} onclick={() => put(moved(order, i, -1))}>▲</button>
          <button type="button" disabled={i === n - 1} aria-label={`${names[k]} を 1 つ下の段へ`} onclick={() => put(moved(order, i, 1))}>▼</button>
        </li>
      {/each}
    </ol>
  </div>
  <div class="buttons">
    <button type="button" disabled={sameOrder(order, written)} onclick={() => put(written)}>書いた順に戻す</button>
    {#each choices as c (c.label)}
      <button type="button" disabled={c.order === order.join(' ')} onclick={() => put(c.order.split(' ').map(Number))}>{c.label}</button>
    {/each}
  </div>
  <div class="bits">
    <span class="label">道を光らせる割り当て</span>
    <span class="buttons">
      {#each names as name, k (k)}
        <button type="button" aria-pressed={bitOf(n, at, k)} class:on={bitOf(n, at, k)} onclick={() => onView({ bddat: flipBit(n, at, k) || undefined })}>{name} = {bitOf(n, at, k) ? 1 : 0}</button>
      {/each}
    </span>
  </div>
{:else}
  <div class="sliders">
    <span class="label">並べる波形</span>
    <select value={String(item.view?.wavelanes ?? '')} aria-label="上に並べる波形" onchange={(e) => onView({ wavelanes: e.currentTarget.value || undefined })}>
      <option value="">入力と式</option>
      <option value="all">途中の式も</option>
      <option value="out">式だけ</option>
    </select>
  </div>
  <label class="check">
    <input type="checkbox" checked={item.view?.waveideal === true} onchange={(e) => onView({ waveideal: e.currentTarget.checked || undefined })} />
    遅れを 0 にしたときの波形も並べる
  </label>
{/if}

<style>
  .sizes {
    margin: 0;
    /* 2 行分を取っておく（数が変わって折り返しが変わっても、下のボタンが動かない） */
    min-height: 3.2em;
    font-size: 12px;
    line-height: 1.6;
  }
  .order,
  .bits {
    display: grid;
    gap: 6px;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(3em, 6em) auto auto;
    align-items: center;
    justify-content: start;
    gap: 6px;
    min-height: 34px;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button {
    min-width: 44px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  button.on {
    border-color: currentColor;
    font-weight: 600;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
