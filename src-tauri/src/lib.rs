//! A casca do vPomo: o relógio, as tarefas, a bandeja e o aviso. O relógio mora aqui, e não na tela: com a
//! janela fechada (destruída, para o WebView2 sair da memória), ele continua correndo, a bandeja mostra a
//! contagem e o aviso aparece no fim de cada sessão. Uma linha de execução confere o relógio a cada 200 ms.
//!
//! A tela manda as ações (começar, pausar, pular, trocar de modo) e as tarefas editadas, e recebe o
//! retrato (o evento "retrato") a cada mudança; a contagem segundo a segundo ela mesma calcula.

mod aviso;
#[cfg(windows)]
mod barra;
mod bandeja;
mod preferencias;
mod relogio;
mod tarefas;
mod toques;

use preferencias::Preferencias;
use relogio::{Fim, Modo, Relogio};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tarefas::Tarefas;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, Theme, WebviewWindow};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as _};

pub struct Estado {
    pasta: PathBuf,
    preferencias: Mutex<Preferencias>,
    relogio: Mutex<Relogio>,
    tarefas: Mutex<Tarefas>,
    menu: Mutex<Option<bandeja::ItensDoMenu>>,
    /// O aviso que está (ou deveria estar) na tela.
    aviso: Mutex<Option<aviso::DadosDoAviso>>,
}

impl Estado {
    fn arquivo(&self, nome: &str) -> PathBuf {
        self.pasta.join(nome)
    }
}

/// O que a tela recebe: o relógio e as tarefas.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Retrato {
    relogio: Relogio,
    tarefas: Tarefas,
}

/// As preferências como a tela vê: as do arquivo mais o "abrir com o Windows", que mora no registro.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct PreferenciasDaTela {
    #[serde(flatten)]
    preferencias: Preferencias,
    iniciar_com_windows: bool,
}

/// O que dá para fazer com o relógio (pela tela, pela bandeja ou pelo aviso).
pub enum Acao {
    Alternar,
    Iniciar,
    Pausar,
    /// Termina a sessão agora (um foco conta como feito) e vai para a próxima.
    Pular,
    /// Pula e já começa a próxima (o "Pular a pausa" do aviso).
    PularEIniciar,
    Trocar(Modo),
    /// Zera o "#n".
    Zerar,
}

fn agora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn retrato_de(estado: &Estado) -> Retrato {
    Retrato { relogio: estado.relogio.lock().unwrap().clone(), tarefas: estado.tarefas.lock().unwrap().clone() }
}

/// Depois de qualquer mudança: grava o relógio, manda o retrato para as janelas e atualiza a bandeja.
fn depois_de_mudar(app: &AppHandle) {
    let estado = app.state::<Estado>();
    let retrato = retrato_de(&estado);
    if let Err(erro) = preferencias::gravar(&estado.arquivo("relogio.json"), &retrato.relogio) {
        eprintln!("[vpomo] não deu para gravar o relógio: {erro}");
    }
    let _ = app.emit("retrato", &retrato);
    let p = estado.preferencias.lock().unwrap().clone();
    bandeja::atualizar(app, &retrato.relogio, &retrato.tarefas, &p, agora());
}

/// Um foco acabou: ele conta para a tarefa ativa.
fn contar(app: &AppHandle, fim: &Fim) {
    if fim.de != Modo::Foco {
        return;
    }
    let estado = app.state::<Estado>();
    let p = estado.preferencias.lock().unwrap().clone();
    let tarefas = {
        let mut t = estado.tarefas.lock().unwrap();
        if !t.contar_pomodoro(p.concluir_tarefa_sozinha, p.passar_para_a_proxima) {
            return;
        }
        t.clone()
    };
    if let Err(erro) = preferencias::gravar(&estado.arquivo("tarefas.json"), &tarefas) {
        eprintln!("[vpomo] não deu para gravar as tarefas: {erro}");
    }
}

pub fn executar(app: &AppHandle, acao: Acao) {
    let estado = app.state::<Estado>();
    let p = estado.preferencias.lock().unwrap().clone();
    let agora = agora();
    let mut fechar_aviso = true;
    let fim = {
        let mut r = estado.relogio.lock().unwrap();
        match acao {
            Acao::Alternar if r.rodando => {
                r.pausar(agora);
                None
            }
            Acao::Alternar | Acao::Iniciar => {
                r.iniciar(agora);
                None
            }
            Acao::Pausar => {
                r.pausar(agora);
                None
            }
            Acao::Pular => Some(r.terminar(&p, agora, false)),
            Acao::PularEIniciar => {
                let fim = r.terminar(&p, agora, false);
                r.iniciar(agora);
                Some(Fim { iniciou: true, ..fim })
            }
            Acao::Trocar(modo) => {
                r.trocar(modo, &p);
                None
            }
            Acao::Zerar => {
                r.concluidos = 0;
                fechar_aviso = false;
                None
            }
        }
    };
    if let Some(fim) = &fim {
        contar(app, fim);
    }
    // Você mexeu no relógio: o aviso que esperava a sua escolha já não serve.
    if fechar_aviso {
        aviso::fechar(app);
    }
    depois_de_mudar(app);
}

/// O tempo acabou: conta o foco, toca o som, mostra o aviso.
fn ao_terminar(app: &AppHandle, fim: Fim) {
    contar(app, &fim);
    let estado = app.state::<Estado>();
    let p = estado.preferencias.lock().unwrap().clone();
    if p.som && aviso::windows_aceita_avisos() {
        toques::tocar(if fim.de == Modo::Foco { &p.toque_fim_do_foco } else { &p.toque_fim_da_pausa });
    }
    if p.avisar {
        aviso::mostrar(app, dados_do_aviso(app, &fim, false));
    }
    depois_de_mudar(app);
}

fn dados_do_aviso(app: &AppHandle, fim: &Fim, teste: bool) -> aviso::DadosDoAviso {
    let estado = app.state::<Estado>();
    let p = estado.preferencias.lock().unwrap().clone();
    let (tarefa, feitos, estimados) = {
        let t = estado.tarefas.lock().unwrap();
        match t.tarefa_ativa() {
            Some(a) => (Some(a.titulo.clone()), a.feitos, a.estimados),
            None => (None, 0, 0),
        }
    };
    let concluidos = estado.relogio.lock().unwrap().concluidos;
    aviso::DadosDoAviso {
        de: fim.de,
        para: fim.para,
        iniciou: fim.iniciou,
        minutos: (relogio::duracao(&p, fim.para) / 60_000) as u32,
        tarefa,
        feitos,
        estimados,
        concluidos,
        segundos: p.segundos_do_aviso,
        teste,
    }
}

#[tauri::command]
fn retrato(estado: State<Estado>) -> Retrato {
    retrato_de(&estado)
}

/// As ações da tela: "alternar", "iniciar", "pausar", "pular", "trocar" (com o modo) e "zerar".
#[tauri::command]
async fn acao(app: AppHandle, acao: String, modo: Option<Modo>) -> Result<(), String> {
    let acao = match acao.as_str() {
        "alternar" => Acao::Alternar,
        "iniciar" => Acao::Iniciar,
        "pausar" => Acao::Pausar,
        "pular" => Acao::Pular,
        "zerar" => Acao::Zerar,
        "trocar" => Acao::Trocar(modo.ok_or("faltou o modo")?),
        outra => return Err(format!("ação desconhecida: {outra}")),
    };
    executar(&app, acao);
    Ok(())
}

/// As tarefas editadas na tela (a lista inteira e a ativa).
#[tauri::command]
fn gravar_tarefas(app: AppHandle, estado: State<Estado>, tarefas: Tarefas) -> Result<(), String> {
    preferencias::gravar(&estado.arquivo("tarefas.json"), &tarefas)?;
    *estado.tarefas.lock().unwrap() = tarefas;
    depois_de_mudar(&app);
    Ok(())
}

#[tauri::command]
fn ler_preferencias(app: AppHandle, estado: State<Estado>) -> PreferenciasDaTela {
    PreferenciasDaTela {
        preferencias: estado.preferencias.lock().unwrap().clone(),
        iniciar_com_windows: app.autolaunch().is_enabled().unwrap_or(false),
    }
}

#[tauri::command]
fn definir_preferencias(app: AppHandle, estado: State<Estado>, preferencias: PreferenciasDaTela) -> Result<PreferenciasDaTela, String> {
    let novas = preferencias.preferencias.limpar();
    preferencias::gravar(&estado.arquivo("preferencias.json"), &novas)?;
    let antes = std::mem::replace(&mut *estado.preferencias.lock().unwrap(), novas.clone());
    aplicar_tema(&app, &novas.tema);
    definir_inicio(&app, preferencias.iniciar_com_windows)?;
    estado.relogio.lock().unwrap().ajustar(&novas);
    if novas.posicao_do_aviso != antes.posicao_do_aviso {
        // Reabrir o aviso cria uma janela: num comando síncrono, isso trava o app no Windows.
        let app = app.clone();
        std::thread::spawn(move || aviso::reabrir(&app));
    }
    depois_de_mudar(&app);
    let tela = ler_preferencias(app.clone(), estado);
    let _ = app.emit("preferencias", &tela);
    Ok(tela)
}

/// O "Esconder da barra de tarefas" do menu da pílula: desliga a preferência (volta pelos Ajustes).
#[cfg(windows)]
fn esconder_da_barra(app: &AppHandle) {
    let estado = app.state::<Estado>();
    let p = {
        let mut p = estado.preferencias.lock().unwrap();
        p.contagem_na_barra = false;
        p.clone()
    };
    let _ = preferencias::gravar(&estado.arquivo("preferencias.json"), &p);
    depois_de_mudar(app);
    let tela = ler_preferencias(app.clone(), estado);
    let _ = app.emit("preferencias", &tela);
}

/// A tela já pintou: hora de mostrar a janela (escondida até aqui para não piscar em branco).
#[tauri::command]
fn janela_pronta(app: AppHandle, estado: State<Estado>) {
    aplicar_tema(&app, &estado.preferencias.lock().unwrap().tema);
    bandeja::mostrar(&app);
    depois_de_mudar(&app);
}

#[tauri::command]
fn aviso_atual(app: AppHandle) -> Option<aviso::DadosDoAviso> {
    aviso::atual(&app)
}

/// Os botões do aviso: "iniciar", "pausar", "pular" (pula e já começa a próxima), "abrir" (a janela
/// principal) e "fechar".
#[tauri::command]
async fn acao_do_aviso(app: AppHandle, acao: String) -> Result<(), String> {
    match acao.as_str() {
        "iniciar" => executar(&app, Acao::Iniciar),
        "pausar" => executar(&app, Acao::Pausar),
        "pular" => executar(&app, Acao::PularEIniciar),
        "abrir" => {
            aviso::fechar(&app);
            bandeja::mostrar(&app);
        }
        _ => aviso::fechar(&app),
    }
    Ok(())
}

#[tauri::command]
async fn ajustar_aviso(app: AppHandle, janela: WebviewWindow, largura: f64, altura: f64) -> Result<(), String> {
    aviso::ajustar(&app, &janela, largura, altura)
}

/// O "Testar" dos Ajustes: o aviso de fim de foco, como se a pausa esperasse você (só fecha).
#[tauri::command]
async fn testar_aviso(app: AppHandle) -> Result<(), String> {
    let fim = Fim { de: Modo::Foco, para: Modo::PausaCurta, iniciou: false, no_tempo: true };
    let p = app.state::<Estado>().preferencias.lock().unwrap().clone();
    if p.som {
        toques::tocar(&p.toque_fim_do_foco);
    }
    aviso::mostrar(&app, dados_do_aviso(&app, &fim, true));
    Ok(())
}

#[tauri::command]
fn ouvir_toque(toque: String) {
    toques::tocar(&toque);
}

/// Abre um endereço https no navegador padrão (a janela do app nunca sai dele).
#[tauri::command]
async fn abrir_link(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("só endereços https".into());
    }
    std::process::Command::new("explorer").arg(&url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn aplicar_tema(app: &AppHandle, tema: &str) {
    if let Some(j) = app.get_webview_window(bandeja::JANELA) {
        let _ = j.set_theme(match tema {
            "claro" => Some(Theme::Light),
            "escuro" => Some(Theme::Dark),
            _ => None,
        });
    }
}

fn definir_inicio(app: &AppHandle, ligar: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    if auto.is_enabled().unwrap_or(false) != ligar {
        if ligar { auto.enable() } else { auto.disable() }.map_err(|e| e.to_string())?;
    }
    let item = app.state::<Estado>().menu.lock().unwrap().as_ref().map(|i| i.iniciar.clone());
    if let Some(item) = item {
        let _ = item.set_checked(ligar);
    }
    Ok(())
}

/// Pelo menu da bandeja.
pub(crate) fn alternar_inicio(app: &AppHandle) {
    let ligado = app.autolaunch().is_enabled().unwrap_or(false);
    let _ = definir_inicio(app, !ligado);
    let _ = app.emit("preferencias", ler_preferencias(app.clone(), app.state::<Estado>()));
}

/// A linha que vigia o relógio: o fim de cada sessão, a contagem na bandeja e o aviso que esperava o
/// Windows deixar.
fn vigiar(app: AppHandle) {
    let mut volta: u32 = 0;
    loop {
        let agora = agora();
        let fim = {
            let estado = app.state::<Estado>();
            let p = estado.preferencias.lock().unwrap().clone();
            let mut r = estado.relogio.lock().unwrap();
            r.acabou(agora).then(|| r.terminar(&p, agora, true))
        };
        match fim {
            Some(fim) => ao_terminar(&app, fim),
            None => {
                let estado = app.state::<Estado>();
                let retrato = retrato_de(&estado);
                let p = estado.preferencias.lock().unwrap().clone();
                bandeja::atualizar(&app, &retrato.relogio, &retrato.tarefas, &p, agora);
            }
        }
        volta = volta.wrapping_add(1);
        if volta % 5 == 0 {
            aviso::rever(&app);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Abrir de novo só traz a janela que já existe.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| bandeja::mostrar(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--na-bandeja"])))
        .manage(bandeja::Aplicado::default())
        .setup(|app| {
            let pasta = app.path().app_config_dir()?;
            let p = preferencias::ler::<Preferencias>(&pasta.join("preferencias.json")).limpar();
            let relogio = preferencias::ler::<Option<Relogio>>(&pasta.join("relogio.json"))
                .map(|r| r.ao_abrir(agora()))
                .unwrap_or_else(|| Relogio::novo(&p));
            let tarefas: Tarefas = preferencias::ler(&pasta.join("tarefas.json"));
            app.manage(Estado {
                pasta,
                preferencias: Mutex::new(p),
                relogio: Mutex::new(relogio),
                tarefas: Mutex::new(tarefas),
                menu: Mutex::new(None),
                aviso: Mutex::new(None),
            });

            let iniciar = app.autolaunch().is_enabled().unwrap_or(false);
            let itens = bandeja::criar_bandeja(app.handle(), iniciar)?;
            *app.state::<Estado>().menu.lock().unwrap() = Some(itens);

            // Aberto pelo "abrir com o Windows" (--na-bandeja), o app nem cria a janela: fica só na
            // bandeja, sem o WebView na memória, até você chamar.
            let args: Vec<String> = std::env::args().collect();
            if !bandeja::comecar_na_bandeja(&args) {
                bandeja::criar(app.handle())?;
            }

            #[cfg(windows)]
            {
                let app = app.handle().clone();
                barra::iniciar(move |comando| match comando {
                    barra::Comando::Alternar => executar(&app, Acao::Alternar),
                    barra::Comando::Pular => executar(&app, Acao::Pular),
                    barra::Comando::Mostrar => bandeja::mostrar(&app),
                    barra::Comando::Esconder => esconder_da_barra(&app),
                    // O exit só pede ao laço de eventos para encerrar: pode vir desta linha à parte.
                    barra::Comando::Sair => app.exit(0),
                });
            }

            let handle = app.handle().clone();
            std::thread::Builder::new().name("vigia".into()).spawn(move || vigiar(handle))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            retrato,
            acao,
            gravar_tarefas,
            ler_preferencias,
            definir_preferencias,
            janela_pronta,
            aviso_atual,
            acao_do_aviso,
            ajustar_aviso,
            testar_aviso,
            ouvir_toque,
            abrir_link
        ])
        .build(tauri::generate_context!())
        .expect("erro ao iniciar o vPomo")
        .run(|_app, evento| {
            // Fechar a janela não encerra o app (ele segue na bandeja); só o Sair, no menu da bandeja ou no da pílula, encerra.
            if let RunEvent::ExitRequested { api, code: None, .. } = evento {
                api.prevent_exit();
            }
        });
}
