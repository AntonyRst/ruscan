use crate::{archivo::Archivo};
use chrono::{DateTime, Local};

pub fn escanear(ruta: &str) -> Result<Vec<Archivo>, std::io::Error> {
    let mut guardado: Vec<Archivo> = Vec::new();
    for entrada in std::fs::read_dir(ruta)? {
        // Ya que entrada ruta nos da un Result usamos un Unwrap para poder usarlo
        let entrada = entrada.unwrap();
        let nombre = entrada.file_name().to_string_lossy().to_string();

        let ignorados = ["target", ".git", "node_modules"];
        if ignorados.contains(&&nombre.as_str()) {
            continue;
        }

        let metadata = entrada.metadata().unwrap();
        let tamaño = metadata.len();

        if metadata.is_dir() {
            let sub_ruta = entrada.path();
            let sub_ruta = sub_ruta.to_string_lossy().to_string();
                if let Ok(sub_archivos) = escanear(&sub_ruta) {
                    guardado.extend(sub_archivos);
                }
        }  else {
            let fecha_sistema = metadata.modified().unwrap();
            let fecha: DateTime<Local> = fecha_sistema.into();
            let fecha = fecha.format("%Y-%m-%d %H:%M").to_string();

            let ruta_archivo = entrada.path();
            let extension = ruta_archivo
                .extension()
                .map(|ext| ext.to_string_lossy().to_string())
                .unwrap_or_else(|| "sin extension".to_string());

            let archivo_nuevo = Archivo {
                name: nombre,
                extension: extension,
                tamaño: tamaño,
                fecha: fecha,
            };
            guardado.push(archivo_nuevo);
        }
    }
    Ok(guardado)
}