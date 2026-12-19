import '@fontsource-variable/source-serif-4/wght.css'
import './styles/index.css'
import { IconContext } from '@phosphor-icons/react'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App.tsx'
import { Aviso } from './Aviso.tsx'
import { dentroDoApp, type DadosDoAviso, type PosicaoDoAviso } from './lib/api.ts'

const raiz = document.getElementById('raiz')
if (!raiz) throw new Error('Faltou o <div id="raiz"> no index.html')

// A mesma página serve a janela principal e o aviso: a casca põe a posição do aviso aqui
// (src-tauri/src/aviso.rs). Num navegador comum, "?aviso" mostra um de exemplo ("?aviso=pausa", o do fim
// da pausa; "?aviso=iniciou", o que já começou sozinho), e "&posicao=canto", no canto.
const busca = new URLSearchParams(location.search)
const janelaDoAviso: { posicao: PosicaoDoAviso } | undefined =
  (window as unknown as { __AVISO__?: { posicao: PosicaoDoAviso } }).__AVISO__ ??
  (!dentroDoApp() && busca.has('aviso') ? { posicao: busca.get('posicao') === 'canto' ? 'canto' : 'topo' } : undefined)

function exemplo(): DadosDoAviso {
  const pedido = busca.get('aviso')
  const base = { tarefa: 'Revisar o relatório do trimestre', feitos: 2, estimados: 3, concluidos: 2, segundos: 15, teste: false }
  if (pedido === 'pausa') return { ...base, de: 'pausaCurta', para: 'foco', iniciou: false, minutos: 25 }
  return { ...base, de: 'foco', para: 'pausaCurta', iniciou: pedido === 'iniciou', minutos: 5 }
}

if (janelaDoAviso) {
  document.documentElement.dataset.janela = 'aviso'
  // No aviso, nada de menu do navegador no botão direito.
  document.addEventListener('contextmenu', (e) => e.preventDefault())
  // A ilha do topo é sempre escura; no canto, o aviso segue o tema.
  if (janelaDoAviso.posicao === 'topo') document.documentElement.dataset.tema = 'escuro'
}

createRoot(raiz).render(
  <StrictMode>
    <IconContext.Provider value={{ weight: 'bold', size: 18 }}>
      {janelaDoAviso ? (
        <Aviso posicao={janelaDoAviso.posicao} exemplo={dentroDoApp() ? undefined : exemplo()} />
      ) : (
        <App />
      )}
    </IconContext.Provider>
  </StrictMode>,
)
