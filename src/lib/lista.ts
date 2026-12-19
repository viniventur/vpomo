/** A lista com o item `de` tirado do lugar e posto em `para` (o índice que ele terá na lista nova). */
export function moverPara<T>(lista: T[], de: number, para: number): T[] {
  if (de === para || de < 0 || de >= lista.length) return lista
  const nova = [...lista]
  const [item] = nova.splice(de, 1)
  nova.splice(Math.max(0, Math.min(para, nova.length)), 0, item as T)
  return nova
}

/** Para onde vai o item arrastado: quantos dos outros têm o meio acima do meio dele agora. */
export function destino(caixas: { top: number; height: number }[], de: number, centro: number): number {
  return caixas.reduce((n, b, i) => (i !== de && b.top + b.height / 2 < centro ? n + 1 : n), 0)
}

/** Quanto cada item se desloca enquanto um outro é arrastado de `de` para `para`: os do meio do caminho
 *  andam uma vaga (a altura do arrastado mais o vão) para abrir espaço. */
export function deslocamento(i: number, de: number, para: number, vaga: number): number {
  if (i === de) return 0
  if (de < para && i > de && i <= para) return -vaga
  if (para < de && i >= para && i < de) return vaga
  return 0
}
