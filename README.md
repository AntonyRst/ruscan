# ruscan

Escáner de directorios con recursividad escrito en Rust. Analiza carpetas y muestra información detallada de sus archivos en tablas con formato profesional.

## Uso

```bash
ruscan <carpeta> <operacion>
```

## Operaciones

```bash
ruscan <carpeta> reporte      # resumen estadístico de la carpeta
ruscan <carpeta> todo         # tabla completa con todos los datos
ruscan <carpeta> extensiones  # tabla de archivos y sus extensiones
ruscan <carpeta> peso         # tabla de archivos y su tamaño
ruscan <carpeta> fecha        # tabla de archivos y fecha de modificación
```

## Ejemplos

```bash
ruscan ~/Proyectos reporte
ruscan ~/Proyectos/minigrep todo
ruscan ~/Proyectos extensiones
```

### Ejemplo de `reporte`

```
 Ruscan - Resumen de la carpeta
─────────────────────────────────
Total de archivos:    6
Tamaño total:         24.52 KB
Extensiones:          rs, toml, md, lock, txt
Archivo más pesado:   Cargo.lock (16.38 KB)
Archivo más reciente: operacion.rs (2026-05-03 11:36)
─────────────────────────────────
```

### Ejemplo de `todo`

```
╭────────────┬───────────────┬─────────┬──────────────────╮
│ Nombre     │ Extensión     │ Tamaño  │ Modificado       │
├────────────┼───────────────┼─────────┼──────────────────┤
│ main.rs    │ rs            │ 0.78 KB │ 2026-04-23 17:06 │
│ Cargo.toml │ toml          │ 0.12 KB │ 2026-04-22 14:54 │
│ README.md  │ md            │ 0.90 KB │ 2026-04-23 17:18 │
╰────────────┴───────────────┴─────────┴──────────────────╯
```

## Características

- Recursividad — entra automáticamente en subcarpetas
- Ignora carpetas irrelevantes (`.git`, `target`, `node_modules`)
- Trunca nombres largos para mantener la tabla alineada
- Manejo de errores — muestra mensaje claro si la ruta no existe
- Reporte estadístico único — archivo más pesado, más reciente y extensiones únicas

## Instalación

Necesitas tener [Rust](https://www.rust-lang.org/) instalado. Luego clona el repositorio y compila:

```bash
git clone https://github.com/AntonyRst/ruscan
cd ruscan
cargo build --release
sudo cp target/release/ruscan /usr/local/bin/ruscan
```

## Autor
Juan Antonio González Erazo