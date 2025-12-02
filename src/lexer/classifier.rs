use regex::Regex;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub enum TokenTipo {
    PalabraValida,
    Puntuacion,
    Digito,
    ErrorOrtografico,
}

#[derive(Debug, Clone)]
pub struct TokenSalida {
    pub tipo: TokenTipo,
    pub lexema: String,
}

pub fn classify_tokens(tokens: &[String], dic: &HashSet<String>) -> Vec<TokenSalida> {
    let re_palabra = Regex::new(r"^[a-záéíóúñü]{2,}(?:-[a-záéíóúñü]+)?$").unwrap();
    let re_puntuacion = Regex::new(r"^[\.,;:¿\?¡!]$").unwrap();
    let re_digito = Regex::new(r"^[0-9]+(?:[.,][0-9]+)?$").unwrap();

    let mut salida = Vec::new();

    for t in tokens {
        if dic.contains(t) {
            salida.push(TokenSalida {
                tipo: TokenTipo::PalabraValida,
                lexema: t.clone(),
            });
            continue;
        }

        if re_puntuacion.is_match(t) {
            salida.push(TokenSalida {
                tipo: TokenTipo::Puntuacion,
                lexema: t.clone(),
            });
            continue;
        }

        if re_digito.is_match(t) {
            salida.push(TokenSalida {
                tipo: TokenTipo::Digito,
                lexema: t.clone(),
            });
            continue;
        }

        if re_palabra.is_match(t) {
            salida.push(TokenSalida {
                tipo: TokenTipo::ErrorOrtografico,
                lexema: t.clone(),
            });
            continue;
        }
        salida.push(TokenSalida {
            tipo: TokenTipo::ErrorOrtografico,
            lexema: t.clone(),
        });
    }

    salida
}
