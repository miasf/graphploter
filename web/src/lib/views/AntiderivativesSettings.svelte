<script lang="ts">
  // 不定積分の曲線の族（core/src/antiderivatives/figure.rs）の ⚙: 太い線の C と、向きの場。鍵と既定の値は計算エンジンと同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const knob = $derived(item.scene?.knobs?.find((k) => k.key === 'primC'))
  const span = $derived(item.scene?.knobs?.find((k) => k.key === 'primSpan')?.value ?? 10)
  const value = $derived(Number(item.view?.primC ?? 0))
  const set = (v: number) => onView({ primC: v === 0 ? undefined : v })
</script>

<div class="primitive" role="group" aria-label="不定積分の曲線の族">
  <div class="line">
    <span class="label">太い線の C</span>
    <input type="range" aria-label="太い線の積分定数 C" min={-span} max={span} step={span / 100} {value} disabled={!!knob?.slider} oninput={(e) => set(Number(e.currentTarget.value))} />
    <NumberInput label="太い線の積分定数 C の値" {value} onChange={set} {...field('view.primC')} />
  </div>
  <p class="hint">{knob?.slider ? '条件の行（F(0) = 1 など）で決まっています。' : '不定積分は、C を変えた曲線の全部です。'}</p>
  <label class="check">
    <input type="checkbox" checked={item.view?.primSlopes === true} onchange={(e) => onView({ primSlopes: e.currentTarget.checked || undefined })} />
    向きの場（どの曲線も通る傾き f の短い線）
  </label>
</div>

<style>
  .primitive {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    font-size: 13px;
  }
  .line input[type='range'] {
    flex: 1 1 120px;
    min-width: 100px;
  }
  .hint {
    margin: 0;
  }
</style>
