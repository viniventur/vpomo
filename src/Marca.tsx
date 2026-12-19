/** O logo: um relógio com o contorno do próprio quadrado, os ponteiros em ciano com os nós nas pontas (o das
 *  horas, à esquerda, um pouco mais curto) e o eixo em tinta no centro. É o desenho do ícone do app
 *  (src-tauri/icons/fonte.svg); pequeno (até 40 px), sai com os traços mais grossos, como o
 *  fonte-pequena.svg, para o contorno e os ponteiros não sumirem. */
export function Marca({ tamanho = 26 }: { tamanho?: number }) {
  const pequeno = tamanho <= 40
  const [borda, traco, no] = pequeno ? [7, 9, 9] : [3.5, 4.5, 5.5]
  // As pontas a 42° do 12: a das horas mais curta que a dos minutos.
  const [horas, minutos] = pequeno ? [27, 36] : [29, 38]
  const ponta = (graus: number, raio: number) => {
    const t = (graus * Math.PI) / 180
    return [60 + Math.sin(t) * raio, 60 - Math.cos(t) * raio] as const
  }
  const [hx, hy] = ponta(-42, horas)
  const [mx, my] = ponta(42, minutos)
  return (
    <svg width={tamanho} height={tamanho} viewBox="0 0 120 120" aria-hidden="true">
      <rect width={120} height={120} rx={26} fill="#ffffff" />
      <rect x={9} y={9} width={102} height={102} rx={17} fill="none" stroke="#201e1d" strokeWidth={borda} />
      <path d={`M60 60 L${hx} ${hy} M60 60 L${mx} ${my}`} fill="none" stroke="#0088b0" strokeWidth={traco} strokeLinecap="round" />
      <circle cx={hx} cy={hy} r={no} fill="#0088b0" />
      <circle cx={mx} cy={my} r={no} fill="#0088b0" />
      <circle cx={60} cy={60} r={7} fill="#201e1d" />
      <circle cx={60} cy={60} r={2.2} fill="#ffffff" />
    </svg>
  )
}
