// A ponte com a casca (src-tauri/src/lib.rs): os comandos e os eventos do app. Num navegador comum (pnpm
// dev), tudo passa pelo relógio de exemplo de demo.ts, para mexer no visual sem o Tauri.

import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { demo } from '../demo.ts'

export type Tema = 'sistema' | 'claro' | 'escuro'
export type Modo = 'foco' | 'pausaCurta' | 'pausaLonga'
export type PosicaoDoAviso = 'topo' | 'canto'

export interface Relogio {
  modo: Modo
  rodando: boolean
  /** Correndo: a hora (ms) em que a sessão termina. */
  terminaEm: number
  /** Parado: quanto falta (ms). */
  restanteMs: number
  /** A duração inteira da sessão de agora. */
  duracaoMs: number
  /** Quantos focos terminaram (o "#n"). */
  concluidos: number
}

export interface Tarefa {
  id: string
  titulo: string
  nota: string
  /** Quantos pomodoros você acha que ela leva. */
  estimados: number
  /** Quantos já foram. */
  feitos: number
  concluida: boolean
}

export interface Tarefas {
  lista: Tarefa[]
  ativa: string | null
}

export interface Retrato {
  relogio: Relogio
  tarefas: Tarefas
}

export interface Preferencias {
  tema: Tema
  focoMin: number
  pausaCurtaMin: number
  pausaLongaMin: number
  intervaloPausaLonga: number
  iniciarPausaSozinha: boolean
  iniciarFocoSozinho: boolean
  concluirTarefaSozinha: boolean
  passarParaAProxima: boolean
  avisar: boolean
  posicaoDoAviso: PosicaoDoAviso
  /** Em quantos segundos o aviso some sozinho (o do canto sempre; o da ilha, quando a sessão já começou). */
  segundosDoAviso: number
  /** A pílula com o mm:ss na barra de tarefas, à esquerda da área de notificação. */
  contagemNaBarra: boolean
  /** Na pílula, o n/n da tarefa ativa antes do mm:ss ("1/2 45:33"). */
  tarefaNaBarra: boolean
  /** Consultar, a cada 6 h, se saiu uma versão nova no GitHub. */
  procurarVersao: boolean
  som: boolean
  toqueFimDoFoco: string
  toqueFimDaPausa: string
  iniciarComWindows: boolean
}

/** O que o aviso do fim de uma sessão mostra (src-tauri/src/aviso.rs). */
export interface DadosDoAviso {
  de: Modo
  para: Modo
  iniciou: boolean
  minutos: number
  tarefa: string | null
  feitos: number
  estimados: number
  concluidos: number
  /** Em quantos segundos o aviso some sozinho. */
  segundos: number
  teste: boolean
}

export type AcaoDoAviso = 'iniciar' | 'pausar' | 'pular' | 'abrir' | 'fechar'

/** Os toques sintetizados (src-tauri/src/toques.rs), com o nome que a tela mostra. */
export const TOQUES: { id: string; nome: string }[] = [
  { id: 'sino', nome: 'Sino' },
  { id: 'acorde', nome: 'Acorde' },
  { id: 'madeira', nome: 'Madeira' },
  { id: 'madeira-dupla', nome: 'Madeira, duas batidas' },
  { id: 'descendo', nome: 'Descendo' },
  { id: 'gota', nome: 'Gota' },
]

/** A página está dentro do app (e não num navegador comum)? */
export function dentroDoApp(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

const ouvir = <T,>(evento: string, f: (valor: T) => void): Promise<UnlistenFn> =>
  dentroDoApp() ? listen<T>(evento, (e) => f(e.payload)) : demo.ouvir(evento, f as (v: unknown) => void)

const chamar = <T,>(comando: string, args?: Record<string, unknown>): Promise<T> =>
  dentroDoApp() ? invoke<T>(comando, args) : (demo.chamar(comando, args) as Promise<T>)

export const api = {
  retrato: () => chamar<Retrato>('retrato'),
  aoMudarRetrato: (f: (r: Retrato) => void) => ouvir<Retrato>('retrato', f),
  /** As ações do relógio. */
  acao: (acao: 'alternar' | 'iniciar' | 'pausar' | 'pular' | 'zerar') => chamar<void>('acao', { acao }),
  trocarModo: (modo: Modo) => chamar<void>('acao', { acao: 'trocar', modo }),
  gravarTarefas: (tarefas: Tarefas) => chamar<void>('gravar_tarefas', { tarefas }),
  lerPreferencias: () => chamar<Preferencias>('ler_preferencias'),
  definirPreferencias: (preferencias: Preferencias) => chamar<Preferencias>('definir_preferencias', { preferencias }),
  aoMudarPreferencias: (f: (p: Preferencias) => void) => ouvir<Preferencias>('preferencias', f),
  janelaPronta: () => chamar<void>('janela_pronta'),
  avisoAtual: () => chamar<DadosDoAviso | null>('aviso_atual'),
  aoMudarAviso: (f: (d: DadosDoAviso) => void) => ouvir<DadosDoAviso>('aviso', f),
  acaoDoAviso: (acao: AcaoDoAviso) => chamar<void>('acao_do_aviso', { acao }),
  /** A janela do aviso do tamanho do cartão. */
  ajustarAviso: (largura: number, altura: number) => chamar<void>('ajustar_aviso', { largura, altura }),
  testarAviso: () => chamar<void>('testar_aviso'),
  ouvirToque: (toque: string) => chamar<void>('ouvir_toque', { toque }),
  abrirLink: (url: string) => chamar<void>('abrir_link', { url }),
}
