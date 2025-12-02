use crate::lexer::classifier::{TokenSalida, TokenTipo};
use std::fs::File;
use std::io::{Write, Result};

pub fn write_tokens(path: &str, tokens: &[TokenSalida]) -> Result<()> {
    let mut f = File::create(path)?;

    writeln!(f, "TOKEN\tLEXEMA")?;

    for t in tokens {
        let tipo = match t.tipo {
            TokenTipo::PalabraValida => "PALABRA_VALIDA",
            TokenTipo::Puntuacion => "PUNTUACION",
            TokenTipo::Digito => "DIGITO",
            TokenTipo::ErrorOrtografico => "ERROR_ORTOGRAFICO",
        };

        writeln!(f, "{}\t{}", tipo, t.lexema)?;
    }

    Ok(())
}
