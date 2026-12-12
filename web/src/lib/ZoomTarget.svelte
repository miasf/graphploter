<script lang="ts">
  import { prettyName } from './params'
  import { fractalZoom } from './fractalStyle'
  import type { FractalZoom } from './types'

  let { zoom, picking, pick, apply, remove }: {
    zoom?: FractalZoom
    picking: boolean
    pick: () => void
    apply: (coords?: [string, string]) => void
    remove: () => void
  } = $props()

  let x = $derived(zoom?.re ?? '')
  let y = $derived(zoom?.im ?? '')
  const valid = $derived(Number.isFinite(Number(x)) && Number.isFinite(Number(y)) && fractalZoom({ re: x.trim(), im: y.trim(), param: 'd' }))
</script>

<section aria-label="拡大の再生">
  <header>
    <strong>拡大の中心</strong>
    {#if zoom}<button class="remove" onclick={remove}>連動を解除</button>{/if}
  </header>
  <div class="actions">
    <button class="primary" aria-pressed={picking} onclick={pick}>{picking ? '選択をやめる' : 'グラフで選ぶ'}</button>
    <button onclick={() => apply()}>今の画面中央</button>
  </div>
  {#if zoom}
    <div class="coords" role="status">
      <span title={zoom.re}>x = {zoom.re}</span>
      <span title={zoom.im}>y = {zoom.im}</span>
    </div>
    <p>式一覧の <b>{prettyName(zoom.param)}</b> の ▶ で、この点を中心に拡大します。値を 1 増やすと 10 倍になります。再生速度は描画に合わせて変わります。</p>
  {:else}
    <p>点を選ぶと、拡大を再生するスライダーが式一覧に追加されます。</p>
  {/if}
  <details>
    <summary>座標を入力</summary>
    <label>x <input type="text" bind:value={x} spellcheck="false" placeholder="-0.75" /></label>
    <label>y <input type="text" bind:value={y} spellcheck="false" placeholder="0.1" /></label>
    {#if !valid && (x || y)}<p>x と y を整数または小数で入力してください。</p>{/if}
    <button disabled={!valid} onclick={() => valid && apply([valid.re, valid.im])}>この座標に設定</button>
  </details>
</section>

<style>
  section { scroll-margin-top: 4px; display: grid; grid-template-columns: minmax(0, 1fr); gap: 7px; margin: 8px 0; font-size: 13px; }
  header, .actions, label { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
  header { justify-content: space-between; }
  button, input { border: 1px solid var(--line, #a9b5c3); border-radius: 6px; background: var(--panel); color: var(--text); font: inherit; padding: 6px 8px; }
  button, summary { cursor: pointer; }
  button:disabled { opacity: .55; cursor: default; }
  .actions button { flex: 1 0 auto; min-height: 36px; }
  .primary { background: #2168a5; border-color: #2168a5; color: white; }
  .remove { border: none; padding: 3px; font-size: 12px; color: var(--muted); }
  .coords { display: grid; grid-template-columns: minmax(0, 1fr); font: 12px/1.5 monospace; }
  .coords span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  p { margin: 0; line-height: 1.5; color: var(--muted); }
  label { margin: 6px 0; }
  input { min-width: 0; flex: 1; font-size: 16px; }
</style>
