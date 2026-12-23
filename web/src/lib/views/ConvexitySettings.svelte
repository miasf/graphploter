<script lang="ts">
  // 平面の集合の行の ⚙（文書 30 の DF10）: 支持線を回す・角の法線の扇・極集合を重ねる／小窓・ほかの集合と分ける直線。
  // 値は item.view に入れる。鍵と既定は core/src/views/convexity.rs（decorate）と同じ。項目は、ほかの項目の値で出し入れしない（docs/ui-layout.md）
  import { untrack } from 'svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, ask }: ViewPanelProps = $props()

  const on = (key: string, initial: boolean) => (item.view?.[key] === undefined ? initial : item.view[key] === true)
  const polar = $derived(String(item.view?.polar ?? ''))
  const chosen = $derived(String(item.view?.with ?? ''))
  /** 分ける相手に選べる集合の名前（計算エンジンに聞く。欄を開いたとき・さわったときに聞き直す） */
  let names = $state<string[]>([])
  const list = $derived(chosen && !names.includes(chosen) ? [...names, chosen] : names)
  async function refresh() {
    try {
      const got = (await ask('convexity', 'names')).head.names
      if (Array.isArray(got)) names = got.map(String)
    } catch {
      // まだ計算していない行・止まった Worker: 今の並びのまま
    }
  }
  $effect(() => {
    void item.id
    untrack(refresh)
  })
  /** 名前の見せ方: C0 → C₀ */
  const shown = (n: string) => n.replace(/\d+$/, (d) => [...d].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join(''))
</script>

<div class="convexity" role="group" aria-label="凸な集合の見方">
  <label class="check">
    <input type="checkbox" checked={on('support', false)} onchange={(e) => onView({ support: e.currentTarget.checked || undefined })} />
    支持線（向きを ▶ で回す）
  </label>
  <label class="check">
    <input type="checkbox" checked={on('fan', true)} disabled={!on('support', false)} onchange={(e) => onView({ fan: e.currentTarget.checked ? undefined : false })} />
    角の法線の扇
  </label>
  <div class="sliders">
    <span class="label">極集合を並べる</span>
    <select value={polar} aria-label="極集合を並べる" onchange={(e) => onView({ polar: e.currentTarget.value || undefined })}>
      <option value="">並べない</option>
      <option value="over">図に重ねる</option>
      <option value="pane">式の下の小窓に</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">分ける直線の相手</span>
    <select value={chosen} aria-label="分ける直線の相手の集合" onpointerdown={refresh} onfocus={refresh} onchange={(e) => onView({ with: e.currentTarget.value || undefined })}>
      <option value="">なし</option>
      {#each list as n (n)}<option value={n}>{shown(n)}</option>{/each}
    </select>
  </div>
  <p class="hint">相手には、名前を付けた平面の集合（B = … の行）を選べます。凸でない集合は、凸包で見ます。</p>
</div>

<style>
  .convexity {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
</style>
