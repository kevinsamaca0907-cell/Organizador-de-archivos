use anyhow::{Context, Result, bail, ensure};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() -> Result<()> {
    let mut sufijos_de_archivos: HashMap<&str, HashSet<&str>> = HashMap::new();
    sufijos_de_archivos.insert(
        "imagen",
        HashSet::from([
            ".jpg", ".jpeg", ".jpe", ".jfif", ".png", ".gif", ".webp", ".avif", ".bmp", ".dib",
            ".tif", ".tiff", ".heic", ".heif", ".ico", ".cur", ".svg", ".svgz", ".jxl", ".jp2",
            ".j2k", ".tga", ".pcx", ".pbm", ".pgm", ".ppm", ".pnm", ".dds", ".exr", ".hdr",
            ".icns", ".wbmp", ".xbm", ".xpm",
        ]),
    );
    sufijos_de_archivos.insert(
        "video",
        HashSet::from([
            ".mp4", ".m4v", ".mov", ".avi", ".mkv", ".webm", ".wmv", ".flv", ".f4v", ".mpeg",
            ".mpg", ".mpe", ".mpv", ".m2v", ".ts", ".mts", ".m2ts", ".vob", ".3gp", ".3g2", ".ogv",
            ".rm", ".rmvb", ".asf", ".divx", ".xvid", ".mxf", ".dv", ".dat", ".mod", ".tod",
            ".swf",
        ]),
    );
    sufijos_de_archivos.insert(
        "audio",
        HashSet::from([
            ".mp3", ".wav", ".flac", ".aac", ".m4a", ".ogg", ".oga", ".opus", ".wma", ".aiff",
            ".aif", ".aifc", ".alac", ".ape", ".wv", ".mka", ".amr", ".mid", ".midi", ".ra",
            ".ram", ".ac3", ".dts", ".dsf", ".dff", ".caf", ".au", ".snd", ".voc", ".spx", ".tta",
            ".mp2", ".mp1", ".m4b", ".m4r", ".pcm", ".raw",
        ]),
    );
    sufijos_de_archivos.insert(
        "archivo",
        HashSet::from([
            ".pdf",
            ".doc",
            ".docx",
            ".docm",
            ".dot",
            ".dotx",
            ".dotm",
            ".odt",
            ".rtf",
            ".txt",
            ".md",
            ".markdown",
            ".xls",
            ".xlsx",
            ".xlsm",
            ".xlsb",
            ".xlt",
            ".xltx",
            ".ods",
            ".csv",
            ".tsv",
            ".ppt",
            ".pptx",
            ".pptm",
            ".pps",
            ".ppsx",
            ".pot",
            ".potx",
            ".odp",
            ".pages",
            ".numbers",
            ".key",
            ".epub",
            ".mobi",
            ".azw",
            ".azw3",
            ".djvu",
            ".wpd",
            ".wps",
            ".sxw",
            ".sxc",
            ".sxi",
            ".xml",
            ".tex",
            ".latex",
            ".zip",
            ".rar",
            ".7z",
            ".tar",
            ".gz",
            ".tgz",
            ".bz2",
            ".tbz2",
            ".xz",
            ".txz",
            ".lz",
            ".lzma",
            ".z",
            ".cab",
            ".iso",
            ".nupkg",
            ".crx",
            ".xpi",
            ".vsix",
        ]),
    );
    sufijos_de_archivos.insert(
        "programas",
        HashSet::from([
            ".exe", ".msi", ".bat", ".cmd", ".com", ".scr", ".ps1", ".vbs", ".jar", ".class",
            ".java", ".py", ".pyc", ".pyw", ".js", ".mjs", ".cjs", ".ts", ".jsx", ".tsx", ".rs",
            ".go", ".c", ".cpp", ".cc", ".cxx", ".h", ".hpp", ".cs", ".php", ".rb", ".pl", ".lua",
            ".sh", ".bash", ".zsh", ".fish", ".swift", ".kt", ".kts", ".dart", ".r", ".m", ".mm",
            ".sql", ".wasm", ".apk", ".ipa", ".app", ".dmg", ".pkg", ".deb", ".rpm", ".bin",
            ".run", ".out", ".elf", ".so", ".dll", ".dylib", ".html",
        ]),
    );

    #[cfg(target_os = "windows")]
    println!("Sistema operativo => \"Windows\"");
    #[cfg(target_os = "windows")]
    let carpeta_ruta = buscar_ruta_en_windows()?;
    #[cfg(target_os = "linux")]
    println!("Sistema operativo => \"Linux\"");
    #[cfg(target_os = "linux")]
    let carpeta_ruta = buscar_ruta_con_zenity()?;

    println!("Ruta elegida => {}", carpeta_ruta);
    //creador de carpetas
    let carpeta_imagen = Path::new(&carpeta_ruta).join("imagen");
    let carpeta_video = Path::new(&carpeta_ruta).join("video");
    let carpeta_audio = Path::new(&carpeta_ruta).join("audio");
    let carpeta_archivo = Path::new(&carpeta_ruta).join("archivo");
    let carpeta_programas = Path::new(&carpeta_ruta).join("programas");
    let creador_carpetas: Vec<&PathBuf> = vec![
        &carpeta_imagen,
        &carpeta_video,
        &carpeta_audio,
        &carpeta_archivo,
        &carpeta_programas,
    ];
    for carpetas in &creador_carpetas {
        fs::create_dir_all(carpetas)
            .with_context(|| format!("Error al crear carpeta {}", carpetas.display()))?;
    }

    mover_archivos(&carpeta_ruta, &sufijos_de_archivos, &creador_carpetas)?;
    println!("Organizacion completada.");
    Ok(())
}

fn mover_archivos(
    carpeta_ruta: &String,
    sufijos_de_archivos: &HashMap<&str, HashSet<&str>>,
    carpetas_destinos: &[&PathBuf],
) -> Result<()> {
    let keys_del_hasmap: Vec<&str> = vec!["imagen", "video", "audio", "archivo", "programas"];
    let mut carpeta_detino: &PathBuf;
    for name_hashmap in keys_del_hasmap {
        match name_hashmap {
            "imagen" => carpeta_detino = carpetas_destinos[0],
            "video" => carpeta_detino = carpetas_destinos[1],
            "audio" => carpeta_detino = carpetas_destinos[2],
            "archivo" => carpeta_detino = carpetas_destinos[3],
            "programas" => carpeta_detino = carpetas_destinos[4],
            e => bail!("argumento no encontrado Error:{}", e),
        }

        for archivos in fs::read_dir(carpeta_ruta)? {
            let sufijos = sufijos_de_archivos
                .get(name_hashmap)
                .context("categoria sin sufijos")?;

            let archivo = archivos?;
            if archivo.file_type()?.is_dir() {
                continue;
            };
            let destino = &carpeta_detino.join(archivo.file_name());
            if destino.try_exists()? {
                eprintln!(
                    "El archivo {:?} ya existe un archivo {:?}",
                    archivo.file_name(),
                    destino
                );
                continue;
            }
            let nombre = &archivo.file_name().to_string_lossy().to_lowercase();
            if !sufijos.iter().any(|u| nombre.ends_with(u)) {
                continue;
            }
            if let Err(u) = fs::rename(archivo.path(), destino) {
                eprintln!("No se pudo mover {}: {}", archivo.path().display(), u);
                continue;
            }
        }
    }
    Ok(())
}
#[cfg(target_os = "windows")]
fn buscar_ruta_en_windows() -> Result<String> {
    use anyhow::Ok;

    let script = r#"
            Add-Type -AssemblyName System.Windows.Forms
            $dialog = New-Object System.Windows.Forms.FolderBrowserDialog

            if ($dialog.ShowDialog() -eq 'OK') {
                [Console]::WriteLine($dialog.SelectedPath)
            }
        "#;
    let output = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()
        .context("El explorador de archivos fallo al ejecutarse")?;
    ensure!(
        output.status.success(),
        "Fallo el administrador de archivos de windows: (Error code: {:?}) ",
        output.status.code()
    );
    let ruta = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(ruta)
}
#[cfg(target_os = "linux")]
fn buscar_ruta_con_zenity() -> Result<String> {
    let zenity = Command::new("zenity")
        .arg("--version")
        .output()
        .context("\"zenity\" fallo al ejecutarse")?;
    ensure!(
        zenity.status.success(),
        "\"zenity\" no esta instalado en el sistema o fallo al ejecutarse (codigo de error: {:?})",
        zenity.status.code()
    );

    let ruta = Command::new("zenity")
        .arg("--file-selection")
        .arg("--directory")
        .output()
        .context("error con zenity al intentar seleccionar el directorio")?;
    let ruta_tru = String::from_utf8_lossy(&ruta.stdout).trim().to_string();
    if ruta_tru.is_empty() {
        bail!("Fallo la busqueda de la ruta")
    }
    Ok(ruta_tru)
}
