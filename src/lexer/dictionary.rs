use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::path::Path;

pub fn load_dictionary(path: &Path) -> Result<HashSet<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut set = HashSet::new();

    let mut lines: Vec<String> = Vec::new();
    for line in reader.lines() {
        let mut l = line?;
        if l.starts_with('\u{feff}') {
            l = l.trim_start_matches('\u{feff}').to_string();
        }
        let trimmed = l.trim().to_string();
        if !trimmed.is_empty() {
            lines.push(trimmed);
        }
    }

    if lines.is_empty() {
        return Ok(set);
    }

    let any_comma = lines.iter().any(|l| l.contains(','));
    if !any_comma {
        for l in lines {
            set.insert(l.to_lowercase());
        }
        return Ok(set);
    }

    let mut candidate_counts: Vec<usize> = Vec::new();
    let mut parsed_rows: Vec<Vec<String>> = Vec::new();

    for l in &lines {
        let parts: Vec<String> = l.split(',').map(|s| s.trim().to_string()).collect();
        if parsed_rows.is_empty() {
            candidate_counts.resize(parts.len(), 0);
        } else if candidate_counts.len() < parts.len() {
            candidate_counts.resize(parts.len(), 0);
        }
        parsed_rows.push(parts);
    }

    for row in &parsed_rows {
        for (i, cell) in row.iter().enumerate() {
            if cell.chars().any(|c| c.is_alphabetic()) {
                candidate_counts[i] += 1;
            }
        }
    }

    let mut best_idx = 0usize;
    let mut best_count = 0usize;
    for (i, &cnt) in candidate_counts.iter().enumerate() {
        if cnt > best_count {
            best_count = cnt;
            best_idx = i;
        }
    }

    if best_count == 0 {
        if candidate_counts.len() >= 2 {
            best_idx = 1;
        } else {
            best_idx = 0;
        }
    }

    for row in parsed_rows {
        if best_idx < row.len() {
            let palabra = row[best_idx].trim();
            if !palabra.is_empty() {
                set.insert(palabra.to_lowercase());
            }
        }
    }

    Ok(set)
}
