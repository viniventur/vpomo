import { CaretDown, CaretUp, CheckCircle, DotsThreeVertical, PlusCircle, Trash } from '@phosphor-icons/react'
import { useEffect, useRef, useState, type PointerEvent as EventoDoPonteiro } from 'react'
import { api, type Tarefa, type Tarefas } from './lib/api.ts'
import { deslocamento, destino, moverPara } from './lib/lista.ts'

/** O arraste em curso: o item, de onde saiu, para onde vai e quanto o ponteiro andou. */
type Arraste = { id: string; de: number; para: number; dy: number }
/** O que se mede ao apertar: as caixas dos itens (para saber onde cada um tem o meio) e o y do ponteiro. */
type Pegada = { id: string; de: number; y: number; caixas: DOMRect[] }

/** As tarefas, como no pomofocus: a ativa ganha o pomodoro; cada uma mostra os feitos e os estimados (n/n). */
export function ListaDeTarefas({ tarefas }: { tarefas: Tarefas }) {
  const [editando, setEditando] = useState<string | 'nova' | null>(null)
  const [menu, setMenu] = useState(false)
  // A ordem nova logo ao soltar, até o retrato do app chegar com ela (sem isso a lista piscaria na ordem velha).
  const [local, setLocal] = useState<Tarefa[] | null>(null)
  useEffect(() => setLocal(null), [tarefas])
  const lista = local ?? tarefas.lista

  const gravar = (t: Tarefas) => void api.gravarTarefas(t).catch(() => undefined)
  const mudarLista = (nova: Tarefa[], ativa = tarefas.ativa) => {
    // A ativa que sumiu (excluída) dá a vez à primeira por fazer.
    const existe = nova.some((t) => t.id === ativa)
    gravar({ lista: nova, ativa: existe ? ativa : (nova.find((t) => !t.concluida)?.id ?? null) })
  }

  const salvar = (tarefa: Tarefa) => {
    const nova = !lista.some((t) => t.id === tarefa.id)
    mudarLista(nova ? [...lista, tarefa] : lista.map((t) => (t.id === tarefa.id ? tarefa : t)), nova && !tarefas.ativa ? tarefa.id : tarefas.ativa)
    setEditando(null)
  }

  // Arrastar para ordenar, com o ponteiro (o arrastar do HTML o Tauri intercepta na janela, no Windows).
  // O item só sai do lugar depois de 5 px, para o clique (que faz dela a ativa) continuar valendo.
  const caixaDaLista = useRef<HTMLUListElement>(null)
  const pegada = useRef<Pegada | null>(null)
  const arrastou = useRef(false)
  const [arraste, setArraste] = useState<Arraste | null>(null)
  const apertar = (e: EventoDoPonteiro<HTMLLIElement>, id: string, de: number) => {
    if (e.button !== 0 || (e.target as HTMLElement).closest('button')) return
    const caixas = [...(caixaDaLista.current?.children ?? [])].map((el) => el.getBoundingClientRect())
    pegada.current = { id, de, y: e.clientY, caixas }
    e.currentTarget.setPointerCapture(e.pointerId)
  }
  const arrastar = (e: EventoDoPonteiro<HTMLLIElement>) => {
    const p = pegada.current
    if (!p) return
    const dy0 = e.clientY - p.y
    if (!arraste && Math.abs(dy0) < 5) return
    const eu = p.caixas[p.de] as DOMRect
    const primeira = p.caixas[0] as DOMRect
    const ultima = p.caixas[p.caixas.length - 1] as DOMRect
    // O desenho não sai da lista (no máximo até a primeira e a última vaga), mas o destino segue o ponteiro:
    // preso, o meio do item nunca passaria do meio do último, e ele não chegaria ao fim da lista.
    const dy = Math.max(primeira.top - eu.top, Math.min(ultima.bottom - eu.bottom, dy0))
    setArraste({ id: p.id, de: p.de, para: destino(p.caixas, p.de, eu.top + eu.height / 2 + dy0), dy })
  }
  const soltar = () => {
    if (arraste) {
      arrastou.current = true
      setTimeout(() => (arrastou.current = false), 0)
      if (arraste.para !== arraste.de) {
        const nova = moverPara(lista, arraste.de, arraste.para)
        setLocal(nova)
        mudarLista(nova)
      }
    }
    pegada.current = null
    setArraste(null)
  }
  const vaga = (() => {
    const c = pegada.current?.caixas
    if (!c || !arraste) return 0
    const eu = c[arraste.de] as DOMRect
    const vao = c.length > 1 ? (c[1] as DOMRect).top - (c[0] as DOMRect).bottom : 8
    return eu.height + vao
  })()

  return (
    <section className="tarefas" aria-label="As tarefas">
      <header className="tarefas-cabeca">
        <h2>Tarefas</h2>
        <div className="menu-ancora">
          <button type="button" className="botao-claro botao-icone" aria-label="Mais opções das tarefas" onClick={() => setMenu((m) => !m)}>
            <DotsThreeVertical size={18} />
          </button>
          {menu && (
            <MenuDasTarefas
              fechar={() => setMenu(false)}
              limparFeitas={() => mudarLista(lista.filter((t) => !t.concluida))}
              zerarPomodoros={() => mudarLista(lista.map((t) => ({ ...t, feitos: 0 })))}
              limparTodas={() => mudarLista([])}
            />
          )}
        </div>
      </header>

      <ul className="tarefas-lista" ref={caixaDaLista}>
        {lista.map((t, i) =>
          editando === t.id ? (
            <li key={t.id}>
              <Formulario tarefa={t} salvar={salvar} cancelar={() => setEditando(null)} excluir={() => (mudarLista(lista.filter((x) => x.id !== t.id)), setEditando(null))} />
            </li>
          ) : (
            <li
              key={t.id}
              tabIndex={0}
              title="Clique para trabalhar nela; arraste para mudar a ordem (ou Alt+↑/↓)"
              className={`tarefa ${t.id === tarefas.ativa ? 'is-ativa' : ''} ${t.concluida ? 'is-concluida' : ''} ${arraste?.id === t.id ? 'is-arrastando' : ''}`}
              style={
                arraste
                  ? { transform: `translateY(${arraste.id === t.id ? arraste.dy : deslocamento(i, arraste.de, arraste.para, vaga)}px)`, transition: arraste.id === t.id ? 'none' : 'transform 150ms ease' }
                  : undefined
              }
              onPointerDown={(e) => apertar(e, t.id, i)}
              onPointerMove={arrastar}
              onPointerUp={soltar}
              onPointerCancel={soltar}
              onClick={() => !arrastou.current && gravar({ ...tarefas, lista, ativa: t.id })}
              onKeyDown={(e) => {
                if (e.target !== e.currentTarget) return
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault()
                  gravar({ ...tarefas, lista, ativa: t.id })
                } else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
                  e.preventDefault()
                  const j = e.key === 'ArrowUp' ? i - 1 : i + 1
                  if (j < 0 || j >= lista.length) return
                  const nova = moverPara(lista, i, j)
                  setLocal(nova)
                  mudarLista(nova)
                }
              }}
            >
              <button
                type="button"
                className="tarefa-check"
                aria-label={t.concluida ? 'Marcar como por fazer' : 'Marcar como feita'}
                aria-pressed={t.concluida}
                onClick={(e) => {
                  e.stopPropagation()
                  mudarLista(lista.map((x) => (x.id === t.id ? { ...x, concluida: !x.concluida } : x)))
                }}
              >
                <CheckCircle size={24} weight={t.concluida ? 'fill' : 'bold'} />
              </button>
              <span className="tarefa-texto">
                <span className="tarefa-titulo">{t.titulo}</span>
                {t.nota && <span className="tarefa-nota">{t.nota}</span>}
              </span>
              <span className="tarefa-conta" title={`${t.feitos} feitos de ${t.estimados} estimados`}>
                <strong>{t.feitos}</strong>/{t.estimados}
              </span>
              <button
                type="button"
                className="tarefa-editar"
                aria-label="Editar a tarefa"
                onClick={(e) => {
                  e.stopPropagation()
                  setEditando(t.id)
                }}
              >
                <DotsThreeVertical size={18} weight="bold" />
              </button>
            </li>
          ),
        )}
      </ul>

      {editando === 'nova' ? (
        <Formulario
          tarefa={{ id: novoId(), titulo: '', nota: '', estimados: 1, feitos: 0, concluida: false }}
          salvar={salvar}
          cancelar={() => setEditando(null)}
        />
      ) : (
        <button type="button" className="tarefa-nova" onClick={() => setEditando('nova')}>
          <PlusCircle size={20} weight="fill" /> Adicionar tarefa
        </button>
      )}
    </section>
  )
}

function novoId(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto ? crypto.randomUUID() : `${Date.now()}-${Math.random()}`
}

function MenuDasTarefas(props: { fechar: () => void; limparFeitas: () => void; zerarPomodoros: () => void; limparTodas: () => void }) {
  const [confirmar, setConfirmar] = useState(false)
  const caixa = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const fora = (e: MouseEvent) => {
      if (!caixa.current?.contains(e.target as Node)) props.fechar()
    }
    const esc = (e: KeyboardEvent) => e.key === 'Escape' && props.fechar()
    document.addEventListener('mousedown', fora)
    document.addEventListener('keydown', esc)
    return () => {
      document.removeEventListener('mousedown', fora)
      document.removeEventListener('keydown', esc)
    }
  }, [props.fechar])
  const fazer = (f: () => void) => () => {
    f()
    props.fechar()
  }
  return (
    <div className="menu" role="menu" ref={caixa}>
      <button type="button" role="menuitem" onClick={fazer(props.limparFeitas)}>
        Tirar as feitas
      </button>
      <button type="button" role="menuitem" onClick={fazer(props.zerarPomodoros)}>
        Zerar os pomodoros feitos
      </button>
      {confirmar ? (
        <button type="button" role="menuitem" className="is-perigo" onClick={fazer(props.limparTodas)}>
          Tirar todas? Clique de novo
        </button>
      ) : (
        <button type="button" role="menuitem" onClick={() => setConfirmar(true)}>
          Tirar todas as tarefas
        </button>
      )}
    </div>
  )
}

function Formulario(props: { tarefa: Tarefa; salvar: (t: Tarefa) => void; cancelar: () => void; excluir?: () => void }) {
  const [t, setT] = useState(props.tarefa)
  const [comNota, setComNota] = useState(props.tarefa.nota !== '')
  const titulo = t.titulo.trim()
  const salvar = () => titulo && props.salvar({ ...t, titulo, nota: t.nota.trim() })
  const numero = (valor: string) => Math.max(0, Math.min(99, Math.round(Number(valor) || 0)))
  const editando = props.excluir !== undefined
  return (
    <form
      className="formulario"
      onSubmit={(e) => {
        e.preventDefault()
        salvar()
      }}
      onKeyDown={(e) => e.key === 'Escape' && props.cancelar()}
    >
      <div className="formulario-corpo">
        <input
          className="formulario-titulo"
          autoFocus
          placeholder="No que você vai trabalhar?"
          value={t.titulo}
          maxLength={200}
          onChange={(e) => setT({ ...t, titulo: e.target.value })}
        />
        <div className="formulario-pomos">
          <span className="formulario-rotulo">{editando ? 'Pomodoros feitos / estimados' : 'Pomodoros estimados'}</span>
          <div className="formulario-numeros">
            {editando && (
              <>
                {/* Os feitos têm as setinhas dentro do campo, como no pomofocus; as de fora são da estimativa. */}
                <span className="com-setas">
                  <input
                    className="is-feitos"
                    type="number"
                    min={0}
                    max={99}
                    aria-label="Pomodoros feitos"
                    value={t.feitos}
                    onChange={(e) => setT({ ...t, feitos: numero(e.target.value) })}
                  />
                  <span className="setas">
                    <button type="button" tabIndex={-1} aria-label="Mais um feito" onClick={() => setT({ ...t, feitos: Math.min(99, t.feitos + 1) })}>
                      <CaretUp size={12} weight="fill" />
                    </button>
                    <button type="button" tabIndex={-1} aria-label="Menos um feito" onClick={() => setT({ ...t, feitos: Math.max(0, t.feitos - 1) })}>
                      <CaretDown size={12} weight="fill" />
                    </button>
                  </span>
                </span>
                <span className="formulario-barra">/</span>
              </>
            )}
            <input
              type="number"
              min={0}
              max={99}
              aria-label="Pomodoros estimados"
              value={t.estimados}
              onChange={(e) => setT({ ...t, estimados: numero(e.target.value) })}
            />
            <button type="button" className="passo" aria-label="Mais um pomodoro" onClick={() => setT({ ...t, estimados: Math.min(99, t.estimados + 1) })}>
              <CaretUp size={14} weight="fill" />
            </button>
            <button type="button" className="passo" aria-label="Menos um pomodoro" onClick={() => setT({ ...t, estimados: Math.max(0, t.estimados - 1) })}>
              <CaretDown size={14} weight="fill" />
            </button>
          </div>
        </div>
        {comNota ? (
          <textarea placeholder="Uma nota" rows={3} value={t.nota} maxLength={2000} onChange={(e) => setT({ ...t, nota: e.target.value })} />
        ) : (
          <button type="button" className="botao-link" onClick={() => setComNota(true)}>
            + Pôr uma nota
          </button>
        )}
      </div>
      <footer className="formulario-pe">
        {props.excluir && (
          <button type="button" className="formulario-lixo" aria-label="Excluir a tarefa" title="Excluir a tarefa" onClick={props.excluir}>
            <Trash size={20} />
          </button>
        )}
        <span className="espaco" />
        <button type="button" className="botao-texto" onClick={props.cancelar}>
          Cancelar
        </button>
        <button type="submit" className="botao-escuro" disabled={!titulo}>
          Salvar
        </button>
      </footer>
    </form>
  )
}
