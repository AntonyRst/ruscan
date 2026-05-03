use std::collections::HashSet;

use crate::archivo::Archivo;
use tabled::{Table, Tabled};
use tabled::settings::Style;
use tabled::settings::{Width, object::Columns};

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum Operacion {
    Reporte,
    Extensiones,
    Peso,
    Fecha,
    Todo,
}

#[derive(Tabled)]
struct FilaTodo {
    #[tabled(rename = "Nombre")]
    nombre: String,
    #[tabled(rename = "Extensión")]
    extension: String,
    #[tabled(rename = "Tamaño")]
    tamaño: String,
    #[tabled(rename = "Modificado")]
    modificado: String,
}

#[derive(Tabled)]
struct FilaExtension {
    #[tabled(rename = "Nombre")]
    nombre: String,
    #[tabled(rename = "Extensión")]
    extension: String,
}

#[derive(Tabled)]
struct FilaPeso {
    #[tabled(rename = "Nombre")]
    nombre: String,
    #[tabled(rename = "Tamaño")]
    tamaño: String,
}

#[derive(Tabled)]
struct FilaFecha {
    #[tabled(rename = "Nombre")]
    nombre: String,
    #[tabled(rename = "Modificado")]
    modificado: String,
}

impl Operacion {
    pub fn ejecutar(&self, archivos: &[Archivo]) {
        println!("\nRuscan - Modo: {:?}", self);

        match self {
            Operacion::Reporte => {
                let total = archivos.len();
                let mut extensiones: HashSet<String> = HashSet::new();
                let mut tamaño_total: u64 = 0;
                let mut mas_pesado = &archivos[0];
                let mut mas_reciente = &archivos[0];

                for arc in archivos {
                    extensiones.insert(arc.extension.clone());
                    tamaño_total += arc.tamaño;
                    
                    if arc.tamaño > mas_pesado.tamaño {
                        mas_pesado = arc;
                    }
                    if arc.fecha > mas_reciente.fecha {
                        mas_reciente = arc;
                    }
                }
                println!("\n Ruscan - Resumen de la carpeta");
                println!("─────────────────────────────────");
                println!("Total de archivos:    {}", total);
                println!("Tamaño total:         {:.2} KB", tamaño_total as f64 / 1024.0);
                println!("Extensiones:          {}", extensiones.iter().cloned().collect::<Vec<_>>().join(", "));
                println!("Archivo más pesado:   {} ({:.2} KB)", mas_pesado.name, mas_pesado.tamaño as f64 / 1024.0);
                println!("Archivo más reciente: {} ({})", mas_reciente.name, mas_reciente.fecha);
                println!("─────────────────────────────────\n")
            }

            Operacion::Extensiones => {
                let filas: Vec<FilaExtension> = archivos.iter().map(|arc| {
                    FilaExtension {
                        nombre: arc.name.clone(),
                        extension: arc.extension.clone(),
                    }
                }).collect();
                let mut tabla = Table::new(filas);
                tabla.with(Style::rounded());
                tabla.modify(Columns::single(0), Width::truncate(30).suffix("..."));
                println!("{}", tabla);
                println!("Total de elementos: {}\n", archivos.len());
            }

            Operacion::Peso => {
                let filas: Vec<FilaPeso> = archivos.iter().map(|arc| {
                    FilaPeso {
                        nombre: arc.name.clone(),
                        tamaño: format!("{:.2} KB", arc.tamaño as f64 / 1024.0),
                    }
                }).collect();
                let mut tabla = Table::new(filas);
                tabla.with(Style::rounded());
                tabla.modify(Columns::single(0), Width::truncate(30).suffix("..."));
                println!("{}", tabla);
                println!("Total de elementos: {}\n", archivos.len());
            }

            Operacion::Fecha => {
                let filas: Vec<FilaFecha> = archivos.iter().map(|arc| {
                    FilaFecha {
                        nombre: arc.name.clone(),
                        modificado: arc.fecha.clone(),
                    }
                }).collect();
                let mut tabla = Table::new(filas);
                tabla.with(Style::rounded());
                tabla.modify(Columns::single(0), Width::truncate(30).suffix("..."));
                println!("{}", tabla);
                println!("Total de elementos: {}\n", archivos.len());
            }

            Operacion::Todo => {
                let filas: Vec<FilaTodo> = archivos.iter().map(|arc| {
                    FilaTodo {
                        nombre: arc.name.clone(),
                        tamaño: format!("{:.2} KB", arc.tamaño as f64 / 1024.0),
                        modificado: arc.fecha.clone(),
                        extension: arc.extension.clone(),
                    }
                }).collect();
                let mut tabla = Table::new(filas);
                tabla.with(Style::rounded());
                tabla.modify(Columns::single(0), Width::truncate(30).suffix("..."));
                println!("{}", tabla);
                println!("Total de elementos: {}\n", archivos.len());
            }
        }
    }
}