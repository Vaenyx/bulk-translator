use anyhow::Result;
use std::{collections::HashMap, fs, time::Duration};
use tokio::time::sleep;
use translators::{GoogleTranslator, Translator};

fn chunk_text(content: &str, max_bytes: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for line in content.lines() {
        let cleaned = line.replace(' ', " ");

        if cleaned.trim().is_empty() {
            continue;
        }

        let line_bytes = cleaned.len() + 1;

        if line_bytes > max_bytes {
            if !current.is_empty() {
                chunks.push(current.clone());
                current.clear();
            }

            let mut tmp = String::new();

            for ch in cleaned.chars() {
                if tmp.len() + ch.len_utf8() > max_bytes {
                    chunks.push(tmp.clone());
                    tmp.clear();
                }

                tmp.push(ch);
            }

            if !tmp.is_empty() {
                chunks.push(tmp);
            }

            continue;
        }

        if current.len() + line_bytes > max_bytes {
            chunks.push(current.clone());
            current.clear();
        }

        current.push_str(&cleaned);
        current.push('\n');
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    return chunks;
}

pub async fn translate_file(
    translator: &GoogleTranslator,
    path: &str,
    target_language: &str,
    source_language: &str,
    chunk_size: usize,
) -> Result<String> {
    let content = fs::read_to_string(path)?;

    let mut translated = String::new();

    let chunks = chunk_text(&content, chunk_size);

    let mut chunk_number = 1;
    for chunk in chunks.iter() {
        if chunk.trim().is_empty() {
            continue;
        }

        let mut translated_chunk = None;

        for attempt in 0..5 {
            match translator
                .translate_async(&chunk, source_language, target_language)
                .await
            {
                Ok(result) => {
                    translated_chunk = Some(result);
                    break;
                }
                Err(err) => {
                    println!("Translation attempt {} failed: {:?}", attempt + 1, err);
                    sleep(Duration::from_secs(2)).await;
                }
            }
        }

        let translated_chunk = translated_chunk
            .ok_or_else(|| anyhow::anyhow!("Failed translating chunk after 5 retries"))?;
        println!(
            "Translated chunk {}/{} of '{}'",
            chunk_number,
            chunks.len(),
            &path
        );
        translated.push_str(&translated_chunk);
        chunk_number += 1;
    }
    println!("Translated '{}'", &path);
    return Ok(translated);
}

pub async fn translate_dir(
    translator: &GoogleTranslator,
    path: &str,
    target_language: &str,
    source_language: &str,
    chunk_size: usize,
) -> Result<HashMap<String, String>> {
    let mut translated_files = HashMap::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();

        if !file_path.is_file() {
            continue;
        }

        let file_path_str = file_path.to_string_lossy().to_string();

        let translated = translate_file(
            translator,
            &file_path_str,
            target_language,
            source_language,
            chunk_size,
        )
        .await?;

        translated_files.insert(file_path_str, translated);
    }

    return Ok(translated_files);
}
