<script lang="ts">
  // 上限の証拠の ⚙ の項目（文書 33 の TS1）: 入り切り・ε・上限が無いときに試す b
  // 鍵と既定の値は core/src/views/supremum.rs と同じ。入り切りのスイッチはいちばん上（押しても、押した所は動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { EPS_MAX, EPS_MIN, epsOf, slideOf } from './neighborhoodRow'
  import { supremumKind } from './supremumRow'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(supremumKind(item))
  const on = $derived(item.view?.supev === true)
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
  const eps = $derived(num('supeps', 0.5))
  /** 欄に式（スライダーの名前）を書いてあれば、棒では動かさない */
  const bound = $derived(item.fieldExprs?.['view.supeps'] !== undefined)
  /** 試す b: まだ選んでいなければ、計算エンジンが選んだ所（つかめる点の所） */
  const usual = $derived.by(() => {
    const h = item.scene?.feature === 'supremum' ? item.scene.handles.find((h) => h.write.some((w) => w && 'setting' in w && w.setting === 'supb')) : undefined
    return h ? Number(h.at[0].toPrecision(6)) : 1
  })
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ supev: e.currentTarget.checked || undefined })} />
  {kind === 'down' ? '下限の証拠（下界の側と、b + ε を下回る要素）' : '上限の証拠（上界の側と、b − ε を超える要素）'}
</label>
{#if on}
  <div class="row">
    <span class="name">ε</span>
    <input
      type="range"
      min="0"
      max="1"
      step="0.002"
      value={slideOf(eps)}
      disabled={bound}
      title={bound ? '欄に式を書いています（欄に数を書くと式が外れます）' : undefined}
      aria-label="ε（{EPS_MIN} から {EPS_MAX} まで）"
      oninput={(e) => onView({ supeps: epsOf(e.currentTarget.valueAsNumber) })}
    />
    <EditableValue chars={7} value={eps} label="端からの幅 ε（図の点をつかんでも動く）" onChange={(v) => v > 0 && onView({ supeps: v })} {...field('view.supeps')} />
  </div>
  {#if kind !== 'statement'}
    <div class="row">
      <span class="name">試す b（{kind === 'down' ? '下限' : '上限'}が無いとき）</span>
      <EditableValue chars={7} value={num('supb', usual)} label="有界でない集合で、超える要素を探す数 b（図の点をつかんでも動く）" onChange={(v) => onView({ supb: v })} {...field('view.supb')} />
    </div>
  {/if}
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .row input {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
