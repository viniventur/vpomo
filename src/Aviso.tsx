import { Coffee, Pause, Play, SkipForward, Target, X } from '@phosphor-icons/react'
import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { api, dentroDoApp, type DadosDoAviso, type PosicaoDoAviso, type Retrato } from './lib/api.ts'
import { mmss, NOME_DO_MODO, restante } from './lib/tempo.ts'

/** A folga em volta do cartão, dentro da janela transparente: é onde a sombra cabe. */
const FOLGA: Record<PosicaoDoAviso, { lado: number; cima: number; baixo: number }> = {
  topo: { lado: 18, cima: 6, baixo: 30 },
  canto: { lado: 8, cima: 8, baixo: 8 },
}

/** Quanto dura a saída do cartão, antes de a janela fechar. */
const SAIDA_MS = 170

/** O aviso do fim de uma sessão, na ilha do topo ou no canto. Sem a próxima ter começado, traz o
 *  "Iniciar" e fica até você escolher; já começada, mostra a contagem e some sozinho. */
export function Aviso({ posicao, exemplo }: { posicao: PosicaoDoAviso; exemplo?: DadosDoAviso }) {
  const [dados, setDados] = useState<DadosDoAviso | null>(exemplo ?? null)
  const [retrato, setRetrato] = useState<Retrato | null>(null)
  const [saindo, setSaindo] = useState(false)
  const [parado, setParado] = useState(false)
  const [agora, setAgora] = useState(Date.now())
  const caixa = useRef<HTMLDivElement>(null)
  const restanteDoAviso = useRef((exemplo?.segundos ?? 15) * 1000)

  useEffect(() => {
    if (!dentroDoApp()) return
    let viva = true
    const paradas = [api.aoMudarAviso((d) => viva && (setDados(d), setSaindo(false))), api.aoMudarRetrato((r) => viva && setRetrato(r))]
    api.avisoAtual().then((d) => viva && d && setDados(d), () => undefined)
    api.retrato().then((r) => viva && setRetrato(r), () => undefined)
    return () => {
      viva = false
      paradas.forEach((p) => void p.then((f) => f()))
    }
  }, [])

  useEffect(() => {
    const timer = setInterval(() => setAgora(Date.now()), 250)
    return () => clearInterval(timer)
  }, [])

  const agir = (acao: 'iniciar' | 'pausar' | 'pular' | 'abrir' | 'fechar') => {
    if (!dentroDoApp()) return
    setSaindo(true)
    setTimeout(() => void api.acaoDoAviso(acao).catch(() => setSaindo(false)), SAIDA_MS)
  }

  // A janela fica do tamanho do cartão: o resto dela é transparente, mas pegaria o clique.
  useLayoutEffect(() => {
    const el = caixa.current
    if (!el || !dentroDoApp()) return
    const f = FOLGA[posicao]
    let ultimo = ''
    const medir = () => {
      const r = el.getBoundingClientRect()
      const tamanho = `${Math.ceil(r.width + 2 * f.lado)}x${Math.ceil(r.height + f.cima + f.baixo)}`
      if (tamanho === ultimo) return
      ultimo = tamanho
      void api.ajustarAviso(Math.ceil(r.width + 2 * f.lado), Math.ceil(r.height + f.cima + f.baixo)).catch(() => undefined)
    }
    medir()
    const observador = new ResizeObserver(medir)
    observador.observe(el)
    return () => observador.disconnect()
  }, [posicao, dados === null])

  // O aviso some sozinho no canto, e na ilha quando a sessão já começou (a ilha que espera o seu Iniciar
  // fica). O relógio dele só anda sem o mouse em cima; um aviso novo recomeça a conta.
  const some = dados !== null && (posicao === 'canto' || dados.iniciou)
  useEffect(() => {
    restanteDoAviso.current = (dados?.segundos ?? 15) * 1000
  }, [dados])
  useEffect(() => {
    if (!some || parado || saindo || !dentroDoApp()) return
    const inicio = Date.now()
    const timer = setTimeout(() => agir('fechar'), restanteDoAviso.current)
    return () => {
      clearTimeout(timer)
      restanteDoAviso.current = Math.max(1500, restanteDoAviso.current - (Date.now() - inicio))
    }
  }, [dados, some, parado, saindo])

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      if (e.key === 'Escape') agir('fechar')
      if (e.key === 'Enter' && dados && !dados.iniciou) agir('iniciar')
    }
    window.addEventListener('keydown', tecla)
    return () => window.removeEventListener('keydown', tecla)
  }, [dados])

  if (!dados) return null

  const pausa = dados.para !== 'foco'
  const titulo = dados.iniciou
    ? pausa
      ? `${NOME_DO_MODO[dados.para]} começou`
      : 'O foco começou'
    : dados.de === 'foco'
      ? 'Foco concluído'
      : 'A pausa acabou'
  const relogio = retrato?.relogio
  const contagem = dados.iniciou && relogio?.rodando && relogio.modo === dados.para ? mmss(restante(relogio, agora)) : null
  const linha = dados.iniciou
    ? `${contagem ?? `${dados.minutos} min`} de ${pausa ? NOME_DO_MODO[dados.para].toLowerCase() : 'foco'}`
    : pausa
      ? `Hora de uma ${NOME_DO_MODO[dados.para].toLowerCase()} · ${dados.minutos} min`
      : `Hora de focar · ${dados.minutos} min`
  const tarefa = dados.tarefa ? `${dados.tarefa} · ${dados.feitos}/${dados.estimados}` : `${dados.concluidos} ${dados.concluidos === 1 ? 'foco feito' : 'focos feitos'}`
  const f = FOLGA[posicao]

  return (
    <div
      ref={caixa}
      className={`aviso is-${posicao} ${saindo ? 'is-saindo' : ''}`}
      data-modo={dados.para}
      style={{ left: f.lado, top: f.cima }}
      onMouseEnter={() => setParado(true)}
      onMouseLeave={() => setParado(false)}
      role="alertdialog"
      aria-label={titulo}
    >
      <button type="button" className="aviso-corpo" onClick={() => agir('abrir')} title="Abrir o vPomo">
        <span className="aviso-selo" aria-hidden>
          {pausa ? <Coffee size={20} weight="fill" /> : <Target size={20} weight="fill" />}
        </span>
        <span className="aviso-texto">
          <strong className="aviso-titulo">
            {titulo}
            {dados.teste && <span className="aviso-teste"> · teste</span>}
          </strong>
          <span className="aviso-linha">{linha}</span>
          <span className="aviso-tarefa">{tarefa}</span>
        </span>
      </button>
      <span className="aviso-botoes">
        {dados.iniciou ? (
          <button type="button" className="aviso-botao" onClick={() => agir('pausar')}>
            <Pause size={14} weight="fill" /> Pausar
          </button>
        ) : (
          <button type="button" className="aviso-botao is-principal" onClick={() => agir(dados.teste ? 'fechar' : 'iniciar')}>
            <Play size={14} weight="fill" /> {pausa ? 'Iniciar a pausa' : 'Iniciar o foco'}
          </button>
        )}
        {pausa && (
          <button type="button" className="aviso-botao" onClick={() => agir(dados.teste ? 'fechar' : 'pular')} title="Pular a pausa e já começar o foco">
            <SkipForward size={14} weight="fill" /> Pular a pausa
          </button>
        )}
      </span>
      <button type="button" className="aviso-fechar" aria-label="Fechar o aviso" onClick={() => agir('fechar')}>
        <X size={14} weight="bold" />
      </button>
      {some && (
        <span
          key={`${dados.de}-${dados.para}-${dados.iniciou}-${dados.concluidos}`}
          className="aviso-tempo"
          aria-hidden
          style={{ animationDuration: `${dados.segundos}s`, animationPlayState: parado || saindo ? 'paused' : 'running' }}
        />
      )}
    </div>
  )
}
