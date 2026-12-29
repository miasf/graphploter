<script lang="ts">
  // ブール関数の立方体・ブール微分・影響度・点を選んだ展開の ⚙ の項目（文書 32 の BA3）。計算エンジンの側は core/src/views/cube.rs（鍵の意味もそこの頭）。
  // 項目は、ほかの項目の値で出し入れしない（使わない間は薄くするだけ。押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { bitOf, codeOf, cubeRow, cubeSize, cubeVariables, flipBit } from '../cubeView'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const row = $derived(cubeRow(item))
  const n = $derived(cubeSize(item))
  const names = $derived(cubeVariables(item))
  const all = $derived(2 ** n - 1)
  const play = $derived(item.view?.cubeplay === true)
  const at = $derived(codeOf(item.view?.cubeat, n, 0))
  const to = $derived(codeOf(item.view?.cubeto, n, all))
  const solution = $derived(Number(item.view?.cubeh ?? 0))
</script>

{#if row === 'solution'}
  <div class="cube-row">
    <span class="label">解の番号</span>
    <span class="value"><EditableValue chars={7} value={solution} label="解の番号（0 から）" onChange={(v) => v >= 0 && onView({ cubeh: Math.round(v) || undefined })} {...field('view.cubeh')} /></span>
  </div>
  <p class="hint">番号を 2 進の数で書いた各けたが、足す関数 h の値の表です。0 なら h = 0 の解。</p>
{:else if row === 'function'}
  <div class="sliders">
    <span class="label">光らせる辺</span>
    <select value={String(item.view?.cubelit ?? '')} aria-label="値が変わる辺のうち、光らせる向き" onchange={(e) => onView({ cubelit: e.currentTarget.value || undefined })}>
      <option value="">なし</option>
      {#each names as name, k (k)}
        <option value={String(k + 1)}>{name} を反転して変わる辺</option>
      {/each}
      <option value="all">値が変わるすべての辺</option>
    </select>
  </div>
  <label class="check">
    <input type="checkbox" checked={item.view?.cubesens === true} onchange={(e) => onView({ cubesens: e.currentTarget.checked || undefined })} />
    感度を丸の大きさで（反転で値が変わる変数の数）
  </label>
  <label class="check">
    <input type="checkbox" checked={play} onchange={(e) => onView({ cubeplay: e.currentTarget.checked || undefined })} />
    点を選んで展開（▶ で変数を 1 つずつ反転）
  </label>
  {#if n <= 8}
    <div class="cube-row bits" class:off={!play}>
      <span class="label">始めの頂点</span>
      <span class="buttons">
        {#each names as name, k (k)}
          <button type="button" disabled={!play} aria-pressed={bitOf(n, at, k)} class:on={bitOf(n, at, k)} onclick={() => onView({ cubeat: flipBit(n, at, k) || undefined })}>{name} = {bitOf(n, at, k) ? 1 : 0}</button>
        {/each}
      </span>
    </div>
    <div class="cube-row bits" class:off={!play}>
      <span class="label">反転する変数</span>
      <span class="buttons">
        {#each names as name, k (k)}
          <button type="button" disabled={!play} aria-pressed={bitOf(n, to, k)} class:on={bitOf(n, to, k)} onclick={() => onView({ cubeto: flipBit(n, to, k) === all ? undefined : flipBit(n, to, k) })}>{name}</button>
        {/each}
      </span>
    </div>
    <p class="hint">展開を入れている間は、図の頂点をたたいても始めの頂点を選べます。</p>
  {/if}
{/if}
{#if row !== null && n >= 2}
  <div class="sliders">
    <span class="label">並べ方</span>
    <select value={String(item.view?.cubeform ?? '')} aria-label="頂点の並べ方" onchange={(e) => onView({ cubeform: e.currentTarget.value || undefined })}>
      <option value="">自動（9 変数からは色の表）</option>
      <option value="cube">{n >= 5 ? '1 の個数の段' : '立方体'}</option>
      <option value="table">色の表</option>
    </select>
  </div>
{/if}

<style>
  .cube-row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 8px;
    min-height: 28px;
  }
  .cube-row.off .label {
    opacity: 0.5;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .buttons button {
    min-width: 44px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .buttons button.on {
    border-color: currentColor;
    font-weight: 600;
  }
  .buttons button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
