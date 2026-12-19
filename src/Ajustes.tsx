import { Play, X } from '@phosphor-icons/react'
import { useEffect, useState, type ReactNode } from 'react'
import { Credito } from './Credito.tsx'
import { api, TOQUES, type Preferencias, type Tema } from './lib/api.ts'

/** Os Ajustes: cada mudança vale na hora (e vai para o preferencias.json, pela casca). */
export function Ajustes(props: { preferencias: Preferencias; mudar: (p: Preferencias) => void; fechar: () => void }) {
  const p = props.preferencias
  const mudar = (parte: Partial<Preferencias>) => props.mudar({ ...p, ...parte })

  useEffect(() => {
    const esc = (e: KeyboardEvent) => e.key === 'Escape' && props.fechar()
    window.addEventListener('keydown', esc)
    return () => window.removeEventListener('keydown', esc)
  }, [props.fechar])

  return (
    <div className="fundo-modal" onMouseDown={(e) => e.target === e.currentTarget && props.fechar()}>
      <section className="ajustes" role="dialog" aria-label="Ajustes" aria-modal="true">
        <header className="ajustes-cabeca">
          <h2>Ajustes</h2>
          <button type="button" className="botao-claro botao-icone" aria-label="Fechar os Ajustes" onClick={props.fechar}>
            <X size={18} />
          </button>
        </header>

        <div className="ajustes-corpo">
          <Grupo titulo="Tempo (minutos)">
            <div className="tempos">
              <Minutos rotulo="Foco" valor={p.focoMin} mudar={(focoMin) => mudar({ focoMin })} />
              <Minutos rotulo="Pausa curta" valor={p.pausaCurtaMin} mudar={(pausaCurtaMin) => mudar({ pausaCurtaMin })} />
              <Minutos rotulo="Pausa longa" valor={p.pausaLongaMin} mudar={(pausaLongaMin) => mudar({ pausaLongaMin })} />
            </div>
            <Linha rotulo="Pausa longa a cada" dica="quantos focos">
              <Minutos valor={p.intervaloPausaLonga} maximo={20} mudar={(intervaloPausaLonga) => mudar({ intervaloPausaLonga })} />
            </Linha>
            <Linha rotulo="Começar a pausa sozinha" dica="Desligado, o aviso traz o “Iniciar pausa”">
              <Chave ligada={p.iniciarPausaSozinha} mudar={(iniciarPausaSozinha) => mudar({ iniciarPausaSozinha })} />
            </Linha>
            <Linha rotulo="Começar o foco sozinho" dica="Desligado, o aviso traz o “Iniciar foco”">
              <Chave ligada={p.iniciarFocoSozinho} mudar={(iniciarFocoSozinho) => mudar({ iniciarFocoSozinho })} />
            </Linha>
          </Grupo>

          <Grupo titulo="Tarefas">
            <Linha rotulo="Marcar a tarefa como feita" dica="Quando os pomodoros feitos chegam aos estimados">
              <Chave ligada={p.concluirTarefaSozinha} mudar={(concluirTarefaSozinha) => mudar({ concluirTarefaSozinha })} />
            </Linha>
            <Linha rotulo="Passar para a próxima" dica="A tarefa feita dá a vez à próxima por fazer">
              <Chave ligada={p.passarParaAProxima} mudar={(passarParaAProxima) => mudar({ passarParaAProxima })} />
            </Linha>
          </Grupo>

          <Grupo titulo="Aviso">
            <Linha rotulo="Avisar quando uma sessão acabar" dica="Sem roubar o foco da janela em que você está">
              <Chave ligada={p.avisar} mudar={(avisar) => mudar({ avisar })} />
            </Linha>
            <Linha rotulo="Onde">
              <Segmentos
                valor={p.posicaoDoAviso}
                opcoes={[
                  ['topo', 'Ilha no topo'],
                  ['canto', 'No canto'],
                ]}
                mudar={(posicaoDoAviso) => mudar({ posicaoDoAviso })}
              />
            </Linha>
            <Linha rotulo="Some sozinho em" dica="No canto, sempre; na ilha, quando a sessão já começou">
              <span className="com-unidade">
                <Minutos valor={p.segundosDoAviso} maximo={600} mudar={(segundosDoAviso) => mudar({ segundosDoAviso })} /> s
              </span>
            </Linha>
            <Linha rotulo="Ver como fica">
              <button type="button" className="botao-claro" onClick={() => void api.testarAviso()}>
                Testar
              </button>
            </Linha>
          </Grupo>

          <Grupo titulo="Som">
            <Linha rotulo="Tocar no fim de cada sessão">
              <Chave ligada={p.som} mudar={(som) => mudar({ som })} />
            </Linha>
            <Linha rotulo="Quando o foco acaba">
              <Toque valor={p.toqueFimDoFoco} mudar={(toqueFimDoFoco) => mudar({ toqueFimDoFoco })} />
            </Linha>
            <Linha rotulo="Quando a pausa acaba">
              <Toque valor={p.toqueFimDaPausa} mudar={(toqueFimDaPausa) => mudar({ toqueFimDaPausa })} />
            </Linha>
          </Grupo>

          <Grupo titulo="O app">
            <Linha rotulo="Tema">
              <Segmentos<Tema>
                valor={p.tema}
                opcoes={[
                  ['sistema', 'Do Windows'],
                  ['claro', 'Claro'],
                  ['escuro', 'Escuro'],
                ]}
                mudar={(tema) => mudar({ tema })}
              />
            </Linha>
            <Linha rotulo="A contagem na barra de tarefas" dica="O mm:ss ao lado da área de notificação">
              <Chave ligada={p.contagemNaBarra} mudar={(contagemNaBarra) => mudar({ contagemNaBarra })} />
            </Linha>
            {p.contagemNaBarra && (
              <Linha rotulo="Com os pomodoros da tarefa" dica="O n/n da tarefa ativa antes do mm:ss: 1/2 45:33">
                <Chave ligada={p.tarefaNaBarra} mudar={(tarefaNaBarra) => mudar({ tarefaNaBarra })} />
              </Linha>
            )}
            <Linha rotulo="Avisar quando sair uma versão nova" dica="Consulta o GitHub a cada 6 h, sem mandar nada seu">
              <Chave ligada={p.procurarVersao} mudar={(procurarVersao) => mudar({ procurarVersao })} />
            </Linha>
            <Linha rotulo="Abrir com o Windows" dica="Começa só na bandeja">
              <Chave ligada={p.iniciarComWindows} mudar={(iniciarComWindows) => mudar({ iniciarComWindows })} />
            </Linha>
          </Grupo>

          <Credito />
        </div>
      </section>
    </div>
  )
}

function Grupo({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section className="grupo">
      <h3>{titulo}</h3>
      {children}
    </section>
  )
}

function Linha({ rotulo, dica, children }: { rotulo: string; dica?: string; children: ReactNode }) {
  return (
    <div className="linha">
      <span className="linha-texto">
        <span>{rotulo}</span>
        {dica && <small>{dica}</small>}
      </span>
      {children}
    </div>
  )
}

function Chave({ ligada, mudar }: { ligada: boolean; mudar: (v: boolean) => void }) {
  return <button type="button" role="switch" aria-checked={ligada} className={`chave ${ligada ? 'is-ligada' : ''}`} onClick={() => mudar(!ligada)} />
}

function Segmentos<T extends string>({ valor, opcoes, mudar }: { valor: T; opcoes: [T, string][]; mudar: (v: T) => void }) {
  return (
    <span className="segmentos" role="radiogroup">
      {opcoes.map(([id, nome]) => (
        <button key={id} type="button" role="radio" aria-checked={valor === id} className={valor === id ? 'is-ativo' : ''} onClick={() => mudar(id)}>
          {nome}
        </button>
      ))}
    </span>
  )
}

/** Um número de minutos: vale ao sair do campo (ou no Enter), entre 1 e o máximo. */
function Minutos({ rotulo, valor, maximo = 600, mudar }: { rotulo?: string; valor: number; maximo?: number; mudar: (v: number) => void }) {
  const [texto, setTexto] = useState(String(valor))
  useEffect(() => setTexto(String(valor)), [valor])
  const confirmar = () => {
    const n = Math.max(1, Math.min(maximo, Math.round(Number(texto.replace(',', '.')) || valor)))
    setTexto(String(n))
    if (n !== valor) mudar(n)
  }
  const campo = (
    <input
      type="number"
      min={1}
      max={maximo}
      value={texto}
      onChange={(e) => setTexto(e.target.value)}
      onBlur={confirmar}
      onKeyDown={(e) => e.key === 'Enter' && confirmar()}
    />
  )
  return rotulo ? (
    <label className="minutos">
      <span>{rotulo}</span>
      {campo}
    </label>
  ) : (
    <span className="minutos">{campo}</span>
  )
}

function Toque({ valor, mudar }: { valor: string; mudar: (v: string) => void }) {
  return (
    <span className="toque">
      <select
        value={valor}
        onChange={(e) => {
          mudar(e.target.value)
          void api.ouvirToque(e.target.value)
        }}
      >
        {TOQUES.map((t) => (
          <option key={t.id} value={t.id}>
            {t.nome}
          </option>
        ))}
      </select>
      <button type="button" className="botao-claro botao-icone" aria-label="Ouvir" onClick={() => void api.ouvirToque(valor)}>
        <Play size={14} weight="fill" />
      </button>
    </span>
  )
}
