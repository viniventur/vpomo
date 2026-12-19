fn main() {
    // O manifesto do Windows: o de sempre do Tauri (os controles comuns 6) mais o Windows 10/11 declarado.
    // Sem o Windows 8 ou mais novo no manifesto, o Windows não deixa uma janela-filha ter transparência, e a
    // contagem na barra de tarefas (src/barra.rs) sairia com os cantos quadrados. O XML fica só em ASCII: o
    // compilador de recursos não o lê como UTF-8, e um acento quebra o manifesto (o app nem abre).
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows-app-manifest.xml"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("o tauri-build falhou");
}
