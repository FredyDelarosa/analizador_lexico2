mod utils;
mod lexer;
mod gui;

use gui::ventana::AppGUI;

fn main() -> Result<(), eframe::Error> {
    let opciones = eframe::NativeOptions::default();

    eframe::run_native(
        "Analizador Léxico – Práctica 2",
        opciones,
        Box::new(|cc| Box::new(AppGUI::new(cc))),
    )
}
