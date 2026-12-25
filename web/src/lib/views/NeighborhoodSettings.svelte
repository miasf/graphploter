<script lang="ts">
  // ε と δ の ⚙ の項目（文書 30 の DF3）: 入り切り・ε・点 a・L・K・x によらない δ と N・見る区間
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/neighborhood.rs・
  // neighborhood/uniform.rs と同じ。どの項目を出すかは行の形だけで決め（neighborhoodRow.ts）、入り切りのスイッチはいちばん上
  // （押しても、押した所は動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { isPairLimit } from './approachPaths'
  import { EPS_MAX, EPS_MIN, epsOf, slideOf, neighborhoodKind, RANGE_ENDS } from './neighborhoodRow'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(neighborhoodKind(item))
  const on = $derived(item.view?.nbhd === true)
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
  const eps = $derived(num('nbeps', 0.5))
  /** 欄に式（スライダーの名前）を書いてあれば、棒では動かさない */
  const bound = $derived(item.fieldExprs?.['view.nbeps'] !== undefined)
  /** 点の欄に出す数: まだ選んでいなければ、計算エンジンが選んだ点（つかめる点の所） */
  const usual = (key: 'nbat' | 'nbaty') => {
    const h = item.scene?.feature === 'neighborhood' ? item.scene.handles[0] : undefined
    return h ? Number(h.at[key === 'nbat' ? 0 : 1].toPrecision(6)) : 1
  }
  const claim = $derived(kind === 'family')
  /** 2 変数（円板の半径 δ を自分で選べる。issue 127） */
  const disc = $derived(kind === 'surface' || isPairLimit(item))
  const ownDelta = $derived(item.view?.nbdel !== undefined)
  const canUniform = $derived(kind === 'curve' || claim)
  const uniform = $derived(claim || item.view?.nbuni === true)
  const ends = $derived(String(item.view?.nbends ?? ''))

  /** L の欄: 空なら既定（極限の値・f(a)）に戻す。数でなければ入れず、前の値に戻す */
  function changeL(input: HTMLInputElement) {
    const text = input.value.trim().replace('−', '-')
    if (text === '') onView({ nbval: undefined })
    else if (Number.isFinite(Number(text))) onView({ nbval: Number(text) })
    input.value = String(item.view?.nbval ?? '')
  }
</script>

{#snippet value(key: string, name: string, label: string, v: number, ok: (v: number) => boolean)}
  <div class="row">
    <span class="name">{name}</span>
    <EditableValue chars={7} value={v} {label} onChange={(n) => ok(n) && onView({ [key]: n })} {...field(`view.${key}`)} />
  </div>
{/snippet}

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ nbhd: e.currentTarget.checked || undefined })} />
  {kind === 'sequence' || claim ? 'ε と N（帯に入り続ける番号）' : 'ε と δ（帯に入る範囲）'}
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
      oninput={(e) => onView({ nbeps: epsOf(e.currentTarget.valueAsNumber) })}
    />
    <EditableValue chars={7} value={eps} label="帯の幅の半分 ε" onChange={(v) => v > 0 && onView({ nbeps: v })} {...field('view.nbeps')} />
  </div>
  {#if kind === 'curve' || kind === 'surface'}
    {@render value('nbat', '点 a', '近づく先の点の横の座標 a（図の点をつかんでも動く）', num('nbat', usual('nbat')), () => true)}
  {/if}
  {#if kind === 'surface'}
    {@render value('nbaty', '点 b', '近づく先の点の縦の座標 b', num('nbaty', usual('nbaty')), () => true)}
  {/if}
  {#if disc}
    <label class="check">
      <input type="checkbox" checked={ownDelta} onchange={(e) => onView({ nbdel: e.currentTarget.checked ? 0.5 : undefined })} />
      自分で選んだ δ の円板も描く
    </label>
    <!-- 切っても消さずに薄くする（下の項目が動かない） -->
    <div class="row" class:off={!ownDelta}>
      <span class="name">選ぶ δ</span>
      <EditableValue chars={7} value={num('nbdel', 0.5)} label="自分で選ぶ円板の半径 δ（ε のスライダーの式も書ける）" disabled={!ownDelta} onChange={(v) => v > 0 && onView({ nbdel: v })} {...field('view.nbdel')} />
    </div>
  {/if}
  {#if !claim}
    <label class="row">
      <span class="name">L</span>
      <input
        type="text"
        inputmode="text"
        value={String(item.view?.nbval ?? '')}
        placeholder={kind === 'curve' || kind === 'surface' ? 'f(a)' : '極限の値'}
        title="ほかの数を書くと、その数に近づくかを試せます"
        onchange={(e) => changeL(e.currentTarget)}
      />
    </label>
  {/if}
  {#if kind === 'limit' || kind === 'sequence'}
    {@render value('nbbig', '値が ∞ なら K', '値が ∞ の極限で、超えるべき高さ K', num('nbbig', 5), (v) => v > 0)}
  {/if}
  {#if kind === 'curve'}
    <label class="check">
      <input type="checkbox" checked={uniform} onchange={(e) => onView({ nbuni: e.currentTarget.checked || undefined })} />
      点によらない δ も調べる（一様連続）
    </label>
  {/if}
  {#if canUniform && uniform}
    <label class="row">
      <span class="name">調べる区間</span>
      <select value={ends} onchange={(e) => onView({ nbends: e.currentTarget.value || undefined })}>
        {#each RANGE_ENDS as [key, name] (key)}
          <option value={key}>{name}</option>
        {/each}
      </select>
    </label>
    <div class="row" class:off={ends.startsWith('i')}>
      <span class="name">左の端 p</span>
      <EditableValue chars={7} value={num('nblo', 0)} label="区間の左の端 p" onChange={(v) => onView({ nblo: v })} {...field('view.nblo')} />
    </div>
    <div class="row" class:off={ends.endsWith('i')}>
      <span class="name">右の端 q</span>
      <EditableValue chars={7} value={num('nbhi', 1)} label="区間の右の端 q" onChange={(v) => onView({ nbhi: v })} {...field('view.nbhi')} />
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

  .name {
    flex: 0 0 7em;
  }

  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .off {
    opacity: 0.5;
  }
</style>
