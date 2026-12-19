import { describe, expect, it } from 'vitest'
import type { Relogio, Tarefa } from '../src/lib/api.ts'
import { duracaoCurta, mmss, previsao, restante, totais } from '../src/lib/tempo.ts'

const MIN = 60_000
const d = { focoMin: 25, pausaCurtaMin: 5, pausaLongaMin: 15, intervaloPausaLonga: 4 }

function relogio(r: Partial<Relogio>): Relogio {
  return { modo: 'foco', rodando: false, terminaEm: 0, restanteMs: 25 * MIN, duracaoMs: 25 * MIN, concluidos: 0, ...r }
}

function tarefa(estimados: number, feitos: number, concluida = false): Tarefa {
  return { id: String(Math.random()), titulo: 't', nota: '', estimados, feitos, concluida }
}

describe('o tempo', () => {
  it('conta o que falta correndo e parado', () => {
    expect(restante(relogio({ rodando: true, terminaEm: 10_000 }), 4_000)).toBe(6_000)
    expect(restante(relogio({ rodando: true, terminaEm: 10_000 }), 99_000)).toBe(0)
    expect(restante(relogio({ restanteMs: 7_000 }), 99_000)).toBe(7_000)
  })

  it('mostra mm:ss arredondando para cima', () => {
    expect(mmss(25 * MIN)).toBe('25:00')
    expect(mmss(299_200)).toBe('05:00')
    expect(mmss(299_000)).toBe('04:59')
    expect(mmss(-5)).toBe('00:00')
  })

  it('soma os pomodoros das tarefas', () => {
    expect(totais([tarefa(4, 1), tarefa(2, 3), tarefa(3, 1, true)])).toEqual({ feitos: 5, estimados: 9, faltam: 3 })
  })

  it('diz a duração curta', () => {
    expect(duracaoCurta(45 * MIN)).toBe('45 min')
    expect(duracaoCurta(138 * MIN)).toBe('2,3 h')
  })
})

describe('a previsão de término', () => {
  it('sem pomodoro faltando, não há previsão', () => {
    expect(previsao(0, relogio({}), d, 0)).toBeNull()
  })

  it('três focos com duas pausas curtas entre eles', () => {
    expect(previsao(3, relogio({}), d, 1_000)).toEqual({ termina: 1_000 + 85 * MIN, ms: 85 * MIN })
  })

  it('conta o que falta do foco de agora e a pausa longa na vez dela', () => {
    // O quarto foco, com 10 min faltando: depois dele vem a longa.
    const r = relogio({ concluidos: 3, rodando: true, terminaEm: 10 * MIN })
    expect(previsao(2, r, d, 0)?.ms).toBe((10 + 15 + 25) * MIN)
  })

  it('numa pausa, ela termina antes do próximo foco', () => {
    const r = relogio({ modo: 'pausaCurta', concluidos: 1, restanteMs: 5 * MIN, duracaoMs: 5 * MIN })
    expect(previsao(2, r, d, 0)?.ms).toBe((5 + 25 + 5 + 25) * MIN)
  })
})
