mod archivo;
mod operacion;
mod scanner;

use crate::scanner::escanear;
use crate::operacion::Operacion;
use clap::{Parser};

#[derive(Parser)]
pub struct Args {
    pub ruta: String,
    #[arg(value_enum)]
    pub operacion: Operacion,
}
fn main() {
    let args = Args::parse();

        let archivos = match escanear(&args.ruta) {
        Ok(archivos) => archivos,
        Err(e) => {
            println!("Error al leer la ruta: {}", e);
            return;
        }
    };
    args.operacion.ejecutar(&archivos);
}
