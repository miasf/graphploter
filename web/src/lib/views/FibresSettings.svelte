<script lang="ts">
  // 像の 1 点に来る元の点（core/src/views/fibres.rs）の ⚙。使えない項目は、消さずに薄くする（項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import MathInput from '../MathInput.svelte'
  import { latexToText } from '../latex.ts'
  import type { ViewPanelProps } from './panels'
  import { FIBRE, FIBRE_PLACE, isOn, putWeight, weightLatex } from './fibreRow.ts'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(isOn(item.view))
  /** 区間からの写像: つかめる点の横の座標が y */
  const handle = $derived(item.scene?.handles.find((h) => h.write.some((w) => w && 'setting' in w && w.setting === FIBRE_PLACE)))
  const place = $derived(Number(item.view?.[FIBRE_PLACE] ?? handle?.at[0] ?? 0))
  let unread = $state(false)

  function put(latex: string) {
    const { patch, unread: bad } = putWeight(latex, latexToText)
    unread = bad
    onView(patch)
  }
</script>

<label class="row">
  <input type="checkbox" checked={on} onchange={(e) => onView({ [FIBRE]: e.currentTarget.checked ? true : undefined })} />
  元の点を見る（像の点をたたくと、来る元が光る）
</label>
<div class="row" class:off={!on || !!handle} title={unread ? '式がまだ読めません' : '元の文字（x など）で書く。負の重みもよい'}>
  <span class="name">元の重み w(x)</span>
  <MathInput small value={weightLatex(item.view)} placeholder={'1'} label="元の点の重み" onInput={(v) => v !== weightLatex(item.view) && put(v)} />
</div>
<div class="row" class:off={!on || !handle}>
  <span class="name">見る値 y</span>
  <EditableValue chars={7} value={place} label="元をたどる値 y（区間からの写像だけ）" onChange={(v) => onView({ [FIBRE_PLACE]: v })} {...field(`view.${FIBRE_PLACE}`)} />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 8em;
  }

  .off {
    opacity: 0.5;
  }
</style>
