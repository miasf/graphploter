<script lang="ts">
  // 教材の図の ⚙: 上端を動かす積分（core/src/views/upper_end.rs）と、両辺を並べる積分定理（both_sides.rs）。
  // 級数の収束する範囲の ⚙ は DiscSettings.svelte
  import EditableValue from '../EditableValue.svelte'
  import { lessonOf, lessonOn, lessonToggled } from './lessonRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const lesson = $derived(lessonOf(item) === 'both_sides' ? 'both_sides' : 'upper_end')
  const on = $derived(lessonOn(item, lesson))
  const place = $derived(typeof item.view?.upx === 'number' ? item.view.upx : Number(item.view?.upx ?? 0))
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={() => onView(lessonToggled(item, lesson))} />
  {lesson === 'upper_end' ? '上端を動かして、面積・値・接線を見る' : '縁の積分と中の積分を、同じ図に並べる'}
</label>
{#if lesson === 'upper_end'}
  <div class="row" class:off={!on}>
    <span class="name">動かす文字の値</span>
    <EditableValue chars={7} value={Number.isFinite(place) ? place : 0} label="動かす文字の値" disabled={!on} onChange={(v) => onView({ upx: v })} {...field('view.upx')} />
  </div>
  <p class="hint">端がスライダーの行では、そのスライダーの値を使います（この欄は使いません）</p>
{:else}
  <label class="check" class:off={!on}>
    <input type="checkbox" checked={item.view?.sideflip === true} disabled={!on} onchange={(e) => onView({ sideflip: e.currentTarget.checked || undefined })} />
    向きを裏返す（両辺の符号が変わる）
  </label>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 9em;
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
