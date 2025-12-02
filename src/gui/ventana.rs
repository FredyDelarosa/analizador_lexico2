use eframe::egui::{self, CentralPanel, Context};
use super::controlador::ControladorGUI;

pub struct AppGUI {
    controlador: ControladorGUI,
}

impl AppGUI {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            controlador: ControladorGUI::new(),
        }
    }
}

impl eframe::App for AppGUI {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            ui.heading("Analizador Léxico – Práctica 2 (Rust)");

            ui.horizontal(|ui| {
                if ui.button("Cargar diccionario").clicked() {
                    self.controlador.cargar_diccionario();
                }

                if ui.button("Cargar texto").clicked() {
                    self.controlador.cargar_texto();
                }

                if ui.button("Analizar").clicked() {
                    self.controlador.analizar();
                }
            });

            ui.separator();

            ui.collapsing("Archivos cargados", |ui| {
                ui.label(format!(
                    "Diccionario: {}",
                    self.controlador
                        .ruta_diccionario
                        .as_ref()
                        .map(|p| p.to_string_lossy())
                        .unwrap_or_else(|| "(no cargado)".into())
                ));
                ui.label(format!(
                    "Texto: {}",
                    self.controlador
                        .ruta_texto
                        .as_ref()
                        .map(|p| p.to_string_lossy())
                        .unwrap_or_else(|| "(no cargado)".into())
                ));
            });

            ui.separator();

            ui.collapsing("Resultados del análisis léxico", |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.monospace(&self.controlador.tabla_resultados);
                });
            });

            ui.separator();

            ui.collapsing("Estadísticas", |ui| {
                ui.monospace(&self.controlador.estadisticas);
            });

            ui.separator();

            ui.collapsing("Archivo tokens_salida.txt", |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.monospace(&self.controlador.salida_archivo);
                });
            });
        });
    }
}
