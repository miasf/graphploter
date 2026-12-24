<script lang="ts">
  // 文の証拠と反例の ⚙ の項目（文書 33 の TS2・文書 31 の LF5）: 入り切り・ε・δ（使える最大か、自分で選ぶか）・外側の文字と試す点
  // 鍵と既定の値は core/src/views/evidence.rs と同じ。名前と今の値は、計算エンジンが読み取ったもの（絵の見出しの knobs）。
  // 入り切りのスイッチはいちばん上（押しても、押した所は動かない）。δ の棒は「使える最大」のときも場所を残す（docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import type { SceneKnob } from './scene'
  import { knobOf } from './evidenceRow'
  import { EPS_MAX, EPS_MIN, epsOf, slideOf } from './neighborhoodRow'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.evon === true)
  const own = $derived(item.view?.evown === true)

  /** 最後に届いた名前と値。計算の途中（絵がまだ無い間）も、項目が消えて下がずれないように */
  let seen: { latex: string; knobs: Record<string, SceneKnob> } = { latex: '', knobs: {} }
  const last = $derived.by(() => {
    const knobs: Record<string, SceneKnob> = item.latex === seen.latex && !item.scene?.knobs?.length ? { ...seen.knobs } : {}
    for (const key of ['eveps', 'evdel', 'evat', 'evaty']) {
      const k = knobOf(item, key)
      if (k) knobs[key] = k
    }
    seen = { latex: item.latex, knobs }
    return knobs
  })
  const eps = $derived(last.eveps)
  const delta = $derived(last.evdel)
  const places = $derived([last.evat, last.evaty].filter((k) => k !== undefined))
  // 切ったときに欄が縮むと、下まで送った幅の狭い画面では、巻き戻って押したスイッチが動く。⚙ を開いている間は、いちばん高かった分の場所を残す
  let height = $state(0)
  let tall = $state(0)
  $effect(() => {
    if (height > tall) tall = height
  })
  /** N は整数 */
  const whole = $derived(/^[i-nN]/.test(delta?.name ?? ''))

  const num = (k: SceneKnob) => {
    const v = Number(k.slider === null ? (item.view?.[k.key] ?? k.value) : k.value)
    return Number.isFinite(v) ? Number(v.toPrecision(6)) : k.value
  }
  /** 欄に式（スライダーの名前）を書いてあるか、文の中の幅がスライダーなら、棒では動かさない */
  const bound = (k: SceneKnob) => k.slider !== null || item.fieldExprs?.[`view.${k.key}`] !== undefined
  const why = (k: SceneKnob) => (k.slider !== null ? `スライダー ${k.name} の値です（図の点をつかむと、スライダーが動きます）` : bound(k) ? '欄に式を書いています（欄に数を書くと式が外れます）' : undefined)
</script>

{#snippet bar(k: SceneKnob, label: string, off: boolean)}
  <div class="row" class:off>
    <span class="name">{k.name}</span>
    <input
      type="range"
      min={whole && k.key === 'evdel' ? 1 : 0}
      max={whole && k.key === 'evdel' ? 100 : 1}
      step={whole && k.key === 'evdel' ? 1 : 0.002}
      value={whole && k.key === 'evdel' ? num(k) : slideOf(num(k))}
      disabled={off || bound(k)}
      title={why(k)}
      aria-label={whole && k.key === 'evdel' ? label : `${label}（${EPS_MIN} から ${EPS_MAX} まで）`}
      oninput={(e) => onView({ [k.key]: whole && k.key === 'evdel' ? e.currentTarget.valueAsNumber : epsOf(e.currentTarget.valueAsNumber) })}
    />
    {#if k.slider !== null}
      <span class="value">{num(k)}</span>
    {:else}
      <EditableValue chars={7} value={num(k)} {label} onChange={(v) => (k.key === 'evdel' || v > 0) && onView({ [k.key]: v, ...(k.key === 'evdel' ? { evown: true } : {}) })} {...field(`view.${k.key}`)} />
    {/if}
  </div>
{/snippet}

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ evon: e.currentTarget.checked || undefined })} />
  証拠・反例を図に出す
</label>
<div style:min-height="{tall}px">
  <div bind:clientHeight={height}>
    {#if on}
      {#if eps}
        {@render bar(eps, `帯の幅の半分 ${eps.name}`, false)}
      {/if}
      {#if delta}
        <div class="row">
          <span class="name">{delta.name} の選び方</span>
          <label class="pick">
            <input type="radio" checked={!own && delta.slider === null} disabled={delta.slider !== null} onchange={() => onView({ evown: undefined })} />
            使える{whole ? '最小' : '最大'}
          </label>
          <label class="pick">
            <input type="radio" checked={own || delta.slider !== null} disabled={delta.slider !== null} onchange={() => onView({ evown: true })} />
            自分で選ぶ
          </label>
        </div>
        {@render bar(delta, `自分で選ぶ ${delta.name}`, !own && delta.slider === null)}
      {/if}
      {#each places as k (k.key)}
        <div class="row">
          <span class="name">{k.name}</span>
          <EditableValue chars={7} value={num(k)} label="{k.name} の値（図の点をつかんでも動く）" onChange={(v) => onView({ [k.key]: v, ...(k.key === 'evaty' && item.view?.evat === undefined && last.evat ? { evat: num(last.evat) } : {}), ...(k.key === 'evat' && last.evaty && item.view?.evaty === undefined ? { evaty: num(last.evaty) } : {}) })} {...field(`view.${k.key}`)} />
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 auto;
    min-width: 3em;
  }

  .row input[type='range'] {
    flex: 1 1 0;
    min-width: 0;
  }

  .pick {
    display: flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
  }

  .value {
    min-width: 5em;
    text-align: right;
  }

  .off {
    opacity: 0.5;
  }
</style>
