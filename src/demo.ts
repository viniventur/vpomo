// O relógio de exemplo do `pnpm dev` num navegador comum: faz o papel da casca (src-tauri/src/lib.rs),
// em memória, para mexer no visual sem o Tauri. "?rapido" faz cada minuto durar um segundo.

import type { DadosDoAviso, Modo, Preferencias, Relogio, Retrato, Tarefas } from './lib/api.ts'

const rapido = typeof location !== 'undefined' && new URLSearchParams(location.search).has('rapido')
const MIN = rapido ? 1000 : 60_000

let preferencias: Preferencias = {
  tema: 'sistema',
  focoMin: 25,
  pausaCurtaMin: 5,
  pausaLongaMin: 15,
  intervaloPausaLonga: 4,
  iniciarPausaSozinha: false,
  iniciarFocoSozinho: false,
  concluirTarefaSozinha: false,
  passarParaAProxima: true,
  avisar: true,
  posicaoDoAviso: 'topo',
  segundosDoAviso: 15,
  contagemNaBarra: true,
  tarefaNaBarra: false,
  procurarVersao: true,
  som: true,
  toqueFimDoFoco: 'sino',
  toqueFimDaPausa: 'acorde',
  iniciarComWindows: false,
}

let tarefas: Tarefas = {
  lista: [
    { id: 'a', titulo: 'Revisar o relatório do trimestre', nota: '', estimados: 3, feitos: 1, concluida: false },
    { id: 'b', titulo: 'Responder os e-mails da manhã', nota: 'Só os que pedem resposta', estimados: 1, feitos: 0, concluida: false },
    { id: 'c', titulo: 'Ler o capítulo 4', nota: '', estimados: 2, feitos: 2, concluida: true },
  ],
  ativa: 'a',
}

const duracao = (modo: Modo) =>
  (modo === 'foco' ? preferencias.focoMin : modo === 'pausaCurta' ? preferencias.pausaCurtaMin : preferencias.pausaLongaMin) * MIN

let relogio: Relogio = { modo: 'foco', rodando: false, terminaEm: 0, restanteMs: 25 * MIN, duracaoMs: 25 * MIN, concluidos: 1 }

const ouvintes = new Map<string, Set<(v: unknown) => void>>()
const emitir = (evento: string, valor: unknown) => ouvintes.get(evento)?.forEach((f) => f(valor))
const retrato = (): Retrato => ({ relogio: { ...relogio }, tarefas: structuredClone(tarefas) })

function trocar(modo: Modo) {
  relogio = { ...relogio, modo, rodando: false, duracaoMs: duracao(modo), restanteMs: duracao(modo) }
}

function terminar(): DadosDoAviso {
  const de = relogio.modo
  let para: Modo = 'foco'
  if (de === 'foco') {
    relogio.concluidos += 1
    para = relogio.concluidos % preferencias.intervaloPausaLonga === 0 ? 'pausaLonga' : 'pausaCurta'
    const ativa = tarefas.lista.find((t) => t.id === tarefas.ativa)
    if (ativa) ativa.feitos += 1
  }
  trocar(para)
  const iniciou = para === 'foco' ? preferencias.iniciarFocoSozinho : preferencias.iniciarPausaSozinha
  if (iniciou) relogio = { ...relogio, rodando: true, terminaEm: Date.now() + relogio.restanteMs }
  const ativa = tarefas.lista.find((t) => t.id === tarefas.ativa)
  return {
    de,
    para,
    iniciou,
    minutos: duracao(para) / MIN,
    tarefa: ativa?.titulo ?? null,
    feitos: ativa?.feitos ?? 0,
    estimados: ativa?.estimados ?? 0,
    concluidos: relogio.concluidos,
    segundos: preferencias.segundosDoAviso,
    teste: false,
  }
}

setInterval(() => {
  if (relogio.rodando && Date.now() >= relogio.terminaEm) {
    const aviso = terminar()
    console.log('[demo] fim da sessão', aviso)
    emitir('retrato', retrato())
  }
}, 200)

export const demo = {
  ouvir(evento: string, f: (v: unknown) => void): Promise<() => void> {
    const lista = ouvintes.get(evento) ?? new Set()
    lista.add(f)
    ouvintes.set(evento, lista)
    return Promise.resolve(() => lista.delete(f))
  },

  async chamar(comando: string, args: Record<string, unknown> = {}): Promise<unknown> {
    const agora = Date.now()
    switch (comando) {
      case 'retrato':
        return retrato()
      case 'acao': {
        const acao = args.acao as string
        if (acao === 'alternar') acao_alternar(agora)
        else if (acao === 'pular') terminar()
        else if (acao === 'zerar') relogio.concluidos = 0
        else if (acao === 'trocar') trocar(args.modo as Modo)
        emitir('retrato', retrato())
        return
      }
      case 'gravar_tarefas':
        tarefas = structuredClone(args.tarefas as Tarefas)
        emitir('retrato', retrato())
        return
      case 'ler_preferencias':
        return { ...preferencias }
      case 'definir_preferencias':
        preferencias = { ...(args.preferencias as Preferencias) }
        if (!relogio.rodando && relogio.restanteMs === relogio.duracaoMs) trocar(relogio.modo)
        emitir('retrato', retrato())
        emitir('preferencias', { ...preferencias })
        return { ...preferencias }
      case 'aviso_atual':
        return null
      default:
        return
    }
  },
}

function acao_alternar(agora: number) {
  if (relogio.rodando) {
    relogio = { ...relogio, rodando: false, restanteMs: Math.max(0, relogio.terminaEm - agora) }
  } else {
    relogio = { ...relogio, rodando: true, terminaEm: agora + relogio.restanteMs }
  }
}
