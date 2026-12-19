// O tempo e os modos: o que falta, o mm:ss, os nomes e a previsão de término (o "Termina às" do pomofocus).

import type { Modo, Relogio, Tarefa } from './api.ts'

export const NOME_DO_MODO: Record<Modo, string> = {
  foco: 'Foco',
  pausaCurta: 'Pausa curta',
  pausaLonga: 'Pausa longa',
}

/** Quanto falta agora (ms, nunca negativo). */
export function restante(r: Relogio, agora: number): number {
  return Math.max(0, r.rodando ? r.terminaEm - agora : r.restanteMs)
}

/** "04:59", arredondando para cima (com 299,2 s faltando, ainda é 05:00). */
export function mmss(ms: number): string {
  const s = Math.ceil(Math.max(0, ms) / 1000)
  return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`
}

/** As durações das sessões, em minutos, e de quantos em quantos focos vem a pausa longa. */
export interface Duracoes {
  focoMin: number
  pausaCurtaMin: number
  pausaLongaMin: number
  intervaloPausaLonga: number
}

/** Os pomodoros: os feitos e os estimados das tarefas abertas e das feitas (o "Pomos: 3/8"). */
export function totais(lista: Tarefa[]): { feitos: number; estimados: number; faltam: number } {
  let feitos = 0
  let estimados = 0
  let faltam = 0
  for (const t of lista) {
    feitos += t.feitos
    estimados += t.estimados
    if (!t.concluida) faltam += Math.max(0, t.estimados - t.feitos)
  }
  return { feitos, estimados, faltam }
}

/**
 * Quando os pomodoros que faltam terminam, contando as pausas entre eles (a longa na vez dela) e o que
 * falta da sessão de agora. Com um foco em curso, ele é o primeiro dos que faltam; numa pausa, ela termina
 * antes do próximo foco. Devolve null quando não falta nenhum.
 */
export function previsao(faltam: number, r: Relogio, d: Duracoes, agora: number): { termina: number; ms: number } | null {
  if (faltam <= 0) return null
  const min = 60_000
  const intervalo = Math.max(1, d.intervaloPausaLonga)
  let ms = 0
  let concluidos = r.concluidos
  let focos = faltam
  if (r.modo === 'foco') {
    // O foco de agora é o primeiro dos que faltam.
    ms += restante(r, agora)
    focos -= 1
    concluidos += 1
  } else {
    ms += restante(r, agora)
  }
  for (let i = 0; i < focos; i++) {
    // Antes de cada foco, a pausa do foco anterior (se o anterior acabou de ser o de agora ou um destes).
    if (r.modo === 'foco' || i > 0) ms += (concluidos % intervalo === 0 ? d.pausaLongaMin : d.pausaCurtaMin) * min
    ms += d.focoMin * min
    concluidos += 1
  }
  return { termina: agora + ms, ms }
}

/** "16:45" */
export function horaCurta(ms: number): string {
  const d = new Date(ms)
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
}

/** "2,3 h" ou "45 min". */
export function duracaoCurta(ms: number): string {
  const min = Math.round(ms / 60_000)
  if (min < 60) return `${min} min`
  return `${(min / 60).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} h`
}
