import { DownloadSimple, GearSix, SkipForward, X } from '@phosphor-icons/react'
import { useEffect, useState } from 'react'
import { Ajustes } from './Ajustes.tsx'
import { api, dentroDoApp, type Modo, type Preferencias, type Retrato } from './lib/api.ts'
import { aplicarTema, resolverTema } from './lib/aparencia.ts'
import { useNovaVersao } from './lib/novaVersao.ts'
import { duracaoCurta, horaCurta, mmss, NOME_DO_MODO, previsao, restante, totais } from './lib/tempo.ts'
import { Marca } from './Marca.tsx'
import { ListaDeTarefas } from './Tarefas.tsx'

const MODOS: Modo[] = ['foco', 'pausaCurta', 'pausaLonga']

/** O relógio da tela anda sozinho: um quadro a cada 250 ms basta para o segundo virar na hora. A hora é
 *  sempre a do quadro (e não a do último tique guardado): no primeiro quadro depois do Iniciar, uma hora
 *  velha fazia a contagem pular. */
function useAgora(ativo: boolean): number {
  const [, setTique] = useState(0)
  useEffect(() => {
    if (!ativo) return
    const timer = setInterval(() => setTique((n) => n + 1), 250)
    return () => clearInterval(timer)
  }, [ativo])
  return Date.now()
}

export function App() {
  const [retrato, setRetrato] = useState<Retrato | null>(null)
  const [preferencias, setPreferencias] = useState<Preferencias | null>(null)
  const [ajustes, setAjustes] = useState(false)
  const [sistemaEscuro, setSistemaEscuro] = useState(() => matchMedia('(prefers-color-scheme: dark)').matches)
  const agora = useAgora(retrato?.relogio.rodando ?? false)
  const [versaoNova, dispensarVersao] = useNovaVersao(preferencias?.procurarVersao ?? false)

  useEffect(() => {
    let viva = true
    const paradas = [api.aoMudarRetrato((r) => viva && setRetrato(r)), api.aoMudarPreferencias((p) => viva && setPreferencias(p))]
    Promise.all([api.retrato(), api.lerPreferencias()]).then(
      ([r, p]) => {
        if (!viva) return
        setRetrato(r)
        setPreferencias(p)
        // A janela nasce escondida: aparece já pintada.
        requestAnimationFrame(() => void api.janelaPronta().catch(() => undefined))
      },
      () => undefined,
    )
    const consulta = matchMedia('(prefers-color-scheme: dark)')
    const mudou = () => setSistemaEscuro(consulta.matches)
    consulta.addEventListener('change', mudou)
    return () => {
      viva = false
      consulta.removeEventListener('change', mudou)
      paradas.forEach((p) => void p.then((f) => f()))
    }
  }, [])

  useEffect(() => {
    if (preferencias) aplicarTema(preferencias.tema, resolverTema(preferencias.tema, sistemaEscuro))
  }, [preferencias?.tema, sistemaEscuro])

  // Os links (o do crédito) abrem no navegador: a janela do app nunca sai dele.
  useEffect(() => {
    const clique = (e: MouseEvent) => {
      const link = (e.target as HTMLElement).closest('a[href^="https://"]') as HTMLAnchorElement | null
      if (!link || !dentroDoApp()) return
      e.preventDefault()
      void api.abrirLink(link.href)
    }
    document.addEventListener('click', clique)
    return () => document.removeEventListener('click', clique)
  }, [])

  // O espaço começa e pausa, como no pomofocus (fora dos campos de texto).
  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      const alvo = e.target as HTMLElement
      if (e.code !== 'Space' || ajustes || alvo.closest('input, textarea, select, button')) return
      e.preventDefault()
      void api.acao('alternar')
    }
    window.addEventListener('keydown', tecla)
    return () => window.removeEventListener('keydown', tecla)
  }, [ajustes])

  if (!retrato || !preferencias) return <div className="app" />

  const { relogio, tarefas } = retrato
  const falta = restante(relogio, agora)
  const comecou = relogio.rodando || falta < relogio.duracaoMs
  const progresso = relogio.duracaoMs > 0 ? 1 - falta / relogio.duracaoMs : 0
  const ativa = tarefas.lista.find((t) => t.id === tarefas.ativa)
  const soma = totais(tarefas.lista)
  const fim = previsao(soma.faltam, relogio, preferencias, agora)

  const trocar = (modo: Modo) => {
    if (modo === relogio.modo) return
    void api.trocarModo(modo)
  }

  // Fora do app, o título da aba também mostra a contagem (no app, quem põe é a casca).
  if (!dentroDoApp()) document.title = `${mmss(falta)} · ${NOME_DO_MODO[relogio.modo]} · vPomo`

  return (
    <div className="app" data-modo={relogio.modo}>
      <header className="topo">
        <span className="topo-marca">
          <Marca tamanho={26} />
          <span>vPomo</span>
        </span>
        <span className="topo-acoes">
          {versaoNova && (
            <span className="versao-nova">
              <a href={versaoNova.url} target="_blank" rel="noreferrer" title="Ver as novidades e baixar o instalador">
                <DownloadSimple size={14} weight="bold" />
                Versão {versaoNova.versao} disponível
              </a>
              <button type="button" aria-label={`Dispensar a versão ${versaoNova.versao}`} title="Dispensar esta versão" onClick={dispensarVersao}>
                <X size={12} weight="bold" />
              </button>
            </span>
          )}
          <button type="button" className="botao-claro" onClick={() => setAjustes(true)}>
            <GearSix size={16} /> Ajustes
          </button>
        </span>
      </header>
      <div className="progresso" aria-hidden>
        <span style={{ width: `${Math.min(100, progresso * 100)}%` }} />
      </div>

      <main className="miolo">
        <section className="cartao-relogio" aria-label="O relógio">
          <nav className="abas" aria-label="O modo">
            {MODOS.map((m) => (
              <button key={m} type="button" className={m === relogio.modo ? 'is-ativa' : ''} aria-pressed={m === relogio.modo} onClick={() => trocar(m)}>
                {NOME_DO_MODO[m]}
              </button>
            ))}
          </nav>
          <div className="tempo" role="timer" aria-live="off">
            {mmss(falta)}
          </div>
          <div className="controles">
            <button type="button" className="botao-principal" onClick={() => void api.acao('alternar')}>
              {relogio.rodando ? 'Pausar' : comecou ? 'Continuar' : 'Iniciar'}
            </button>
            {comecou && (
              <button
                type="button"
                className="botao-pular"
                title={relogio.modo === 'foco' ? 'Terminar o foco agora (ele conta como feito)' : 'Pular a pausa'}
                aria-label="Pular para a próxima"
                onClick={() => void api.acao('pular')}
              >
                <SkipForward size={26} weight="fill" />
              </button>
            )}
          </div>
        </section>

        <p className="vez">
          <button type="button" className="vez-numero" title="Zerar a contagem" onClick={() => void api.acao('zerar')}>
            #{relogio.concluidos + (relogio.modo === 'foco' ? 1 : 0)}
          </button>
          <span className="vez-texto">{ativa && !ativa.concluida ? ativa.titulo : relogio.modo === 'foco' ? 'Hora de focar!' : 'Hora de uma pausa!'}</span>
        </p>

        <ListaDeTarefas tarefas={tarefas} />

        {soma.estimados > 0 && (
          <footer className="resumo">
            <span>
              Pomos: <strong>{soma.feitos}</strong>/<strong>{soma.estimados}</strong>
            </span>
            <span>
              {fim ? (
                <>
                  Termina às <strong>{horaCurta(fim.termina)}</strong> ({duracaoCurta(fim.ms)})
                </>
              ) : (
                'Tudo feito'
              )}
            </span>
          </footer>
        )}
      </main>

      {ajustes && (
        <Ajustes
          preferencias={preferencias}
          mudar={(p) => {
            setPreferencias(p)
            void api.definirPreferencias(p).then(setPreferencias, () => undefined)
          }}
          fechar={() => setAjustes(false)}
        />
      )}
    </div>
  )
}
