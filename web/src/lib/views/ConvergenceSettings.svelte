<script lang="ts">
  // 誤差の図の ⚙（文書 30 の DF5）: 入り切り・本当の値・横の量と範囲・目盛り・積分の決まり・重ねる行・基準の傾き。
  // 値は item.view に入れる。鍵と既定は core/src/views/convergence.rs と同じ。入り切りのスイッチはいちばん上で、項目はその下に出る（docs/ui-layout.md）
  import { untrack } from 'svelte'
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { ERR_ON, hasRules, toggled } from './convergence'

  let { item, onView, ask, field }: ViewPanelProps = $props()

  const RULES = [
    ['left', '左端'],
    ['right', '右端'],
    ['mid', '真ん中'],
    ['trap', '台形'],
    ['simpson', 'シンプソン'],
  ] as const
  const RULE_KEYS = RULES.map((r) => r[0])
  const GUIDES = ['1', '2', '4'] as const

  const on = $derived(item.view?.[ERR_ON] === true)
  const text = (key: string) => String(item.view?.[key] ?? '')
  const own = $derived(item.view?.errOwn === true)
  const truth = $derived(item.scene?.errors?.truth ?? [])
  const integral = $derived(/^\s*(?:[^=]*=)?\s*\\int(?![a-z])/.test(item.latex))
  const rules = $derived(item.view?.errRules === undefined ? (integral ? 'left,mid,trap' : '') : text('errRules'))
  const withs = $derived(text('errWith'))
  const chosen = $derived(withs.split(',').filter(Boolean))

  /** 重ねる相手に選べる名前（計算エンジンに聞く。⚙ を開いたとき・この欄をさわったとき） */
  let names = $state<string[]>([])
  const list = $derived([...names, ...chosen.filter((n) => !names.includes(n))])
  async function refresh() {
    try {
      const got = (await ask('convergence', 'names')).head.names
      if (Array.isArray(got)) names = got.map(String)
    } catch {
      // まだ計算していない行: 今の並びのまま
    }
  }
  $effect(() => {
    void item.id
    if (on) untrack(refresh)
  })
  const shown = (n: string) => n.replace(/\d+$/, (d) => [...d].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join(''))

  /**
   * 切ったとき、項目のあった高さを ⚙ を閉じるまで空けておく（下の端まで送ってあると、中身が縮んだ分だけスイッチがずれて、
   * 続けて押せなくなるため。docs/ui-layout.md）
   */
  let height = $state(0)
  let kept = $state(0)
  function toggle(yes: boolean) {
    kept = yes ? 0 : height
    onView({ [ERR_ON]: yes || undefined })
  }

  const KEYS = ['errTrue', 'errTrueY', 'errTrueZ']
  const count = $derived(Math.max(1, Math.min(3, truth.length)))
  function setOwn(yes: boolean) {
    if (!yes) return onView({ errOwn: undefined })
    // 今の値から始める
    onView({ errOwn: true, ...Object.fromEntries(KEYS.slice(0, count).map((k, j) => [k, item.view?.[k] ?? truth[j] ?? 0])) })
  }
  /** 範囲の欄: 空なら自動。数でなければ前の値に戻す */
  function setEnd(input: HTMLInputElement, key: string) {
    const v = Number(input.value.trim().replace('−', '-'))
    if (input.value.trim() === '') onView({ [key]: undefined })
    else if (v > 0 && Number.isFinite(v)) onView({ [key]: v })
    input.value = text(key)
  }
  function setVar(input: HTMLInputElement) {
    const name = input.value.trim().replace(/^\\/, '')
    if (name === '' || /^[A-Za-z]+\d*$/.test(name)) onView({ errVar: name || undefined })
    input.value = text('errVar')
  }
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => toggle(e.currentTarget.checked)} />
  誤差の図（本当の値との差と、次数）
</label>
{#if on}
  <div class="convergence" role="group" aria-label="誤差の図" bind:offsetHeight={height}>
    <div class="sliders">
      <span class="label">本当の値</span>
      <select value={own ? 'own' : ''} aria-label="本当の値の決め方" onchange={(e) => setOwn(e.currentTarget.value === 'own')}>
        <option value="">自動（極限・積分・行き着く点）</option>
        <option value="own">自分で書く</option>
      </select>
    </div>
    <div class="line">
      <span class="label">値</span>
      {#each KEYS.slice(0, count) as k, j (k)}
        <EditableValue chars={9} value={Number(item.view?.[k] ?? truth[j] ?? 0)} label="本当の値{count > 1 ? `の ${j + 1} 番目の成分` : ''}" disabled={!own} onChange={(v) => onView({ [k]: v })} {...field(`view.${k}`)} />
      {/each}
    </div>
    <div class="sliders">
      <span class="label">横の量</span>
      <select value={text('errBy')} aria-label="横の量" onchange={(e) => onView({ errBy: e.currentTarget.value || undefined })}>
        <option value="">自動</option>
        <option value="count">番号（大きくする）</option>
        <option value="step">刻み（0 に近づける）</option>
      </select>
    </div>
    <label class="line">
      <span class="label">動かす数</span>
      <input class="short" type="text" autocapitalize="off" value={text('errVar')} placeholder="自動" title="番号・刻みにするスライダーの名前（h・n・delta など）" onchange={(e) => setVar(e.currentTarget)} />
    </label>
    <div class="line">
      <span class="label">調べる範囲</span>
      <input class="short" type="text" inputmode="text" value={text('errFrom')} placeholder="自動" aria-label="調べる範囲の小さい端" onchange={(e) => setEnd(e.currentTarget, 'errFrom')} />
      <span>〜</span>
      <input class="short" type="text" inputmode="text" value={text('errTo')} placeholder="自動" aria-label="調べる範囲の大きい端" onchange={(e) => setEnd(e.currentTarget, 'errTo')} />
    </div>
    <div class="sliders">
      <span class="label">番号の選び方</span>
      <select value={text('errGrid')} aria-label="番号の選び方" onchange={(e) => onView({ errGrid: e.currentTarget.value || undefined })}>
        <option value="">奇数も偶数も</option>
        <option value="double">2 倍ずつ</option>
      </select>
    </div>
    <div class="sliders">
      <span class="label">目盛り</span>
      <select value={text('errAxes')} aria-label="目盛り" onchange={(e) => onView({ errAxes: e.currentTarget.value || undefined })}>
        <option value="">自動</option>
        <option value="log">両対数（番号・刻みのべき）</option>
        <option value="semi">縦だけ対数（1 歩ごとの倍率）</option>
      </select>
    </div>
    <div class="line" role="group" aria-label="基準の傾き">
      <span class="label">基準の傾き</span>
      {#each GUIDES as g (g)}
        <label class="check"><input type="checkbox" checked={text('errGuides').split(',').includes(g)} onchange={(e) => onView({ errGuides: toggled(text('errGuides'), g, e.currentTarget.checked, GUIDES) })} />{g}</label>
      {/each}
    </div>
    {#if hasRules(item)}
      <div class="line" role="group" aria-label="比べる近似">
        <span class="label">比べる近似</span>
        {#each RULES as [key, name] (key)}
          <!-- 全部外したら、空の文で覚える（既定の 3 本に戻らないように） -->
          <label class="check"><input type="checkbox" checked={rules.split(',').includes(key)} onchange={(e) => onView({ errRules: toggled(rules, key, e.currentTarget.checked, RULE_KEYS) ?? (integral ? '' : undefined) })} />{name}</label>
        {/each}
      </div>
    {/if}
    <!-- 名前の一覧で高さが変わるので、いちばん下 -->
    <div class="line" role="group" aria-label="重ねる行" onpointerenter={refresh}>
      <span class="label">重ねる行</span>
      {#each list as n (n)}
        <label class="check"><input type="checkbox" checked={chosen.includes(n)} onchange={(e) => onView({ errWith: toggled(withs, n, e.currentTarget.checked) })} />{shown(n)}</label>
      {:else}
        <span class="hint">番号か刻みがそろう、名前の付いた行（D(h) = …・a_n = …）を選べます</span>
      {/each}
    </div>
  </div>
{:else if kept > 0}
  <div style:height="{kept}px"></div>
{/if}

<style>
  .convergence {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    min-height: 28px;
    font-size: 13px;
  }
  .short {
    flex: 0 1 6em;
    width: 6em;
    min-width: 0;
  }
</style>
