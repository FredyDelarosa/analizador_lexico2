use regex::Regex;

pub fn tokenize_text(texto: &str) -> Vec<String> {
    let re = Regex::new(
        r"([a-záéíóúñü]{2,}(?:-[a-záéíóúñü]+)?)|([0-9]+(?:[.,][0-9]+)?)|[.,;:¿\?¡!]"
    ).unwrap();

    let mut tokens = Vec::new();

    for cap in re.captures_iter(texto) {
        if let Some(m) = cap.get(0) {
            tokens.push(m.as_str().to_string());
        }
    }

    tokens
}
