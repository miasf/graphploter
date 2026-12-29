<script lang="ts">
  // 複素の時間と経路を動かして見る図の ⚙（core/src/views/motion.rs）。項目はいつも同じ数だけ出し、使わない間は薄くする
  import EditableValue from '../EditableValue.svelte'
  import { motionOf, motionOn, motionToggled, type Motion } from './motionRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const motion = $derived<Motion>(motionOf(item) ?? 'time')
  const on = $derived(motionOn(item))
  const LABELS: Record<Motion, string> = {
    time: '時間を複素数の経路に沿って動かす',
    path: '経路を動かしたときの、積分・長さ・極までの距離を見る',
    family: '回す前の面を横に並べて、線の長さを比べる',
    turn: '元の実部と虚部の矢印を残して回す',
  }
  /** つまむ点の座標の鍵と名前 */
  const POINTS: Partial<Record<Motion, { keys: [string, string]; name: string; hint: string }>> = {
    time: { keys: ['timex', 'timey'], name: '行き先（実部, 虚部）', hint: '経路の行 C: t = …, 0 ≤ s ≤ 1 があるときは、その経路を使います（この欄は使いません）' },
    family: { keys: ['facex', 'facey'], name: '線の交わる点（u, v）', hint: '図の上の点をつまんでも動きます（どちらも −0.5〜0.5）' },
  }
  const point = $derived(POINTS[motion])
  const value = (key: string) => {
    const v = Number(item.view?.[key] ?? 0)
    return Number.isFinite(v) ? v : 0
  }
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={() => onView(motionToggled(item))} />
  {LABELS[motion]}
</label>
{#if point}
  <div class="row" class:off={!on}>
    <span class="name">{point.name}</span>
    {#each point.keys as key (key)}
      <EditableValue chars={6} value={value(key)} label={point.name} disabled={!on} onChange={(v) => onView({ [key]: v })} {...field(`view.${key}`)} />
    {/each}
  </div>
  <p class="hint">{point.hint}</p>
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 11em;
  }
  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.75;
  }
  .off {
    opacity: 0.5;
  }
</style>
