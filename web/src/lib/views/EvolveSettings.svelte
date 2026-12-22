<script lang="ts">
  // 時間発展の ⚙ の項目（文書 25 の FV3・FV15）: 見せ方（▶・色の図・面）・計算する範囲・時間の終わり・書いていない端・点の数（平面の上ならマスの数）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/evolve.rs）。出す行は features.ts が決める
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 数の設定（計算エンジンが覚えさせた範囲は文で入っている） */
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
  /** 平面の上の式か（計算エンジンの種類の文。まだ計算していない行は、u(x, y, 0) があるか） */
  const plane = $derived(item.scene ? (item.kind ?? '').includes('平面の上の時間発展') : /\(x,\s*y,/.test(item.latex.replaceAll('\\left', '')))
  /** 選んだ値（空なら既定に戻す） */
  const pick = (key: string) => (e: Event & { currentTarget: HTMLSelectElement }) => onView({ [key]: e.currentTarget.value || undefined })
</script>

<div class="evolve">
  <label>
    <span>見せ方</span>
    <select value={String(item.view?.show ?? '')} onchange={pick('show')}>
      {#if plane}
        <option value="">2D は色の塗り、3D は面</option>
        <option value="map">色の塗り（3D では床に）</option>
      {:else}
        <option value="">2D は動く曲線、3D は面</option>
        <option value="curve">▶ で動く曲線</option>
        <option value="map">時間を縦にした色の図</option>
        <option value="surface">3D の面 u(x, t)</option>
      {/if}
    </select>
  </label>
  <label>
    <span>書いていない端</span>
    <select value={String(item.view?.ends ?? '')} onchange={pick('ends')}>
      <option value="">傾き 0（流れ出さない）</option>
      <option value="zero">値 0</option>
      <option value="periodic">左右がつながる</option>
    </select>
  </label>
  <div class="pair">
    <span>計算する範囲 x</span>
    <NumberInput value={num('x0', -10)} label="計算する範囲の左端" onChange={(x0) => onView({ x0 })} />
    <span>〜</span>
    <NumberInput value={num('x1', 10)} label="計算する範囲の右端" onChange={(x1) => onView({ x1 })} />
  </div>
  {#if plane}
    <div class="pair">
      <span>計算する範囲 y</span>
      <NumberInput value={num('y0', -10)} label="計算する範囲の下端" onChange={(y0) => onView({ y0 })} />
      <span>〜</span>
      <NumberInput value={num('y1', 10)} label="計算する範囲の上端" onChange={(y1) => onView({ y1 })} />
    </div>
  {/if}
  <div class="pair">
    <span>時間の終わり t</span>
    <NumberInput value={num('t1', 5)} label="時間の終わり" onChange={(t1) => onView({ t1 })} />
    {#if plane}
      <span>1 辺のマスの数</span>
      <NumberInput value={num('cells', 128)} label="1 辺のマスの数" onChange={(cells) => cells >= 1 && onView({ cells: Math.round(cells) })} />
    {:else}
      <span>点の数</span>
      <NumberInput value={num('points', 512)} label="点の数" onChange={(points) => points >= 1 && onView({ points: Math.round(points) })} />
    {/if}
  </div>
  <div class="pair">
    <span>{plane ? '見る量（何番目か）' : '色の図で見る量（何番目か）'}</span>
    <NumberInput value={num('which', 1)} label="色の図で見る量の番号" onChange={(which) => which >= 1 && onView({ which: Math.round(which) })} />
  </div>
  <p>範囲・時間・端の条件を式の行に書いたとき（0 ≤ t ≤ 3、{plane ? 'u(0, y, t)' : 'u(0, t)'} = 0 など）は、行のほうを使います。画面を拡大しても、計算する範囲は変わりません</p>
</div>

<style>
  .evolve {
    display: grid;
    gap: 6px;
    font-size: 13px;
    color: var(--text);
  }
  label,
  .pair {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  select {
    min-width: 0;
    font: inherit;
  }
  p {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
</style>
