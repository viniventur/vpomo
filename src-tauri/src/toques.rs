//! Os toques do fim de cada sessão, sintetizados na hora (sem arquivo de som), os mesmos do vAgents:
//! madeira, sino, gota, acorde. Tocam pelo PlaySoundW, direto da memória, sem esperar.

use std::sync::OnceLock;

/// Os toques, pelo nome que as preferências guardam (o primeiro vale para um nome que não se conhece).
pub const TOQUES: [&str; 6] = ["sino", "acorde", "madeira", "madeira-dupla", "descendo", "gota"];

/// Toca o toque pelo nome.
pub fn tocar(nome: &str) {
    tocar_da_memoria(sintetizado(nome));
}

fn sintetizado(toque: &str) -> &'static [u8] {
    static SONS: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    let sons = SONS.get_or_init(|| TOQUES.iter().map(|t| gerar_toque(t)).collect());
    &sons[TOQUES.iter().position(|t| *t == toque).unwrap_or(0)]
}

// O SND_MEMORY toca direto da memória, sem copiar: o som precisa viver até acabar (os sintetizados vivem
// para sempre). O SND_FILENAME lê o arquivo.
#[cfg(windows)]
fn tocar_da_memoria(wav: &'static [u8]) {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    unsafe {
        PlaySoundW(wav.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

#[cfg(not(windows))]
fn tocar_da_memoria(_wav: &'static [u8]) {}

const TAXA: u32 = 44_100;
/// O pico dos toques (o mesmo que a tela usa para o seu arquivo): alto o bastante para ouvir, longe de
/// saturar.
const PICO: f64 = 0.3;
/// O da madeira, mais alto: um som de 150 ms, no mesmo pico de um sino, soaria mais baixo que ele.
const PICO_CURTO: f64 = 0.45;

/// Um toque sintetizado, em WAV (PCM de 16 bits, mono, 44,1 kHz).
pub fn gerar_toque(toque: &str) -> Vec<u8> {
    let (amostras, pico) = match toque {
        // Toc-toc, como quem bate à porta: a segunda batida um pouco mais fraca.
        "madeira-dupla" => (madeira(&[(0.0, 820.0, 1.0), (0.13, 820.0, 0.8)], 0.32), PICO_CURTO),
        // O sino: lá e mi, subindo.
        "sino" => (sinos(&[(0.0, 880.0), (0.11, 1318.51)], 0.6), PICO),
        // Mi e lá, descendo: o contrário do sino.
        "descendo" => (sinos(&[(0.0, 1318.51), (0.11, 880.0)], 0.6), PICO),
        // Duas gotas, a segunda mais aguda e mais baixa.
        "gota" => (gotas(&[(0.0, 1.0, 1.0), (0.13, 1.25, 0.55)], 0.45), PICO),
        // Dó, mi e sol, um atrás do outro.
        "acorde" => (sinos(&[(0.0, 1046.5), (0.08, 1318.51), (0.16, 1567.98)], 0.8), PICO),
        // Uma batida só, num bloco de madeira.
        _ => (madeira(&[(0.0, 820.0, 1.0)], 0.2), PICO_CURTO),
    };
    wav(&normalizar(amostras, pico))
}

/// Batidas num bloco de madeira oco (o começo, o tom e a força de cada uma): três modos de vibração de
/// uma barra de madeira, que somem em dezenas de milissegundos (os agudos antes), e o estalo da baqueta,
/// um ruído que dura 1 ou 2 ms.
fn madeira(batidas: &[(f64, f64, f64)], duracao: f64) -> Vec<f64> {
    // De cada modo: a razão para o tom, o volume e a constante da queda (s).
    const MODOS: [(f64, f64, f64); 3] = [(1.0, 1.0, 0.035), (2.76, 0.4, 0.014), (5.40, 0.15, 0.006)];
    let mut amostras = vec![0f64; (TAXA as f64 * duracao) as usize];
    // Um ruído que se repete igual (xorshift): o toque soa sempre do mesmo jeito.
    let mut semente: u32 = 0x9E37_79B9;
    for &(inicio, tom, forca) in batidas {
        for (i, amostra) in amostras.iter_mut().enumerate() {
            let t = i as f64 / TAXA as f64 - inicio;
            if t < 0.0 {
                continue;
            }
            let corpo: f64 = MODOS
                .iter()
                .map(|&(razao, volume, queda)| volume * (-t / queda).exp() * (std::f64::consts::TAU * tom * razao * t).sin())
                .sum();
            semente ^= semente << 13;
            semente ^= semente >> 17;
            semente ^= semente << 5;
            let ruido = semente as f64 / u32::MAX as f64 * 2.0 - 1.0;
            let estalo = 0.35 * ruido * (-t / 0.0012).exp();
            // Meio milissegundo de subida, para o estalo não virar um clique seco.
            *amostra += forca * (t / 0.0005).min(1.0) * (corpo + estalo);
        }
    }
    amostras
}

/// Tons de sino (cada um com o começo e a frequência): ataque de 5 ms, sem estalo, e queda exponencial;
/// um pouco do segundo harmônico dá o timbre.
fn sinos(notas: &[(f64, f64)], duracao: f64) -> Vec<f64> {
    let mut amostras = vec![0f64; (TAXA as f64 * duracao) as usize];
    for &(inicio, frequencia) in notas {
        for (i, amostra) in amostras.iter_mut().enumerate() {
            let t = i as f64 / TAXA as f64 - inicio;
            if t < 0.0 {
                continue;
            }
            let envelope = (t / 0.005).min(1.0) * (-t * 8.0).exp();
            let fase = std::f64::consts::TAU * frequencia * t;
            *amostra += envelope * (fase.sin() + 0.16 * (2.0 * fase).sin());
        }
    }
    amostras
}

/// Gotas (o começo, quanto mais aguda e o volume): o tom sobe rápido, como o de uma gota caindo na água,
/// e some em menos de meio segundo.
fn gotas(gotas: &[(f64, f64, f64)], duracao: f64) -> Vec<f64> {
    let mut amostras = vec![0f64; (TAXA as f64 * duracao) as usize];
    for &(inicio, agudo, volume) in gotas {
        let mut fase = 0.0;
        for (i, amostra) in amostras.iter_mut().enumerate() {
            let t = i as f64 / TAXA as f64 - inicio;
            if t < 0.0 {
                continue;
            }
            let frequencia = agudo * (1500.0 - 1000.0 * (-t * 35.0).exp());
            fase += std::f64::consts::TAU * frequencia / TAXA as f64;
            let envelope = (t / 0.004).min(1.0) * (-t * 14.0).exp();
            *amostra += volume * envelope * fase.sin();
        }
    }
    amostras
}

fn normalizar(mut amostras: Vec<f64>, alvo: f64) -> Vec<f64> {
    let pico = amostras.iter().fold(0f64, |m, a| m.max(a.abs()));
    if pico > 0.0 {
        amostras.iter_mut().for_each(|a| *a *= alvo / pico);
    }
    amostras
}

fn wav(amostras: &[f64]) -> Vec<u8> {
    let dados: Vec<u8> = amostras
        .iter()
        .flat_map(|a| ((a.clamp(-1.0, 1.0) * i16::MAX as f64) as i16).to_le_bytes())
        .collect();

    let mut wav = Vec::with_capacity(44 + dados.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + dados.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // o tamanho do bloco fmt
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&TAXA.to_le_bytes());
    wav.extend_from_slice(&(TAXA * 2).to_le_bytes()); // bytes por segundo
    wav.extend_from_slice(&2u16.to_le_bytes()); // bytes por amostra
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits por amostra
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(dados.len() as u32).to_le_bytes());
    wav.extend_from_slice(&dados);
    wav
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_toques_sao_wavs_baixinhos_e_diferentes() {
        let toques: Vec<Vec<u8>> = TOQUES.iter().map(|t| gerar_toque(t)).collect();
        for (nome, wav) in TOQUES.iter().zip(&toques) {
            assert_eq!(&wav[0..4], b"RIFF", "{nome}");
            assert_eq!(&wav[8..16], b"WAVEfmt ", "{nome}");
            let tamanho = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + tamanho, "{nome}");
            let pico = wav[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap();
            assert!(pico > 3_000 && pico < 16_000, "{nome}: pico {pico}");
        }
        for i in 0..toques.len() {
            for j in i + 1..toques.len() {
                assert_ne!(toques[i], toques[j], "{} e {}", TOQUES[i], TOQUES[j]);
            }
        }
    }

    #[test]
    fn um_nome_que_nao_se_conhece_toca_o_sino() {
        assert_eq!(sintetizado("trombone"), sintetizado("sino"));
    }
}
