//! O relógio do pomodoro, sem Tauri: o modo (foco, pausa curta ou longa), se está correndo e quanto falta.
//! Quem chama passa a hora (ms desde 1970) e as preferências; assim tudo aqui se testa sem esperar.
//!
//! Correndo, o relógio guarda a hora em que termina (`termina_em`); parado, quanto falta (`restante_ms`).
//! A tela faz a conta do que falta a cada quadro, sem depender de um evento por segundo.

use serde::{Deserialize, Serialize};

use crate::preferencias::Preferencias;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Modo {
    #[default]
    Foco,
    PausaCurta,
    PausaLonga,
}

impl Modo {
    pub fn nome(self) -> &'static str {
        match self {
            Modo::Foco => "Foco",
            Modo::PausaCurta => "Pausa curta",
            Modo::PausaLonga => "Pausa longa",
        }
    }

    pub fn e_pausa(self) -> bool {
        self != Modo::Foco
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Relogio {
    pub modo: Modo,
    pub rodando: bool,
    /// Correndo: a hora em que a sessão termina.
    pub termina_em: i64,
    /// Parado: quanto falta.
    pub restante_ms: i64,
    /// A duração inteira da sessão de agora (para a barra de progresso).
    pub duracao_ms: i64,
    /// Quantos focos terminaram desde a última vez que você zerou: o "#n" da tela e a vez da pausa longa.
    pub concluidos: u32,
}

impl Default for Relogio {
    fn default() -> Self {
        Relogio::novo(&Preferencias::default())
    }
}

/// O que aconteceu quando uma sessão acabou (ou foi pulada).
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Fim {
    pub de: Modo,
    pub para: Modo,
    /// A próxima já começou sozinha (as preferências de começar sozinha).
    pub iniciou: bool,
    /// Terminou no tempo (e não pelo "Pular").
    pub no_tempo: bool,
}

pub fn duracao(p: &Preferencias, modo: Modo) -> i64 {
    let minutos = match modo {
        Modo::Foco => p.foco_min,
        Modo::PausaCurta => p.pausa_curta_min,
        Modo::PausaLonga => p.pausa_longa_min,
    };
    i64::from(minutos.clamp(1, 600)) * 60_000
}

impl Relogio {
    pub fn novo(p: &Preferencias) -> Relogio {
        let d = duracao(p, Modo::Foco);
        Relogio { modo: Modo::Foco, rodando: false, termina_em: 0, restante_ms: d, duracao_ms: d, concluidos: 0 }
    }

    /// Quanto falta agora (nunca menos que zero).
    pub fn restante(&self, agora: i64) -> i64 {
        if self.rodando { (self.termina_em - agora).max(0) } else { self.restante_ms.max(0) }
    }

    pub fn iniciar(&mut self, agora: i64) {
        if !self.rodando {
            self.termina_em = agora + self.restante_ms.max(0);
            self.rodando = true;
        }
    }

    pub fn pausar(&mut self, agora: i64) {
        if self.rodando {
            self.restante_ms = self.restante(agora);
            self.rodando = false;
        }
    }

    /// As abas de cima: muda de modo, parado e com o tempo inteiro.
    pub fn trocar(&mut self, modo: Modo, p: &Preferencias) {
        self.modo = modo;
        self.rodando = false;
        self.duracao_ms = duracao(p, modo);
        self.restante_ms = self.duracao_ms;
    }

    /// A sessão acabou (`no_tempo`) ou você pulou: um foco conta como feito, e vem a pausa (a longa a cada
    /// `intervalo` focos); depois de uma pausa, vem o foco. A próxima começa sozinha se as preferências pedirem.
    pub fn terminar(&mut self, p: &Preferencias, agora: i64, no_tempo: bool) -> Fim {
        let de = self.modo;
        let para = match de {
            Modo::Foco => {
                self.concluidos += 1;
                if self.concluidos % p.intervalo_pausa_longa.max(1) == 0 { Modo::PausaLonga } else { Modo::PausaCurta }
            }
            _ => Modo::Foco,
        };
        self.trocar(para, p);
        let iniciou = if para.e_pausa() { p.iniciar_pausa_sozinha } else { p.iniciar_foco_sozinho };
        if iniciou {
            self.iniciar(agora);
        }
        Fim { de, para, iniciou, no_tempo }
    }

    /// Acabou o tempo? (Só correndo.)
    pub fn acabou(&self, agora: i64) -> bool {
        self.rodando && agora >= self.termina_em
    }

    /// As durações mudaram nos Ajustes: uma sessão que nem começou passa a ter o tempo novo.
    pub fn ajustar(&mut self, p: &Preferencias) {
        let nova = duracao(p, self.modo);
        if !self.rodando && self.restante_ms == self.duracao_ms && nova != self.duracao_ms {
            self.duracao_ms = nova;
            self.restante_ms = nova;
        }
    }

    /// Ao abrir o app: o que estava correndo volta parado, com o que faltava; se o tempo passou com o app
    /// fechado, a sessão recomeça inteira (sem aviso atrasado).
    pub fn ao_abrir(mut self, agora: i64) -> Relogio {
        if self.rodando {
            let falta = self.termina_em - agora;
            self.rodando = false;
            self.restante_ms = if falta > 0 { falta } else { self.duracao_ms };
        }
        self.restante_ms = self.restante_ms.clamp(0, self.duracao_ms.max(60_000));
        if self.restante_ms == 0 {
            self.restante_ms = self.duracao_ms;
        }
        self
    }

}

/// Quando os pomodoros que faltam terminam (ms desde 1970), contando o que falta da sessão de agora e as
/// pausas entre eles, a longa na vez dela (a mesma conta da tela, src/lib/tempo.ts). Com um foco em curso,
/// ele é o primeiro dos que faltam; numa pausa, ela termina antes do próximo foco. Sem nenhum, None.
pub fn previsao(faltam: u32, r: &Relogio, p: &Preferencias, agora: i64) -> Option<i64> {
    if faltam == 0 {
        return None;
    }
    let intervalo = p.intervalo_pausa_longa.max(1);
    let em_foco = r.modo == Modo::Foco;
    let mut ms = r.restante(agora);
    let mut concluidos = r.concluidos;
    let mut focos = faltam;
    if em_foco {
        focos -= 1;
        concluidos += 1;
    }
    for i in 0..focos {
        if em_foco || i > 0 {
            ms += duracao(p, if concluidos % intervalo == 0 { Modo::PausaLonga } else { Modo::PausaCurta });
        }
        ms += duracao(p, Modo::Foco);
        concluidos += 1;
    }
    Some(agora + ms)
}

/// "45 min" ou "2,3 h".
pub fn duracao_curta(ms: i64) -> String {
    let min = (ms as f64 / 60_000.0).round() as i64;
    if min < 60 {
        return format!("{min} min");
    }
    let horas = format!("{:.1}", min as f64 / 60.0).replace('.', ",");
    format!("{} h", horas.trim_end_matches(",0"))
}

/// "04:59": o que falta, como a tela e a dica da bandeja mostram.
pub fn mm_ss(ms: i64) -> String {
    let s = (ms.max(0) + 999) / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn prefs() -> Preferencias {
        Preferencias { foco_min: 25, pausa_curta_min: 5, pausa_longa_min: 15, intervalo_pausa_longa: 4, ..Preferencias::default() }
    }

    #[test]
    fn corre_pausa_e_continua_de_onde_parou() {
        let p = prefs();
        let mut r = Relogio::novo(&p);
        assert_eq!(r.restante(0), 25 * 60_000);
        r.iniciar(1_000);
        assert_eq!(r.restante(61_000), 24 * 60_000);
        r.pausar(61_000);
        assert_eq!(r.restante(999_999), 24 * 60_000);
        r.iniciar(100_000);
        assert_eq!(r.termina_em, 100_000 + 24 * 60_000);
        assert!(!r.acabou(100_000 + 24 * 60_000 - 1));
        assert!(r.acabou(100_000 + 24 * 60_000));
    }

    #[test]
    fn a_pausa_longa_vem_a_cada_quatro_focos() {
        let p = prefs();
        let mut r = Relogio::novo(&p);
        let mut sequencia = Vec::new();
        for _ in 0..8 {
            let fim = r.terminar(&p, 0, true);
            sequencia.push(fim.para);
        }
        use Modo::*;
        assert_eq!(sequencia, vec![PausaCurta, Foco, PausaCurta, Foco, PausaCurta, Foco, PausaLonga, Foco]);
        assert_eq!(r.concluidos, 4);
    }

    #[test]
    fn so_comeca_sozinha_quando_as_preferencias_pedem() {
        let mut p = prefs();
        let mut r = Relogio::novo(&p);
        r.iniciar(0);
        let fim = r.terminar(&p, 1_500_000, true);
        assert!(!fim.iniciou && !r.rodando);
        assert_eq!(r.restante(9_999_999), 5 * 60_000);

        p.iniciar_foco_sozinho = true;
        let fim = r.terminar(&p, 2_000_000, true);
        assert_eq!(fim, Fim { de: Modo::PausaCurta, para: Modo::Foco, iniciou: true, no_tempo: true });
        assert!(r.rodando);
        assert_eq!(r.termina_em, 2_000_000 + 25 * 60_000);
    }

    #[test]
    fn trocar_de_aba_para_e_poe_o_tempo_inteiro() {
        let p = prefs();
        let mut r = Relogio::novo(&p);
        r.iniciar(0);
        r.trocar(Modo::PausaLonga, &p);
        assert!(!r.rodando);
        assert_eq!((r.modo, r.restante(1), r.duracao_ms), (Modo::PausaLonga, 15 * 60_000, 15 * 60_000));
    }

    #[test]
    fn mudar_a_duracao_so_mexe_na_sessao_que_nem_comecou() {
        let mut p = prefs();
        let mut r = Relogio::novo(&p);
        p.foco_min = 50;
        r.ajustar(&p);
        assert_eq!(r.restante(0), 50 * 60_000);
        r.iniciar(0);
        r.pausar(60_000);
        p.foco_min = 30;
        r.ajustar(&p);
        assert_eq!(r.restante(0), 49 * 60_000);
    }

    #[test]
    fn ao_abrir_o_que_corria_volta_parado() {
        let p = prefs();
        let mut r = Relogio::novo(&p);
        r.iniciar(0);
        let aberto = r.clone().ao_abrir(60_000);
        assert!(!aberto.rodando);
        assert_eq!(aberto.restante(0), 24 * 60_000);
        // O tempo passou com o app fechado: recomeça inteira.
        let tarde = r.ao_abrir(99 * 60_000);
        assert_eq!(tarde.restante(0), 25 * 60_000);
    }

    #[test]
    fn a_previsao_conta_as_pausas_e_a_longa_na_vez_dela() {
        let p = prefs();
        let min = 60_000;
        assert_eq!(previsao(0, &Relogio::novo(&p), &p, 0), None);
        // Três focos com duas pausas curtas entre eles.
        assert_eq!(previsao(3, &Relogio::novo(&p), &p, 1_000), Some(1_000 + 85 * min));
        // O quarto foco, com 10 min faltando: depois dele vem a longa.
        let mut r = Relogio { concluidos: 3, ..Relogio::novo(&p) };
        r.restante_ms = 10 * min;
        assert_eq!(previsao(2, &r, &p, 0), Some((10 + 15 + 25) * min));
        // Numa pausa, ela termina antes do próximo foco.
        let mut r = Relogio { concluidos: 1, ..Relogio::novo(&p) };
        r.trocar(Modo::PausaCurta, &p);
        assert_eq!(previsao(2, &r, &p, 0), Some((5 + 25 + 5 + 25) * min));
        assert_eq!((duracao_curta(45 * min), duracao_curta(138 * min), duracao_curta(120 * min)), ("45 min".into(), "2,3 h".into(), "2 h".into()));
    }

    #[test]
    fn o_mm_ss_arredonda_para_cima() {
        assert_eq!(mm_ss(4 * 60_000 + 59_001), "05:00");
        assert_eq!(mm_ss(299_000), "04:59");
    }
}
