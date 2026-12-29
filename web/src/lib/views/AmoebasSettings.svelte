<script lang="ts">
  // 複素数の等式の、対数・偏角の平面での像の ⚙（core/src/views/amoebas.rs）: 解の数を調べる点（図の丸い点。つかんで動かすと、ここも変わる）と、
  // 最大の項の塗り分けの塗り。項目は、行の種類だけで決まり、値では出し入れしない（docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const image = $derived(/(?:対数|偏角)の像 \(/.test(item.kind ?? '') && !/\\right\)=|\)=\(/.test(item.latex))
  const angles = $derived((item.kind ?? '').includes('偏角の像 ('))
  const regions = $derived(/dominant/.test(item.latex))
  const at = $derived([Number(item.view?.ampx ?? (angles ? 1 : 0)), Number(item.view?.ampy ?? (angles ? -1 : 0))])
  const lines = $derived(item.view?.amptrop === true)
  const fill = $derived(!(item.view?.ampfill === false || item.view?.ampfill === 'false'))
</script>

{#if image}
  <div class="sliders">
    <span class="label">解を調べる点</span>
    <span class="value"><EditableValue chars={6} value={at[0]} label="解を調べる点の横の座標" onChange={(v) => onView({ ampx: v })} {...field('view.ampx')} /></span>
    <span class="value"><EditableValue chars={6} value={at[1]} label="解を調べる点の縦の座標" onChange={(v) => onView({ ampy: v })} {...field('view.ampy')} /></span>
  </div>
  {#if !angles}
    <div class="sliders">
      <label><input type="checkbox" checked={lines} onchange={(e) => onView({ amptrop: e.currentTarget.checked || undefined })} /> 最大の項の線を重ねる</label>
    </div>
  {/if}
{:else if regions}
  <div class="sliders">
    <label><input type="checkbox" checked={fill} onchange={(e) => onView({ ampfill: e.currentTarget.checked ? undefined : false })} /> 項ごとに塗る</label>
  </div>
{/if}
