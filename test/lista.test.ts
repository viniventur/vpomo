import { describe, expect, it } from 'vitest'
import { deslocamento, destino, moverPara } from '../src/lib/lista.ts'

describe('moverPara', () => {
  it('tira o item do lugar e põe no índice novo', () => {
    expect(moverPara(['a', 'b', 'c', 'd'], 0, 2)).toEqual(['b', 'c', 'a', 'd'])
    expect(moverPara(['a', 'b', 'c', 'd'], 3, 0)).toEqual(['d', 'a', 'b', 'c'])
    expect(moverPara(['a', 'b'], 1, 1)).toEqual(['a', 'b'])
  })
})

describe('destino', () => {
  // Três itens de 40 px com 8 de vão: os meios em 20, 68 e 116.
  const caixas = [0, 48, 96].map((top) => ({ top, height: 40 }))
  it('conta os outros que ficaram acima do meio do arrastado', () => {
    expect(destino(caixas, 0, 20)).toBe(0)
    expect(destino(caixas, 0, 70)).toBe(1)
    expect(destino(caixas, 0, 130)).toBe(2)
    expect(destino(caixas, 2, 10)).toBe(0)
  })
})

describe('deslocamento', () => {
  it('abre a vaga no caminho', () => {
    expect([0, 1, 2, 3].map((i) => deslocamento(i, 0, 2, 48))).toEqual([0, -48, -48, 0])
    expect([0, 1, 2, 3].map((i) => deslocamento(i, 3, 1, 48))).toEqual([0, 48, 48, 0])
  })
})
