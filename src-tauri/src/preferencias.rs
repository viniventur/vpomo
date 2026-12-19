//! O que o app guarda na pasta de configuração (%APPDATA%\br.com.viniciusventura.vpomo):
//! - preferencias.json: os tempos, o começar sozinha, o aviso, o som e o tema;
//! - tarefas.json: as tarefas e qual está ativa (tarefas.rs);
//! - relogio.json: o modo, o que falta e quantos focos você fez (relogio.rs).

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferencias {
    /// "sistema", "claro" ou "escuro".
    pub tema: String,
    /// Os minutos de cada sessão.
    pub foco_min: u32,
    pub pausa_curta_min: u32,
    pub pausa_longa_min: u32,
    /// A pausa longa vem a cada quantos focos.
    pub intervalo_pausa_longa: u32,
    /// Quando o foco acaba, a pausa já começa (senão, o aviso traz o "Iniciar pausa").
    pub iniciar_pausa_sozinha: bool,
    /// Quando a pausa acaba, o foco já começa (senão, o aviso traz o "Iniciar foco").
    pub iniciar_foco_sozinho: bool,
    /// O foco que chega na estimativa marca a tarefa como feita...
    pub concluir_tarefa_sozinha: bool,
    /// ... e a próxima por fazer vira a ativa.
    pub passar_para_a_proxima: bool,
    /// O aviso quando uma sessão acaba.
    pub avisar: bool,
    /// Onde: "topo" (a ilha, no meio do topo da tela) ou "canto" (embaixo, à direita).
    pub posicao_do_aviso: String,
    /// Em quantos segundos o aviso some sozinho: o do canto sempre; o da ilha, quando a sessão já começou
    /// (o da ilha que espera o seu Iniciar fica até você escolher).
    pub segundos_do_aviso: u32,
    /// A pílula com o mm:ss na barra de tarefas, à esquerda da área de notificação (barra.rs).
    pub contagem_na_barra: bool,
    /// Na pílula, o n/n da tarefa ativa antes do mm:ss ("1/2 45:33").
    pub tarefa_na_barra: bool,
    /// Consultar, a cada 6 h, a última Release no GitHub e avisar no topo da janela (src/lib/versao.ts).
    pub procurar_versao: bool,
    /// O toque no fim de cada sessão.
    pub som: bool,
    /// Qual toque quando o foco acaba e quando a pausa acaba (aviso::TOQUES).
    pub toque_fim_do_foco: String,
    pub toque_fim_da_pausa: String,
}

impl Default for Preferencias {
    fn default() -> Self {
        Self {
            tema: "sistema".into(),
            foco_min: 25,
            pausa_curta_min: 5,
            pausa_longa_min: 15,
            intervalo_pausa_longa: 4,
            iniciar_pausa_sozinha: false,
            iniciar_foco_sozinho: false,
            concluir_tarefa_sozinha: false,
            passar_para_a_proxima: true,
            avisar: true,
            posicao_do_aviso: "topo".into(),
            segundos_do_aviso: 15,
            contagem_na_barra: true,
            tarefa_na_barra: false,
            procurar_versao: true,
            som: true,
            // Dois toques diferentes: dá para saber qual sessão acabou sem olhar.
            toque_fim_do_foco: "sino".into(),
            toque_fim_da_pausa: "acorde".into(),
        }
    }
}

impl Preferencias {
    /// Os números dentro do que faz sentido (a tela já limita, mas o arquivo pode ter sido editado à mão).
    pub fn limpar(mut self) -> Self {
        self.foco_min = self.foco_min.clamp(1, 600);
        self.pausa_curta_min = self.pausa_curta_min.clamp(1, 600);
        self.pausa_longa_min = self.pausa_longa_min.clamp(1, 600);
        self.intervalo_pausa_longa = self.intervalo_pausa_longa.clamp(1, 20);
        self.segundos_do_aviso = self.segundos_do_aviso.clamp(3, 600);
        if self.posicao_do_aviso != "canto" {
            self.posicao_do_aviso = "topo".into();
        }
        self
    }
}

/// O arquivo como o tipo pede; sem arquivo (ou com um que não se lê), o padrão.
pub fn ler<T: DeserializeOwned + Default>(arquivo: &Path) -> T {
    fs::read_to_string(arquivo).ok().and_then(|texto| serde_json::from_str(&texto).ok()).unwrap_or_default()
}

/// Grava num .tmp e troca: um desligamento no meio não deixa o arquivo pela metade.
pub fn gravar(arquivo: &Path, valor: &impl Serialize) -> Result<(), String> {
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    if let Some(pasta) = arquivo.parent() {
        fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    }
    let mut tmp = arquivo.as_os_str().to_owned();
    tmp.push(".tmp");
    fs::write(&tmp, texto).map_err(|e| e.to_string())?;
    fs::rename(&tmp, arquivo).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_arquivo_vale_o_padrao_do_pomodoro() {
        let p: Preferencias = ler(Path::new("Z:/nao/existe.json"));
        assert_eq!((p.foco_min, p.pausa_curta_min, p.pausa_longa_min, p.intervalo_pausa_longa), (25, 5, 15, 4));
        assert!(!p.iniciar_pausa_sozinha && !p.iniciar_foco_sozinho);
        assert_eq!(p.posicao_do_aviso, "topo");
        assert_eq!(p.segundos_do_aviso, 15);
        assert!(p.contagem_na_barra && p.procurar_versao);
        assert!(!p.tarefa_na_barra, "o n/n na pílula começa desligado");
    }

    #[test]
    fn limpa_o_que_foi_editado_a_mao() {
        let p: Preferencias = serde_json::from_str(r#"{ "focoMin": 0, "intervaloPausaLonga": 99, "posicaoDoAviso": "meio" }"#).unwrap();
        let p = p.limpar();
        assert_eq!((p.foco_min, p.intervalo_pausa_longa, p.posicao_do_aviso.as_str()), (1, 20, "topo"));
        assert_eq!(p.pausa_curta_min, 5);
    }

    #[test]
    fn grava_e_le_de_volta() {
        let pasta = std::env::temp_dir().join(format!("vpomo-pref-{}", std::process::id()));
        let arquivo = pasta.join("preferencias.json");
        let p = Preferencias { foco_min: 50, posicao_do_aviso: "canto".into(), ..Preferencias::default() };
        gravar(&arquivo, &p).unwrap();
        assert_eq!(ler::<Preferencias>(&arquivo), p);
        let _ = fs::remove_dir_all(pasta);
    }
}
