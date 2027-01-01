<script lang="ts">
  // 式のすぐ下の、図を出す・しまうボタン（項を矢印でつなぐ・番号ごとに開く・収束する範囲・特異点のまわり…）。見た目と押し方はここ 1 か所。
  // 押しても文は変えず（文が「元の図に戻す」に替わると、どの図を出しているかが分からず、幅も変わる）、塗りつぶしと aria-pressed で示す（docs/ui-layout.md）
  interface Props {
    on: boolean
    label: string
    /** 押す前の説明（出る図） */
    title?: string
    /** 出している間の説明 */
    back?: string
    onclick: () => void
  }
  let { on, label, title, back = '図を閉じて、元の図に戻します', onclick }: Props = $props()
</script>

<!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
<button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} {onclick} title={on ? back : title}>{label}</button>

<style>
  button {
    display: block;
    margin: 6px 0 0;
    padding: 4px 12px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    text-align: center;
    cursor: pointer;
  }
  .on {
    background: #2d70b3;
    color: #fff;
  }
</style>
