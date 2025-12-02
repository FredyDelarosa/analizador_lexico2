use std::path::PathBuf;

use crate::lexer::{
    dictionary::load_dictionary,
    tokenizer::tokenize_text,
    classifier::{classify_tokens, TokenSalida, TokenTipo},
    output::write_tokens,
};

use rfd::FileDialog;
use crate::utils::fs::read_to_string;

pub struct ControladorGUI {
    pub ruta_diccionario: Option<PathBuf>,
    pub ruta_texto: Option<PathBuf>,

    pub diccionario_cargado: bool,
    pub texto_cargado: bool,

    pub resultados: Vec<TokenSalida>,
    pub tabla_resultados: String,
    pub estadisticas: String,
    pub salida_archivo: String,
}

impl ControladorGUI {
    pub fn new() -> Self {
        Self {
            ruta_diccionario: None,
            ruta_texto: None,

            diccionario_cargado: false,
            texto_cargado: false,

            resultados: Vec::new(),
            tabla_resultados: String::new(),
            estadisticas: "---".into(),
            salida_archivo: String::new(),
        }
    }

    pub fn cargar_diccionario(&mut self) {
        if let Some(path) = FileDialog::new()
            .add_filter("Diccionario", &["txt", "csv"])
            .pick_file()
        {
            self.ruta_diccionario = Some(path);
            self.diccionario_cargado = true;
        }
    }

    pub fn cargar_texto(&mut self) {
        if let Some(path) = FileDialog::new()
            .add_filter("Texto", &["txt"])
            .pick_file()
        {
            self.ruta_texto = Some(path);
            self.texto_cargado = true;
        }
    }

    pub fn analizar(&mut self) {
        self.resultados.clear();
        self.tabla_resultados.clear();
        self.estadisticas.clear();

        if !self.diccionario_cargado || !self.texto_cargado {
            self.tabla_resultados = "Debe cargar diccionario y texto.".into();
            return;
        }

        let dic_path = self.ruta_diccionario.as_ref().unwrap();
        let diccionario = match load_dictionary(dic_path) {
            Ok(d) => d,
            Err(_) => {
                self.tabla_resultados = "Error cargando diccionario.".into();
                return;
            }
        };

        let texto_path = self.ruta_texto.as_ref().unwrap();
        let texto = match read_to_string(texto_path) {
            Ok(t) => t.to_lowercase(),
            Err(_) => {
                self.tabla_resultados = "Error leyendo texto de entrada.".into();
                return;
            }
        };

        let tokens = tokenize_text(&texto);

        self.resultados = classify_tokens(&tokens, &diccionario);

        let mut tabla = String::from("TOKEN\tLEXEMA\n");
        for t in &self.resultados {
            let tipo = match t.tipo {
                TokenTipo::PalabraValida => "PALABRA_VALIDA",
                TokenTipo::Puntuacion => "PUNTUACION",
                TokenTipo::Digito => "DIGITO",
                TokenTipo::ErrorOrtografico => "ERROR_ORTOGRAFICO",
            };
            tabla.push_str(&format!("{}\t{}\n", tipo, t.lexema));
        }
        self.tabla_resultados = tabla;

        let total = self.resultados.len();
        let validas = self.resultados.iter().filter(|t| matches!(t.tipo, TokenTipo::PalabraValida)).count();
        let punts = self.resultados.iter().filter(|t| matches!(t.tipo, TokenTipo::Puntuacion)).count();
        let nums = self.resultados.iter().filter(|t| matches!(t.tipo, TokenTipo::Digito)).count();
        let errs = self.resultados.iter().filter(|t| matches!(t.tipo, TokenTipo::ErrorOrtografico)).count();

        self.estadisticas = format!(
            "Tokens analizados: {}\nPalabras válidas: {}\nPuntuación: {}\nNúmeros: {}\nErrores: {}",
            total, validas, punts, nums, errs
        );

        let _ = write_tokens("tokens_salida.txt", &self.resultados);

        if let Ok(contenido) = read_to_string(std::path::Path::new("tokens_salida.txt")) {
            self.salida_archivo = contenido;
        }
    }
}
