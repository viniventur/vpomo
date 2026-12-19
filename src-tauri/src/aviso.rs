//! O aviso do fim de cada sessão, como a pergunta do vAgents: uma janela sem moldura, sempre por cima, fora
//! da barra de tarefas e que não rouba o foco, numa ilha escura no meio do topo da tela ou num cartão no
//! canto de baixo (as preferências escolhem). Quando a próxima sessão não começa sozinha, ele traz o
//! "Iniciar" e fica até você escolher; quando começa, mostra a contagem e some sozinho.
//!
//! Com o Windows em apresentação, num jogo ou vídeo em tela cheia, ou com a tela bloqueada, o aviso espera:
//! o que pede uma escolha sua abre quando o Windows deixar (a bandeja já mostra a sessão parada).

use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::relogio::Modo;
use crate::Estado;

pub const JANELA: &str = "aviso";
/// O tamanho de partida; a tela ajusta a janela ao cartão (ajustar).
const LARGURA: f64 = 476.0;
const ALTURA: f64 = 150.0;
/// A distância da borda da área útil, no canto.
const MARGEM: f64 = 8.0;

/// O que o aviso mostra.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DadosDoAviso {
    /// A sessão que acabou e a que vem.
    pub de: Modo,
    pub para: Modo,
    /// A que vem já começou sozinha.
    pub iniciou: bool,
    /// Os minutos da que vem.
    pub minutos: u32,
    /// A tarefa ativa, com os pomodoros feitos e os estimados.
    pub tarefa: Option<String>,
    pub feitos: u32,
    pub estimados: u32,
    /// Quantos focos você fez (o "#n").
    pub concluidos: u32,
    /// Em quantos segundos o aviso some sozinho (as preferências).
    pub segundos: u32,
    /// O "Testar" dos Ajustes.
    pub teste: bool,
}

/// "topo" (a ilha) ou "canto".
fn posicao(app: &AppHandle) -> String {
    let p = app.state::<Estado>().preferencias.lock().unwrap().posicao_do_aviso.clone();
    if p == "canto" { p } else { "topo".into() }
}

/// A área útil do monitor principal (sem a barra de tarefas), em pixels lógicos.
fn area_util(app: &AppHandle) -> Option<(f64, f64, f64, f64)> {
    let monitor = app.primary_monitor().ok()??;
    let escala = monitor.scale_factor();
    let area = monitor.work_area();
    let (x, y) = (area.position.x as f64 / escala, area.position.y as f64 / escala);
    Some((x, y, x + area.size.width as f64 / escala, y + area.size.height as f64 / escala))
}

/// Onde a janela fica (o canto de cima à esquerda, em pixels lógicos), para o tamanho dado.
fn lugar(app: &AppHandle, posicao: &str, largura: f64, altura: f64) -> Option<(f64, f64)> {
    let (esquerda, topo, direita, baixo) = area_util(app)?;
    Some(match posicao {
        "canto" => (direita - largura - MARGEM, baixo - MARGEM - altura),
        // A ilha encosta no topo: a folga da sombra, dentro da janela, já a afasta da borda.
        _ => (esquerda + (direita - esquerda - largura) / 2.0, topo),
    })
}

/// Mostra o aviso (ou troca o que está aberto por este).
pub fn mostrar(app: &AppHandle, dados: DadosDoAviso) {
    let forcar = dados.teste;
    *app.state::<Estado>().aviso.lock().unwrap() = Some(dados);
    sincronizar(app, forcar);
}

/// O aviso sai (o X, a escolha feita ou a sessão que você começou por outro lugar).
pub fn fechar(app: &AppHandle) {
    *app.state::<Estado>().aviso.lock().unwrap() = None;
    if let Some(janela) = app.get_webview_window(JANELA) {
        let _ = janela.close();
    }
}

/// O que está no aviso agora (a janela pede ao abrir).
pub fn atual(app: &AppHandle) -> Option<DadosDoAviso> {
    app.state::<Estado>().aviso.lock().unwrap().clone()
}

/// Abre, atualiza ou fecha a janela conforme o aviso guardado.
fn sincronizar(app: &AppHandle, forcar: bool) {
    let dados = atual(app);
    let janela = app.get_webview_window(JANELA);
    match (dados, janela) {
        (None, Some(janela)) => {
            let _ = janela.close();
        }
        (Some(dados), Some(_)) => {
            let _ = app.emit_to(JANELA, "aviso", &dados);
        }
        (Some(_), None) if forcar || windows_aceita_avisos() => {
            if let Err(erro) = abrir(app) {
                if app.get_webview_window(JANELA).is_none() {
                    eprintln!("[vpomo] não deu para abrir o aviso: {erro}");
                }
            }
        }
        _ => {}
    }
}

/// A cada segundo: o aviso que espera uma escolha sua e não abriu (o Windows pedia silêncio) tenta de novo;
/// o que só contava que a sessão começou não espera.
pub fn rever(app: &AppHandle) {
    let Some(dados) = atual(app) else {
        return;
    };
    if app.get_webview_window(JANELA).is_some() {
        return;
    }
    if dados.iniciou {
        *app.state::<Estado>().aviso.lock().unwrap() = None;
    } else {
        sincronizar(app, false);
    }
}

fn abrir(app: &AppHandle) -> tauri::Result<()> {
    let posicao = posicao(app);
    let Some((x, y)) = lugar(app, &posicao, LARGURA, ALTURA) else {
        return Ok(());
    };
    let dados = json!({ "posicao": posicao });
    WebviewWindowBuilder::new(app, JANELA, WebviewUrl::App("index.html".into()))
        .title("vPomo · aviso")
        .inner_size(LARGURA, ALTURA)
        .position(x, y)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(true)
        .initialization_script(format!("window.__AVISO__ = {dados};"))
        .build()?;
    Ok(())
}

/// A posição mudou nos Ajustes: o aviso aberto reabre no lugar novo.
pub fn reabrir(app: &AppHandle) {
    if let Some(janela) = app.get_webview_window(JANELA) {
        let _ = janela.destroy();
        sincronizar(app, true);
    }
}

/// A tela mediu o cartão: a janela fica do tamanho dele, no lugar certo.
pub fn ajustar(app: &AppHandle, janela: &tauri::WebviewWindow, largura: f64, altura: f64) -> Result<(), String> {
    let (largura, altura) = (largura.clamp(120.0, 900.0), altura.clamp(40.0, 600.0));
    let Some((x, y)) = lugar(app, &posicao(app), largura, altura) else {
        return Ok(());
    };
    // Crescendo no canto, sobe antes de crescer: assim não passa da borda de baixo nem por um quadro.
    janela.set_position(LogicalPosition::new(x, y)).map_err(|e| e.to_string())?;
    janela.set_size(LogicalSize::new(largura, altura)).map_err(|e| e.to_string())
}

/// O Windows aceita avisos agora? Não em apresentação, em tela cheia, com a tela bloqueada nem nas horas
/// de silêncio. Se a consulta falhar, avisa.
#[cfg(windows)]
pub fn windows_aceita_avisos() -> bool {
    use windows_sys::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_ACCEPTS_NOTIFICATIONS};
    let mut estado = 0;
    let resultado = unsafe { SHQueryUserNotificationState(&mut estado) };
    resultado != 0 || estado == QUNS_ACCEPTS_NOTIFICATIONS
}

#[cfg(not(windows))]
pub fn windows_aceita_avisos() -> bool {
    true
}
