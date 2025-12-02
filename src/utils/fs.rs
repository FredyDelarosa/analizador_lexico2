use std::fs;
use std::path::Path;
use std::io;

pub fn read_to_string(path: &Path) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

pub fn read_lines(path: &Path) -> Result<Vec<String>, io::Error> {
    let contenido = fs::read_to_string(path)?;
    Ok(contenido
        .lines()
        .map(|l| l.trim().to_string())
        .collect())
}
