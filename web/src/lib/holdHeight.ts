// 数を動かしている間に中の行が出入りしても、下の部品が動かないように、欄の高さを同じ幅で前に出た高さより低くしない（docs/ui-layout.md）

/** `on` が空でない間だけ効く。`on`（ふつうは行の式）か幅が変わったら、覚えた高さを忘れる */
export function holdHeight(node: HTMLElement, on: string) {
  let [width, tallest] = [0, 0]
  const look = () => {
    if (!on) return
    if (node.clientWidth !== width) [width, tallest, node.style.minHeight] = [node.clientWidth, 0, '']
    const h = node.getBoundingClientRect().height
    if (h > tallest) {
      tallest = h
      node.style.minHeight = `${h}px`
    }
  }
  const watch = new ResizeObserver(look)
  watch.observe(node)
  return {
    update(next: string) {
      if (next !== on) [tallest, node.style.minHeight] = [0, '']
      on = next
      look()
    },
    destroy: () => watch.disconnect(),
  }
}
