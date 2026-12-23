<script lang="ts">
  // 2 つの量の点の図の ⚙（文書 30 の DF2）: 周りに 1 つずつの分布・マス目の数・範囲を選ぶ。
  // 鍵と既定の値は core/src/views/joint.rs と同じ。選ぶ欄 3 つを上に固め、選ぶと増える細かい欄はその下に置く（押した欄が動かないように）
  import NumberInput from '../NumberInput.svelte'
  import { pickedEnd } from './jointRow.ts'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const text = (key: string) => String(view[key] ?? '')
  const number = (key: string) => Number(view[key] ?? 0)
  const tiles = $derived(text('jointTiles'))
  const pick = $derived(text('jointPick'))
  /** マス目にすると点を隠す行か（データの点は、行そのものの絵なので隠れない） */
  const hides = $derived(item.scene?.feature === 'random')
  /** 0 は自動の、正の数の欄 */
  const positive = (key: string) => (v: number) => onView({ [key]: v > 0 ? v : undefined })
  const end = (key: string) => (v: number) => onView({ [key]: v })
</script>

<div class="joint" role="group" aria-label="2 つの量の点の図の見方">
  <div class="sliders">
    <span class="label">周りに 1 つずつの分布</span>
    <select value={text('jointSides')} aria-label="周りに 1 つずつの分布" onchange={(e) => onView({ jointSides: e.currentTarget.value || undefined })}>
      <option value="">なし</option>
      <option value="bars">棒（上と右）</option>
      <option value="smooth">滑らかな密度（上と右）</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">マス目の数</span>
    <select value={tiles} aria-label="マス目の数" onchange={(e) => onView({ jointTiles: e.currentTarget.value || undefined })}>
      <option value="">なし</option>
      <option value="square">四角のマス</option>
      <option value="hex">六角のマス</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">範囲を選ぶ</span>
    <!-- 向きを替えると、前の向きの端は意味が無いので、はじめの範囲に戻す -->
    <select value={pick} aria-label="範囲を選ぶ" onchange={(e) => onView({ jointPick: e.currentTarget.value || undefined, jointFrom: undefined, jointTo: undefined })}>
      <option value="">なし</option>
      <option value="x">横の値の範囲</option>
      <option value="y">縦の値の範囲</option>
    </select>
  </div>
  {#if pick}
    <div class="ends">
      <span class="label">範囲（端を含む）</span>
      <NumberInput label="範囲の下の端" value={pickedEnd(item, 'jointFrom')} onChange={end('jointFrom')} {...field('view.jointFrom')} />
      <span>〜</span>
      <NumberInput label="範囲の上の端" value={pickedEnd(item, 'jointTo')} onChange={end('jointTo')} {...field('view.jointTo')} />
    </div>
    <p class="hint">図の帯の端もつまめます。もう片方の量の、選んだ点だけの分布（条件つきの分布）と平均が出ます。</p>
  {/if}
  {#if tiles}
    <div class="ends">
      <span class="label">マスの横・縦（0 は自動）</span>
      <NumberInput label="マスの横の幅" value={number('jointTile')} onChange={positive('jointTile')} {...field('view.jointTile')} />
      <span>×</span>
      <NumberInput label="マスの縦の幅" value={number('jointTileTall')} onChange={positive('jointTileTall')} {...field('view.jointTileTall')} />
    </div>
    <div class="ends">
      <span class="label">黄色にする個数（0 は最大）</span>
      <NumberInput label="黄色にする個数" value={number('jointTop')} onChange={positive('jointTop')} {...field('view.jointTop')} />
    </div>
    {#if hides}
      <label class="check">
        <input type="checkbox" checked={view.jointDots === true} onchange={(e) => onView({ jointDots: e.currentTarget.checked || undefined })} />
        点も描く
      </label>
    {/if}
  {/if}
</div>

<style>
  .joint {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .ends {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    font-size: 13px;
  }
</style>
