//! As tarefas, como a tela edita (src/lib/tarefas.ts) e guarda em tarefas.json. Aqui só o que a casca faz
//! sozinha, mesmo com a janela fechada: quando um foco termina, ele conta para a tarefa ativa, que pode se
//! marcar como feita e passar a vez para a próxima (as preferências pedem).

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Tarefa {
    pub id: String,
    pub titulo: String,
    pub nota: String,
    /// Quantos pomodoros você acha que ela leva.
    pub estimados: u32,
    /// Quantos já foram.
    pub feitos: u32,
    pub concluida: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Tarefas {
    pub lista: Vec<Tarefa>,
    /// A tarefa em que você está (a que ganha o pomodoro).
    pub ativa: Option<String>,
}

impl Tarefas {
    pub fn tarefa_ativa(&self) -> Option<&Tarefa> {
        let id = self.ativa.as_deref()?;
        self.lista.iter().find(|t| t.id == id)
    }

    /// Os pomodoros que faltam nas tarefas por fazer (o estimado menos o feito).
    pub fn faltam(&self) -> u32 {
        self.lista.iter().filter(|t| !t.concluida).map(|t| t.estimados.saturating_sub(t.feitos)).sum()
    }

    /// Um foco terminou: conta para a tarefa ativa. Com `concluir`, ela se marca feita ao chegar na
    /// estimativa; com `passar`, a próxima por fazer vira a ativa. Devolve se mudou alguma coisa.
    pub fn contar_pomodoro(&mut self, concluir: bool, passar: bool) -> bool {
        let Some(id) = self.ativa.clone() else {
            return false;
        };
        let Some(i) = self.lista.iter().position(|t| t.id == id) else {
            return false;
        };
        let tarefa = &mut self.lista[i];
        tarefa.feitos += 1;
        if concluir && !tarefa.concluida && tarefa.feitos >= tarefa.estimados.max(1) {
            tarefa.concluida = true;
            if passar {
                let n = self.lista.len();
                self.ativa = (1..n).map(|k| &self.lista[(i + k) % n]).find(|t| !t.concluida).map(|t| t.id.clone());
            }
        }
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tarefa(id: &str, estimados: u32, feitos: u32, concluida: bool) -> Tarefa {
        Tarefa { id: id.into(), titulo: id.into(), estimados, feitos, concluida, ..Tarefa::default() }
    }

    #[test]
    fn o_foco_conta_para_a_ativa() {
        let mut t = Tarefas { lista: vec![tarefa("a", 3, 0, false), tarefa("b", 1, 0, false)], ativa: Some("b".into()) };
        assert!(t.contar_pomodoro(false, false));
        assert_eq!(t.lista[1].feitos, 1);
        // Sem o concluir sozinha, ela segue aberta e ativa, mesmo passando da estimativa.
        t.contar_pomodoro(false, true);
        assert_eq!((t.lista[1].feitos, t.lista[1].concluida, t.ativa.as_deref()), (2, false, Some("b")));
    }

    #[test]
    fn sem_tarefa_ativa_nada_muda() {
        let mut t = Tarefas { lista: vec![tarefa("a", 3, 0, false)], ativa: None };
        assert!(!t.contar_pomodoro(true, true));
        t.ativa = Some("sumiu".into());
        assert!(!t.contar_pomodoro(true, true));
        assert_eq!(t.lista[0].feitos, 0);
    }

    #[test]
    fn conclui_e_passa_para_a_proxima_por_fazer() {
        let mut t = Tarefas {
            lista: vec![tarefa("a", 1, 0, false), tarefa("b", 2, 1, false), tarefa("c", 1, 1, true)],
            ativa: Some("b".into()),
        };
        t.contar_pomodoro(true, true);
        assert!(t.lista[1].concluida);
        // A "c" já está feita: a vez volta para a "a".
        assert_eq!(t.ativa.as_deref(), Some("a"));
        t.contar_pomodoro(true, true);
        assert!(t.lista[0].concluida);
        // Nenhuma por fazer: fica sem ativa.
        assert_eq!(t.ativa, None);
    }

    #[test]
    fn conclui_sem_passar_fica_na_mesma() {
        let mut t = Tarefas { lista: vec![tarefa("a", 1, 0, false), tarefa("b", 1, 0, false)], ativa: Some("a".into()) };
        t.contar_pomodoro(true, false);
        assert!(t.lista[0].concluida);
        assert_eq!(t.ativa.as_deref(), Some("a"));
    }
}
