import { getVersion } from '@tauri-apps/api/app'
import { useCallback, useEffect, useState } from 'react'
import { dentroDoApp } from './api.ts'
import { INTERVALO_MS, PAGINA_DAS_VERSOES, ULTIMA_VERSAO_API, lerRelease, maisNova, type VersaoPublicada } from './versao.ts'

/** A última consulta (quando e o que veio), guardada para não perguntar de novo a cada abertura. */
interface ConsultaDeVersao {
  em: number
  publicada: VersaoPublicada | null
}

const CHAVE_DA_CONSULTA = 'vpomo.versao'
const CHAVE_DA_DISPENSADA = 'vpomo.versao.dispensada'
/** De quanto em quanto tempo ver se a última consulta já venceu (com a janela aberta por dias). */
const REVER_MS = 15 * 60 * 1000

function lerGuardado<T>(chave: string): T | null {
  try {
    const texto = localStorage.getItem(chave)
    return texto ? (JSON.parse(texto) as T) : null
  } catch {
    return null
  }
}

function guardar(chave: string, valor: unknown) {
  try {
    localStorage.setItem(chave, JSON.stringify(valor))
  } catch {
    // sem armazenamento: consulta de novo na próxima vez
  }
}

/**
 * A versão nova do vPomo, se houver uma mais nova que a instalada e você não a tiver dispensado. Consulta a
 * última Release no GitHub no máximo a cada 6 h; sem rede, tenta de novo depois, quieta. Desligada nos
 * Ajustes, não consulta nada. Num navegador comum, "?versao-nova" mostra a pílula de exemplo.
 */
export function useNovaVersao(ligado: boolean): [VersaoPublicada | null, () => void] {
  const [exemplo] = useState(() => !dentroDoApp() && new URLSearchParams(location.search).has('versao-nova'))
  const [instalada, setInstalada] = useState<string | null>(() => (exemplo ? '0.1.0' : null))
  const [publicada, setPublicada] = useState<VersaoPublicada | null>(() =>
    exemplo ? { versao: '0.2.0', url: PAGINA_DAS_VERSOES } : (lerGuardado<ConsultaDeVersao>(CHAVE_DA_CONSULTA)?.publicada ?? null),
  )
  const [dispensada, setDispensada] = useState<string | null>(() => (exemplo ? null : lerGuardado<string>(CHAVE_DA_DISPENSADA)))

  useEffect(() => {
    if (dentroDoApp()) getVersion().then(setInstalada, () => undefined)
  }, [])

  useEffect(() => {
    if (!ligado || !dentroDoApp()) return
    let viva = true
    const consultar = async () => {
      const ultima = lerGuardado<ConsultaDeVersao>(CHAVE_DA_CONSULTA)
      if (ultima && Date.now() - ultima.em < INTERVALO_MS) return
      try {
        const resposta = await fetch(ULTIMA_VERSAO_API, { signal: AbortSignal.timeout(10_000) })
        if (!resposta.ok) return
        const consulta: ConsultaDeVersao = { em: Date.now(), publicada: lerRelease(await resposta.json()) }
        guardar(CHAVE_DA_CONSULTA, consulta)
        if (viva) setPublicada(consulta.publicada)
      } catch {
        // sem rede (ou o GitHub fora do ar): tenta de novo depois
      }
    }
    void consultar()
    const timer = setInterval(() => void consultar(), REVER_MS)
    return () => {
      viva = false
      clearInterval(timer)
    }
  }, [ligado])

  const dispensar = useCallback(() => {
    if (!publicada) return
    if (!exemplo) guardar(CHAVE_DA_DISPENSADA, publicada.versao)
    setDispensada(publicada.versao)
  }, [publicada, exemplo])

  const nova =
    ligado && publicada && instalada && maisNova(publicada.versao, instalada) && publicada.versao !== dispensada ? publicada : null
  return [nova, dispensar]
}
