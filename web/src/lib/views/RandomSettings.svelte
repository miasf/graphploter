<script lang="ts">
  // 乱数の ⚙ の項目（文書 25 の FV1）: 標本の数・種の「引き直す」・束の幅・見せ方（密度・累積・上側・大きい順）・何本目か
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める。
  // 鍵と既定の値は core/src/views/random.rs（n・seed・show・width・random・margins・sample・copies・steps・spread）と同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'
  import ExpansionOptions from './ExpansionOptions.svelte'
  import SpreadOptions from './SpreadOptions.svelte'
  import { SPREAD_SHOWS } from './spreadLanes.ts'

  let { item, onView, field }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const number = (key: string, fallback: number) => (typeof view[key] === 'number' ? (view[key] as number) : Number(view[key] ?? fallback))
  /** 曲線・数列の行（標本 1 本の値で描く）。ほかは分布・散布図・値の行 */
  const single = $derived(item.scene?.over === true)
  /** 漸化式の道すじの行（▶ は番号 n。平面の道すじは重ねる絵でない） */
  const paths = $derived(item.scene?.frames?.name === 'n')
  /** 宣言の行 X ∼ …（種を持つ） */
  const declares = $derived(/\\sim(?![A-Za-z])/.test(item.latex))
  /** 確率・平均の値だけの行・曲線の行は、既定の標本の数が多い */
  const counts = $derived((single && !paths) || /(?:^|（)値 /.test(item.kind ?? ''))

  /** 1 以上の整数の値を入れる（既定なら消す） */
  function whole(key: string, value: number, fallback: number) {
    const v = Math.max(1, Math.floor(value))
    onView({ [key]: v === fallback ? undefined : v })
  }
</script>

<div class="random">
  {#if declares}
    <div class="line">
      <span class="label">種</span>
      <NumberInput label="乱数の種" value={number('seed', 1)} onChange={(v) => whole('seed', v, 1)} />
      <button type="button" onclick={() => onView({ seed: number('seed', 1) + 1 })}>引き直す</button>
    </div>
  {/if}
  <div class="line">
    <span class="label">標本の数 N</span>
    <NumberInput label="標本の数 N" value={number('n', counts ? 10000 : 1000)} onChange={(v) => whole('n', v, counts ? 10000 : 1000)} />
  </div>
  {#if single || paths}
    <div class="line">
      <span class="label">何本目の標本か</span>
      <NumberInput label="何本目の標本か" value={number('sample', 1)} onChange={(v) => whole('sample', v, 1)} />
    </div>
    <div class="line">
      <span class="label">重ねる本数</span>
      <NumberInput label="重ねる本数" value={number('copies', paths ? 20 : 1)} onChange={(v) => whole('copies', v, paths ? 20 : 1)} />
    </div>
    {#if paths}
      <div class="line">
        <span class="label">段の数（0 は自動）</span>
        <NumberInput label="段の数" value={number('steps', 0)} onChange={(v) => onView({ steps: v >= 1 ? Math.floor(v) : undefined })} />
      </div>
      <label class="line">
        <input type="checkbox" checked={view.spread !== false} onchange={(e) => onView({ spread: e.currentTarget.checked ? undefined : false })} />
        この時刻の分布（1 つの量の標本経路に、縦のヒストグラムを添える）
      </label>
    {/if}
  {:else}
    <div class="line">
      <span class="label">見せ方</span>
      <select value={String(view.show ?? 'density')} aria-label="分布の見せ方" onchange={(e) => onView({ show: e.currentTarget.value === 'density' ? undefined : e.currentTarget.value })}>
        <option value="density">密度（ヒストグラム）</option>
        <option value="below">累積（その値以下の割合）</option>
        <option value="above">上側（その値より大きい割合）</option>
        <option value="sorted">大きい順に並べた曲線</option>
        {#each SPREAD_SHOWS as [value, label] (value)}
          <option {value}>{label}</option>
        {/each}
      </select>
    </div>
    <div class="line">
      <span class="label">束の幅（0 は自動）</span>
      <NumberInput label="束の幅" value={number('width', 0)} onChange={(v) => onView({ width: v > 0 ? v : undefined })} />
    </div>
    <label class="line">
      <input type="checkbox" checked={view.random === true} onchange={(e) => onView({ random: e.currentTarget.checked || undefined })} />
      一様な乱数 1〜2 個の量も、等間隔でなく乱数の標本で
    </label>
    <label class="line">
      <input type="checkbox" checked={view.margins !== false} onchange={(e) => onView({ margins: e.currentTarget.checked ? undefined : false })} />
      散布図の縁にヒストグラム
    </label>
    <ExpansionOptions {item} {onView} {field} />
    <!-- 選んだ見せ方で変わる項目は、いちばん下（上の項目の位置は動かない） -->
    <SpreadOptions {item} {onView} />
  {/if}
</div>

<style>
  .random {
    display: grid;
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
  .label {
    min-width: 9em;
  }
</style>
