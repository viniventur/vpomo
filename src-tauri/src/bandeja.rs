//! A bandeja e a janela principal. O ícone da bandeja é desenhado na hora, a cada segundo: um quadrado de
//! cantos redondos na cor do modo (o vermelho do foco, o verde-azulado da pausa curta, o azul da longa, os
//! do pomofocus) com o que falta em mm:ss, os minutos em cima e os segundos embaixo (um ícone de 16 px não
//! cabe "24:59" numa linha). Correndo, o quadrado é sólido e os números brancos; parado, o inverso: o
//! quadrado branco e os números na cor do modo. A dica diz o resto (o modo e a tarefa), e o título da janela também.
//!
//! Fechar a janela a destrói (o WebView2 sai da memória); o relógio segue aqui, na bandeja.

use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::preferencias::Preferencias;
use crate::relogio::{duracao_curta, mm_ss, previsao, Modo, Relogio};
use crate::tarefas::{Tarefa, Tarefas};

pub const JANELA: &str = "principal";
const BANDEJA: &str = "bandeja";

/// As cores de cada modo (as mesmas da tela, src/styles/index.css).
pub fn cor(modo: Modo) -> [u8; 3] {
    match modo {
        Modo::Foco => [0xba, 0x49, 0x49],
        Modo::PausaCurta => [0x38, 0x85, 0x8a],
        Modo::PausaLonga => [0x39, 0x70, 0x97],
    }
}

/// Traz a janela; se ela foi fechada (destruída), cria de novo. Ela nasce escondida e aparece quando a
/// tela avisa que pintou (o comando janela_pronta).
pub fn mostrar(app: &AppHandle) {
    if let Some(janela) = app.get_webview_window(JANELA) {
        let _ = janela.unminimize();
        let _ = janela.show();
        let _ = janela.set_focus();
        return;
    }
    if let Err(erro) = criar(app) {
        eprintln!("[vpomo] não deu para criar a janela: {erro}");
    }
}

/// A janela principal, com a configuração do tauri.conf.json.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let Some(config) = app.config().app.windows.iter().find(|w| w.label == JANELA).cloned() else {
        return Ok(());
    };
    tauri::WebviewWindowBuilder::from_config(app, &config)?
        // A janela nunca sai do app: um link externo abre no navegador (o comando abrir_link).
        .on_navigation(|url| matches!(url.host_str(), Some("localhost") | Some("tauri.localhost")) || url.scheme() == "tauri")
        .build()?;
    Ok(())
}

/// Aberto pelo "abrir com o Windows" (`--na-bandeja`), o app começa só na bandeja.
pub fn comecar_na_bandeja(args: &[String]) -> bool {
    args.iter().any(|a| a == "--na-bandeja")
}

/// Os itens do menu que mudam: o iniciar/pausar/continuar e o abrir com o Windows.
pub struct ItensDoMenu {
    pub alternar: MenuItem<Wry>,
    pub iniciar: CheckMenuItem<Wry>,
}

pub fn criar_bandeja(app: &AppHandle, iniciar_com_windows: bool) -> tauri::Result<ItensDoMenu> {
    let mostrar_item = MenuItem::with_id(app, "mostrar", "Mostrar o vPomo", true, None::<&str>)?;
    let alternar = MenuItem::with_id(app, "alternar", "Iniciar o foco", true, None::<&str>)?;
    let pular = MenuItem::with_id(app, "pular", "Pular para a próxima", true, None::<&str>)?;
    let iniciar = CheckMenuItem::with_id(app, "iniciar", "Abrir com o Windows", true, iniciar_com_windows, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
    let (s1, s2, s3) = (PredefinedMenuItem::separator(app)?, PredefinedMenuItem::separator(app)?, PredefinedMenuItem::separator(app)?);
    let menu = Menu::with_items(app, &[&mostrar_item, &s1, &alternar, &pular, &s2, &iniciar, &s3, &sair])?;

    TrayIconBuilder::with_id(BANDEJA)
        .icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?.to_owned())
        .tooltip("vPomo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evento| match evento.id.as_ref() {
            "mostrar" => mostrar(app),
            "alternar" => crate::executar(app, crate::Acao::Alternar),
            "pular" => crate::executar(app, crate::Acao::Pular),
            "iniciar" => crate::alternar_inicio(app),
            "sair" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|bandeja, evento| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = evento {
                mostrar(bandeja.app_handle());
            }
        })
        .build(app)?;

    Ok(ItensDoMenu { alternar, iniciar })
}

/// O que já está na bandeja e na janela, para só mexer no que mudou.
#[derive(Default)]
pub struct Aplicado {
    icone: Mutex<String>,
    texto: Mutex<String>,
}

/// O ícone, a dica, o item de iniciar/pausar/continuar e o título da janela, conforme o relógio.
/// O texto da pílula na barra de tarefas: o mm:ss e, se a preferência pedir, o n/n da tarefa ativa na
/// frente ("1/2 45:33"). Sem tarefa ativa, só o mm:ss.
pub fn texto_da_barra(minutos: u32, segundos: u32, tarefa: Option<&Tarefa>) -> String {
    match tarefa {
        Some(t) => format!("{}/{} {minutos:02}:{segundos:02}", t.feitos, t.estimados),
        None => format!("{minutos:02}:{segundos:02}"),
    }
}

pub fn atualizar(app: &AppHandle, relogio: &Relogio, tarefas: &Tarefas, p: &Preferencias, agora: i64) {
    let aplicado = app.state::<Aplicado>();
    let tamanho = tamanho_do_icone(app);
    let restante = relogio.restante(agora);
    // Os segundos inteiros que faltam, arredondados para cima (com 4:59,2 faltando, ainda é 5:00).
    let segundos = ((restante + 999) / 1000).min(99 * 60 + 59);
    let (minutos, segundos) = (segundos / 60, segundos % 60);
    let parado = !relogio.rodando;

    let alternar = if relogio.rodando {
        "Pausar"
    } else if restante < relogio.duracao_ms {
        "Continuar"
    } else if relogio.modo == Modo::Foco {
        "Iniciar o foco"
    } else {
        "Iniciar a pausa"
    };

    let chave = format!("{:?}{}{}:{}@{}", relogio.modo, relogio.rodando, minutos, segundos, tamanho);
    if *aplicado.icone.lock().unwrap() != chave {
        *aplicado.icone.lock().unwrap() = chave;
        let rgba = desenhar(tamanho, cor(relogio.modo), relogio.rodando, minutos as u32, segundos as u32);
        if let Some(bandeja) = app.tray_by_id(BANDEJA) {
            let _ = bandeja.set_icon(Some(Image::new_owned(rgba, tamanho, tamanho)));
        }
        // O item sai da trava antes de mudar: o set_text espera a linha principal, que pode estar
        // esperando esta mesma trava (um clique no menu da bandeja na mesma hora).
        let item = app.state::<crate::Estado>().menu.lock().unwrap().as_ref().map(|i| i.alternar.clone());
        if let Some(item) = item {
            let _ = item.set_text(alternar);
        }
    }

    let tempo = mm_ss(restante);
    let estado = if parado { format!("{} (parado)", relogio.modo.nome()) } else { relogio.modo.nome().to_string() };
    let mut dica = format!("vPomo · {estado} · {tempo}");
    // A dica do Windows cabe uns 127 caracteres: o título da tarefa vai curto.
    if let Some(t) = tarefas.tarefa_ativa() {
        let curta: String = t.titulo.chars().take(40).collect();
        dica.push_str(&format!("\n{curta} ({}/{})", t.feitos, t.estimados));
    }
    if let Some(fim) = previsao(tarefas.faltam(), relogio, p, agora) {
        use chrono::TimeZone as _;
        if let Some(hora) = chrono::Local.timestamp_millis_opt(fim).single() {
            dica.push_str(&format!("\nTudo pronto às {} ({})", hora.format("%H:%M"), duracao_curta(fim - agora)));
        }
    }
    #[cfg(windows)]
    crate::barra::mostrar(crate::barra::Visual {
        texto: texto_da_barra(minutos as u32, segundos as u32, tarefas.tarefa_ativa().filter(|_| p.tarefa_na_barra)),
        dica: dica.clone(),
        cor: cor(relogio.modo),
        cheio: relogio.rodando,
        alternar: alternar.to_string(),
        mostrar: p.contagem_na_barra,
    });
    if *aplicado.texto.lock().unwrap() != dica {
        *aplicado.texto.lock().unwrap() = dica.clone();
        if let Some(bandeja) = app.tray_by_id(BANDEJA) {
            let _ = bandeja.set_tooltip(Some(&dica));
        }
        if let Some(janela) = app.get_webview_window(JANELA) {
            let _ = janela.set_title(&format!("{tempo} · {} · vPomo", relogio.modo.nome()));
        }
    }
}

/// O ícone pequeno do Windows: 16 px a 100%, 20 a 125%, 24 a 150%, 32 a 200%. Desenhado no tamanho exato,
/// os números saem nítidos.
fn tamanho_do_icone(app: &AppHandle) -> u32 {
    let escala = app.primary_monitor().ok().flatten().map(|m| m.scale_factor()).unwrap_or(1.0);
    ((16.0 * escala).round() as u32).clamp(16, 64)
}

/// Os algarismos numa fonte de pixels de 4×6, feita para o ícone pequeno: nítida a 16 px, onde uma fonte
/// de verdade borra. Cada linha é um número de 4 bits, o bit mais alto à esquerda.
const ALGARISMOS: [[u8; 6]; 10] = [
    [0b0110, 0b1001, 0b1001, 0b1001, 0b1001, 0b0110], // 0
    [0b0010, 0b0110, 0b0010, 0b0010, 0b0010, 0b0111], // 1
    [0b0110, 0b1001, 0b0001, 0b0010, 0b0100, 0b1111], // 2
    [0b1110, 0b0001, 0b0110, 0b0001, 0b0001, 0b1110], // 3
    [0b0010, 0b0110, 0b1010, 0b1111, 0b0010, 0b0010], // 4
    [0b1111, 0b1000, 0b1110, 0b0001, 0b0001, 0b1110], // 5
    [0b0110, 0b1000, 0b1110, 0b1001, 0b1001, 0b0110], // 6
    [0b1111, 0b0001, 0b0010, 0b0010, 0b0100, 0b0100], // 7
    [0b0110, 0b1001, 0b0110, 0b1001, 0b1001, 0b0110], // 8
    [0b0110, 0b1001, 0b1001, 0b0111, 0b0001, 0b0110], // 9
];

/// O ícone em RGBA: o quadrado de cantos redondos e o mm:ss em duas linhas, no meio.
pub fn desenhar(tamanho: u32, cor: [u8; 3], cheio: bool, minutos: u32, segundos: u32) -> Vec<u8> {
    let s = tamanho as f32;
    let mut rgba = vec![0u8; (tamanho * tamanho * 4) as usize];
    // Parado, o inverso: o quadrado branco com os números na cor do modo.
    let fundo = if cheio { cor } else { [0xff, 0xff, 0xff] };
    for y in 0..tamanho {
        for x in 0..tamanho {
            let cobre = cobertura(x as f32 + 0.5, y as f32 + 0.5, s, s / 2.0, s * 0.2);
            let i = ((y * tamanho + x) * 4) as usize;
            pintar(&mut rgba[i..i + 4], fundo, cobre);
        }
    }
    let tinta = if cheio { [0xff, 0xff, 0xff] } else { cor };
    // A escala da fonte: 1 até 27 px, 2 a partir de 28 (o ícone a 175% e 200%).
    let e = (tamanho / 14).max(1);
    let (largura, altura) = (9 * e, 13 * e); // dois algarismos com 1 de folga; duas linhas com 1 entre elas
    let (x0, y0) = ((tamanho.saturating_sub(largura) + 1) / 2, (tamanho.saturating_sub(altura) + 1) / 2);
    for (linha, numero) in [minutos.min(99), segundos.min(59)].into_iter().enumerate() {
        for (coluna, algarismo) in [numero / 10, numero % 10].into_iter().enumerate() {
            let (ax, ay) = (x0 + coluna as u32 * 5 * e, y0 + linha as u32 * 7 * e);
            for (dy, bits) in ALGARISMOS[algarismo as usize].iter().enumerate() {
                for dx in 0..4u32 {
                    if bits & (0b1000 >> dx) == 0 {
                        continue;
                    }
                    for py in 0..e {
                        for px in 0..e {
                            let (x, y) = (ax + dx * e + px, ay + dy as u32 * e + py);
                            if x < tamanho && y < tamanho {
                                let i = ((y * tamanho + x) * 4) as usize;
                                pintar(&mut rgba[i..i + 4], tinta, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }
    rgba
}

/// Quanto do pixel (px, py) cai dentro do quadrado de cantos redondos centrado no ícone, com metade do
/// lado `meio` (a distância com sinal, suavizada em um pixel).
fn cobertura(px: f32, py: f32, s: f32, meio: f32, raio: f32) -> f32 {
    let (cx, cy) = (s / 2.0, s / 2.0);
    let qx = (px - cx).abs() - (meio - raio);
    let qy = (py - cy).abs() - (meio - raio);
    let fora = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let distancia = fora + qx.max(qy).min(0.0) - raio;
    (0.5 - distancia).clamp(0.0, 1.0)
}

/// Põe a cor por cima do pixel, com a opacidade dada (a mistura "por cima", com o alfa de cada um).
fn pintar(px: &mut [u8], cor: [u8; 3], alfa: f32) {
    let alfa = alfa.clamp(0.0, 1.0);
    if alfa <= 0.0 {
        return;
    }
    let antes = px[3] as f32 / 255.0;
    let depois = alfa + antes * (1.0 - alfa);
    for c in 0..3 {
        let valor = (cor[c] as f32 * alfa + px[c] as f32 * antes * (1.0 - alfa)) / depois.max(f32::EPSILON);
        px[c] = valor.round().clamp(0.0, 255.0) as u8;
    }
    px[3] = (depois * 255.0).round() as u8;
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_pilula_poe_o_n_n_da_tarefa_na_frente() {
        let t = Tarefa { id: "a".into(), titulo: "Ler".into(), nota: String::new(), estimados: 2, feitos: 1, concluida: false };
        assert_eq!(texto_da_barra(45, 33, Some(&t)), "1/2 45:33");
        assert_eq!(texto_da_barra(5, 0, None), "05:00", "sem tarefa ativa (ou com a opção desligada), só o mm:ss");
    }

    fn pixel(rgba: &[u8], tamanho: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * tamanho + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn cheio_na_cor_do_modo_com_os_cantos_redondos() {
        let rgba = desenhar(16, cor(Modo::Foco), true, 24, 59);
        assert_eq!(rgba.len(), 16 * 16 * 4);
        assert_eq!(pixel(&rgba, 16, 0, 0)[3], 0, "o canto é transparente");
        assert_eq!(pixel(&rgba, 16, 8, 0), [0xba, 0x49, 0x49, 255]);
    }

    #[test]
    fn os_minutos_em_cima_e_os_segundos_embaixo() {
        // A 16 px: os algarismos começam em x = 4 e y = 2 (o 2 do 24 tem o pixel (5, 2) aceso; o 0 do 05 não
        // tem o (4, 9)).
        let rgba = desenhar(16, cor(Modo::Foco), true, 24, 5);
        assert_eq!(pixel(&rgba, 16, 5, 2), [255, 255, 255, 255]);
        assert_eq!(pixel(&rgba, 16, 4, 2)[0], 0xba);
        assert_eq!(pixel(&rgba, 16, 5, 9), [255, 255, 255, 255]);
        assert_eq!(pixel(&rgba, 16, 4, 9)[0], 0xba);
        // Tudo cabe: nenhum pixel branco nas bordas.
        for i in 0..16 {
            for (x, y) in [(i, 0), (i, 15), (0, i), (15, i)] {
                assert_ne!(pixel(&rgba, 16, x, y)[..3], [255, 255, 255], "({x}, {y})");
            }
        }
    }

    #[test]
    fn parado_e_o_inverso() {
        let rgba = desenhar(16, cor(Modo::PausaCurta), false, 24, 5);
        assert_eq!(pixel(&rgba, 16, 8, 0), [255, 255, 255, 255]);
        assert_eq!(pixel(&rgba, 16, 5, 2), [0x38, 0x85, 0x8a, 255]);
    }

    #[test]
    fn em_tela_grande_a_fonte_dobra() {
        let rgba = desenhar(32, cor(Modo::Foco), true, 88, 8);
        let brancos = rgba.chunks_exact(4).filter(|p| p[..3] == [255, 255, 255]).count();
        // O 8 e o 0 têm 12 pixels cada; o 88 e o 08, cada pixel em 2×2: 192.
        assert_eq!(brancos, 4 * 12 * 4);
    }
}

#[cfg(test)]
mod amostras {
    /// Grava os ícones em RGBA cru numa pasta (VPOMO_AMOSTRAS), para ver como ficam:
    /// `VPOMO_AMOSTRAS=... cargo test --manifest-path src-tauri/Cargo.toml amostras -- --ignored`
    #[test]
    #[ignore]
    fn grava_as_amostras() {
        let pasta = std::path::PathBuf::from(std::env::var("VPOMO_AMOSTRAS").expect("VPOMO_AMOSTRAS"));
        for tamanho in [16u32, 20, 24, 32] {
            for (nome, modo) in [("foco", super::Modo::Foco), ("curta", super::Modo::PausaCurta), ("longa", super::Modo::PausaLonga)] {
                for (cheio, (m, s)) in [(true, (24, 59)), (false, (18, 30)), (true, (4, 7))] {
                    let rgba = super::desenhar(tamanho, super::cor(modo), cheio, m, s);
                    std::fs::write(pasta.join(format!("{tamanho}-{nome}-{cheio}-{m}.rgba")), rgba).unwrap();
                }
            }
        }
    }
}
