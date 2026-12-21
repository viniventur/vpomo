//! A contagem na barra de tarefas: uma pílula com o mm:ss, à esquerda da área de notificação (o ícone da
//! bandeja é um quadrado de 16 px, onde "24:59" não cabe numa linha). Como fazem os apps que mostram a
//! velocidade da rede na barra, ela é uma janela-filha da barra do Windows (Shell_TrayWnd): anda e some
//! junto com ela. Correndo, a pílula é sólida na cor do modo com os números brancos; parada, o inverso.
//!
//! A janela é desenhada com transparência por pixel (UpdateLayeredWindow), para os cantos saírem suaves;
//! numa janela-filha isso pede o Windows 8 ou mais novo declarado no manifesto (build.rs).
//!
//! Passar o mouse mostra a mesma dica do ícone da bandeja (um tooltip do Windows preso à pílula).
//!
//! Ela vive numa linha só dela. Uma janela-filha de outro processo divide a fila de entrada com a barra do
//! Windows: se esta linha travasse, a barra travaria junto. Por isso ela nunca espera nada: lê o que
//! desenhar de uma trava curta e manda os cliques para o app noutra linha.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, TOOLTIPS_CLASSW, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW,
    TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// O que a pílula mostra.
#[derive(Clone, PartialEq, Debug)]
pub struct Visual {
    /// O mm:ss, com o n/n da tarefa ativa na frente se a preferência pedir ("1/2 45:33").
    pub texto: String,
    /// A dica ao passar o mouse: a mesma do ícone da bandeja.
    pub dica: String,
    /// A cor do modo.
    pub cor: [u8; 3],
    /// Correndo: sólida, com os números brancos. Parada: branca, com os números na cor.
    pub cheio: bool,
    /// O primeiro item do menu: "Pausar", "Continuar", "Iniciar o foco"...
    pub alternar: String,
    /// A preferência "a contagem na barra de tarefas".
    pub mostrar: bool,
}

/// Os itens do menu do botão direito (e o clique, que é o Alternar).
#[derive(Clone, Copy, Debug)]
pub enum Comando {
    Alternar,
    Pular,
    Mostrar,
    Esconder,
    /// Encerra o vPomo, como o Sair da bandeja: o ícone dela pode estar escondido na setinha, e a pílula
    /// está sempre à vista.
    Sair,
}

static VISUAL: Mutex<Option<Visual>> = Mutex::new(None);
static JANELA: AtomicIsize = AtomicIsize::new(0);
/// Uma janela de cima, escondida, dona do menu: o menu só fecha ao clicar fora se a dona estiver em primeiro
/// plano, e uma janela-filha não pode estar.
static DONO: AtomicIsize = AtomicIsize::new(0);
static AGIR: OnceLock<Box<dyn Fn(Comando) + Send + Sync>> = OnceLock::new();
/// O tooltip da pílula e o texto que ele tem agora (para só mudar quando muda).
static DICA: AtomicIsize = AtomicIsize::new(0);
static DICA_ATUAL: Mutex<String> = Mutex::new(String::new());
const WM_REDESENHAR: u32 = WM_APP + 1;

/// Começa a linha da pílula. `agir` recebe os cliques (numa linha à parte): o clique é o Alternar
/// (iniciar, pausar ou continuar); o botão direito abre o menu.
pub fn iniciar(agir: impl Fn(Comando) + Send + Sync + 'static) {
    let _ = AGIR.set(Box::new(agir));
    let _ = std::thread::Builder::new().name("barra".into()).spawn(|| unsafe { laco() });
}

/// O que mostrar agora. Só redesenha quando muda (o vigia chama isto a cada 200 ms).
pub fn mostrar(visual: Visual) {
    {
        let mut atual = VISUAL.lock().unwrap();
        if atual.as_ref() == Some(&visual) {
            return;
        }
        *atual = Some(visual);
    }
    let janela = JANELA.load(Ordering::SeqCst);
    if janela != 0 {
        unsafe { PostMessageW(janela as HWND, WM_REDESENHAR, 0, 0) };
    }
}

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// O texto com todos os algarismos trocados por 0, para medir a pílula: os algarismos da Segoe UI têm todos
/// a mesma largura, então ela não muda de tamanho a cada segundo, só quando muda o que mostra (o n/n
/// ligado ou desligado, um 9/9 que vira 10/10).
pub fn modelo(texto: &str) -> String {
    texto.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect()
}

/// Cria a pílula dentro da barra do Windows e atende as mensagens dela. Se a barra some (o Explorer
/// reiniciou), a pílula some junto: espera a barra nova e cria outra.
unsafe fn laco() {
    let instancia = GetModuleHandleW(null());
    let classe = largo("vPomoBarra");
    let classe_da_barra = largo("Shell_TrayWnd");
    let titulo = largo("vPomo");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(janela),
        hInstance: instancia,
        lpszClassName: classe.as_ptr(),
        hCursor: LoadCursorW(null_mut(), IDC_HAND),
        ..Default::default()
    };
    RegisterClassW(&wc);
    let dono = CreateWindowExW(WS_EX_TOOLWINDOW, classe.as_ptr(), titulo.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instancia, null());
    DONO.store(dono as isize, Ordering::SeqCst);
    loop {
        let barra = FindWindowW(classe_da_barra.as_ptr(), null());
        if barra.is_null() {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE,
            classe.as_ptr(),
            titulo.as_ptr(),
            WS_CHILD | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            barra,
            null_mut(),
            instancia,
            null(),
        );
        if hwnd.is_null() {
            std::thread::sleep(Duration::from_secs(5));
            continue;
        }
        JANELA.store(hwnd as isize, Ordering::SeqCst);
        criar_dica(hwnd, instancia);
        // De tempos em tempos, o lugar de novo: a área de notificação cresce quando um ícone aparece.
        SetTimer(hwnd, 1, 2000, None);
        redesenhar(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        JANELA.store(0, Ordering::SeqCst);
        std::thread::sleep(Duration::from_secs(2));
    }
}

unsafe extern "system" fn janela(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let e_a_pilula = hwnd as isize == JANELA.load(Ordering::SeqCst);
    match msg {
        WM_REDESENHAR | WM_TIMER if e_a_pilula => {
            redesenhar(hwnd);
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        // O clique inicia, pausa ou continua, sem abrir a janela (ela está no menu do botão direito).
        WM_LBUTTONUP if e_a_pilula => {
            agir(Comando::Alternar);
            0
        }
        WM_RBUTTONUP if e_a_pilula => {
            menu();
            0
        }
        WM_DESTROY if e_a_pilula => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// O tooltip da pílula. Com o TTF_SUBCLASS, ele mesmo acompanha o mouse sobre ela; o dono é a janela
/// escondida do app (uma janela de cima, nossa), e o TTS_ALWAYSTIP o mostra mesmo com o vPomo fora de
/// primeiro plano. A pílula recriada (o Explorer reiniciou) ganha um tooltip novo no lugar do velho.
unsafe fn criar_dica(pilula: HWND, instancia: HINSTANCE) {
    let antiga = DICA.swap(0, Ordering::SeqCst);
    if antiga != 0 {
        DestroyWindow(antiga as HWND);
    }
    let icc = INITCOMMONCONTROLSEX { dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_WIN95_CLASSES };
    InitCommonControlsEx(&icc);
    let dono = DONO.load(Ordering::SeqCst) as HWND;
    let dica = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        TOOLTIPS_CLASSW,
        null(),
        WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        dono,
        null_mut(),
        instancia,
        null(),
    );
    if dica.is_null() {
        return;
    }
    let mut vazio = largo("");
    let info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: pilula,
        uId: pilula as usize,
        lpszText: vazio.as_mut_ptr(),
        ..Default::default()
    };
    SendMessageW(dica, TTM_ADDTOOLW, 0, &info as *const _ as LPARAM);
    // Sem uma largura máxima, o tooltip ignora as quebras de linha da dica.
    SendMessageW(dica, TTM_SETMAXTIPWIDTH, 0, 480);
    DICA_ATUAL.lock().unwrap().clear();
    DICA.store(dica as isize, Ordering::SeqCst);
}

/// Troca o texto do tooltip (aberto ou não: aberto, o mm:ss dele anda junto com o da pílula).
unsafe fn atualizar_dica(pilula: HWND, texto: &str) {
    let dica = DICA.load(Ordering::SeqCst) as HWND;
    if dica.is_null() {
        return;
    }
    {
        let mut atual = DICA_ATUAL.lock().unwrap();
        if *atual == texto {
            return;
        }
        *atual = texto.to_string();
    }
    let mut w = largo(texto);
    let info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: pilula,
        uId: pilula as usize,
        lpszText: w.as_mut_ptr(),
        ..Default::default()
    };
    SendMessageW(dica, TTM_UPDATETIPTEXTW, 0, &info as *const _ as LPARAM);
}

fn agir(comando: Comando) {
    if let Some(f) = AGIR.get() {
        std::thread::spawn(move || f(comando));
    }
}

/// O menu do botão direito, o mesmo da bandeja no que importa (o Sair incluído).
unsafe fn menu() {
    let alternar = VISUAL.lock().unwrap().as_ref().map(|v| v.alternar.clone()).unwrap_or_else(|| "Iniciar".into());
    let menu = CreatePopupMenu();
    let itens = [(1, alternar.as_str()), (2, "Pular para a próxima"), (0, ""), (3, "Mostrar o vPomo"), (4, "Esconder da barra de tarefas"), (0, ""), (5, "Sair do vPomo")];
    for (id, texto) in itens {
        if id == 0 {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        } else {
            let w = largo(texto);
            AppendMenuW(menu, MF_STRING, id, w.as_ptr());
        }
    }
    let mut ponto = POINT { x: 0, y: 0 };
    GetCursorPos(&mut ponto);
    let dono = DONO.load(Ordering::SeqCst) as HWND;
    SetForegroundWindow(dono);
    let escolha = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_CENTERALIGN, ponto.x, ponto.y, 0, dono, null());
    PostMessageW(dono, WM_NULL, 0, 0);
    DestroyMenu(menu);
    match escolha {
        1 => agir(Comando::Alternar),
        2 => agir(Comando::Pular),
        3 => agir(Comando::Mostrar),
        4 => agir(Comando::Esconder),
        5 => agir(Comando::Sair),
        _ => {}
    }
}

/// Põe a pílula no lugar (à esquerda da área de notificação, no meio da altura da barra) e a desenha.
unsafe fn redesenhar(hwnd: HWND) {
    let Some(v) = VISUAL.lock().unwrap().clone() else {
        return;
    };
    if !v.mostrar {
        ShowWindow(hwnd, SW_HIDE);
        return;
    }
    let barra = GetParent(hwnd);
    let dpi = GetDpiForWindow(barra);
    let s = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let px = |v: f32| (v * s).round() as i32;
    let mut rb: RECT = std::mem::zeroed();
    GetWindowRect(barra, &mut rb);
    let mut rn = RECT { left: rb.right, top: rb.bottom, right: rb.right, bottom: rb.bottom };
    let notificacao = FindWindowExW(barra, null_mut(), largo("TrayNotifyWnd").as_ptr(), null());
    if !notificacao.is_null() {
        GetWindowRect(notificacao, &mut rn);
    }

    let dc = CreateCompatibleDC(null_mut());
    // A suavização em tons de cinza, não a ClearType: numa janela transparente, as franjas coloridas da
    // ClearType aparecem em volta dos números.
    let fonte = CreateFontW(-px(15.0), 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, ANTIALIASED_QUALITY as u32, 0, largo("Segoe UI").as_ptr());
    let fonte_antes = SelectObject(dc, fonte);
    let medida: Vec<u16> = modelo(&v.texto).encode_utf16().collect();
    let mut ext = SIZE { cx: 0, cy: 0 };
    GetTextExtentPoint32W(dc, medida.as_ptr(), medida.len() as i32, &mut ext);
    let (larg_barra, alt_barra) = (rb.right - rb.left, rb.bottom - rb.top);
    let altura = px(24.0).min(alt_barra - px(6.0)).max(12);
    let largura = ext.cx + 2 * px(9.0);
    let folga = px(6.0);
    // A barra na horizontal (embaixo ou em cima) ou, no Windows 10, na vertical (a pílula vai acima da área
    // de notificação).
    let (x, y) = if larg_barra >= alt_barra {
        (rn.left - largura - folga, rb.top + (alt_barra - altura) / 2)
    } else {
        (rb.left + (larg_barra - largura) / 2, rn.top - altura - folga)
    };
    let mut lugar = POINT { x, y };
    ScreenToClient(barra, &mut lugar);

    // O desenho: um bitmap de 32 bits, de cima para baixo.
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: largura,
        biHeight: -altura,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        ..std::mem::zeroed()
    };
    let mut bits: *mut core::ffi::c_void = null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bitmap.is_null() || bits.is_null() {
        SelectObject(dc, fonte_antes);
        DeleteObject(fonte);
        DeleteDC(dc);
        return;
    }
    let bitmap_antes = SelectObject(dc, bitmap);
    let n = (largura * altura) as usize;
    let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, n * 4);
    let branco = [0xff, 0xff, 0xff];
    let (fundo, tinta) = if v.cheio { (v.cor, branco) } else { (branco, v.cor) };
    for p in pixels.chunks_exact_mut(4) {
        p.copy_from_slice(&[fundo[2], fundo[1], fundo[0], 255]);
    }
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, (tinta[0] as u32) | (tinta[1] as u32) << 8 | (tinta[2] as u32) << 16);
    let texto = largo(&v.texto);
    let mut caixa = RECT { left: 0, top: 0, right: largura, bottom: altura };
    DrawTextW(dc, texto.as_ptr(), -1, &mut caixa, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    GdiFlush();
    // Os cantos redondos: a opacidade de cada pixel é quanto dele cai dentro da pílula; as cores vão
    // pré-multiplicadas, como o UpdateLayeredWindow pede.
    let raio = altura as f32 * 0.3;
    for y in 0..altura {
        for x in 0..largura {
            let a = cobertura(x as f32 + 0.5, y as f32 + 0.5, largura as f32, altura as f32, raio);
            let i = ((y * largura + x) * 4) as usize;
            for c in 0..3 {
                pixels[i + c] = (pixels[i + c] as f32 * a).round() as u8;
            }
            pixels[i + 3] = (a * 255.0).round() as u8;
        }
    }

    SetWindowPos(hwnd, HWND_TOP, lugar.x, lugar.y, largura, altura, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    let mistura = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
    let tamanho = SIZE { cx: largura, cy: altura };
    let origem = POINT { x: 0, y: 0 };
    UpdateLayeredWindow(hwnd, null_mut(), null(), &tamanho, dc, &origem, 0, &mistura, ULW_ALPHA);

    SelectObject(dc, bitmap_antes);
    SelectObject(dc, fonte_antes);
    DeleteObject(bitmap);
    DeleteObject(fonte);
    DeleteDC(dc);
    atualizar_dica(hwnd, &v.dica);
}

/// Quanto do pixel (px, py) cai dentro do retângulo de cantos redondos de largura × altura (a distância com
/// sinal, suavizada em um pixel).
pub fn cobertura(px: f32, py: f32, largura: f32, altura: f32, raio: f32) -> f32 {
    let qx = (px - largura / 2.0).abs() - (largura / 2.0 - raio);
    let qy = (py - altura / 2.0).abs() - (altura / 2.0 - raio);
    let fora = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let distancia = fora + qx.max(qy).min(0.0) - raio;
    (0.5 - distancia).clamp(0.0, 1.0)
}

#[cfg(test)]
mod testes {
    use super::{cobertura, modelo};

    #[test]
    fn a_medida_troca_os_algarismos_por_zero() {
        assert_eq!(modelo("1/2 45:33"), "0/0 00:00");
        assert_eq!(modelo("12/14 09:05"), "00/00 00:00");
        assert_eq!(modelo("25:00"), "00:00");
    }

    #[test]
    fn os_cantos_sao_redondos_e_o_meio_cheio() {
        assert_eq!(cobertura(30.0, 12.0, 60.0, 24.0, 7.0), 1.0);
        assert_eq!(cobertura(0.5, 0.5, 60.0, 24.0, 7.0), 0.0, "o canto fica de fora");
        assert_eq!(cobertura(30.0, 0.5, 60.0, 24.0, 7.0), 1.0, "a borda de cima, no meio, é cheia");
    }
}
