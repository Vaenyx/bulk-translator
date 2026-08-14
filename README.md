# bulk-translator

A small Rust command-line tool for translating text files in bulk using Google Translate.

It can translate either a single file or all files directly inside a directory, splits larger inputs into configurable chunks, retries failed translations, and writes the translated result to a file or output directory.

## Features

- Translate a single text file
- Translate all files directly inside a directory
- Automatic source-language detection by default
- Configurable source and target languages
- Configurable translation chunk size
- Automatic retry on failed translation requests
- Keeps the original filenames when translating a directory
- Async translation using Tokio

## Requirements

- A Rust toolchain with Rust 2024 edition support
- Internet access for translation requests

No Google API key is configured by this project; translation is handled through the [`translators`](https://crates.io/crates/translators) crate.

## Installation

Clone the repository and build it with Cargo:

```bash
git clone <repository-url>
cd bulk-translator
cargo build --release
```

The compiled executable will be available at:

```text
target/release/bulk-translator
```

You can also run the project directly through Cargo:

```bash
cargo run -- --input input.txt --out translated.txt
```

## Usage

```text
bulk-translator [OPTIONS] --input <INPUT>
```

### Options

| Option | Short | Default | Description |
| --- | --- | --- | --- |
| `--input <INPUT>` | `-i` | required | Input file or directory |
| `--out <OUT>` | `-o` | `out` | Output file or directory |
| `--src <SRC>` | `-s` | empty | Source-language code. Empty uses automatic source-language detection |
| `--target <TARGET>` | `-t` | `en` | Target-language code |
| `--chunk-size <BYTES>` | `-c` | `4000` | Maximum translation chunk size in bytes |
| `--dir` | | `false` | Treat the input and output paths as directories |
| `--help` | `-h` | | Show command help |
| `--version` | `-V` | | Show the application version |

## Examples

### Translate a single file to English

English is the default target language, so only the input file is required:

```bash
cargo run -- --input input.txt --out translated.txt
```

Equivalent using short options:

```bash
cargo run -- -i input.txt -o translated.txt
```

### Translate a file to German

```bash
cargo run -- -i input.txt -o translated.txt --target de
```

### Specify the source language

For example, translate German text to English:

```bash
cargo run -- -i input.txt -o translated.txt --src de --target en
```

If `--src` is omitted, the source language is left empty so the translation backend can detect it automatically.

### Translate a directory

Use `--dir` when the input path is a directory:

```bash
cargo run -- \
  --input ./texts \
  --out ./translated \
  --target en \
  --dir
```

Each file directly inside `./texts` is translated and written to `./translated` with the same filename.

For example:

```text
texts/
├── chapter-1.txt
├── chapter-2.txt
└── notes.txt
```

becomes:

```text
translated/
├── chapter-1.txt
├── chapter-2.txt
└── notes.txt
```

Directory processing is **not recursive**. Subdirectories are skipped.

### Change the chunk size

The default chunk size is `4000` bytes:

```bash
cargo run -- -i input.txt -o translated.txt --chunk-size 3000
```

Smaller chunks can be useful if the translation service rejects larger requests. Very large values may cause translation errors.

## Defaults

Running:

```bash
cargo run -- -i input.txt
```

uses these defaults:

```text
output:      out
source:      automatic / empty source code
target:      en
chunk size:  4000 bytes
directory:   false
```

In single-file mode, `out` is treated as a **file path**. This means the command above creates a file named `out`, not a directory.

In directory mode, `out` is treated as an **output directory**:

```bash
cargo run -- -i ./texts --dir
```

This reads files from `./texts` and writes their translations into `./out`.

## How it works

For each input file, the application:

1. Reads the complete file as UTF-8 text.
2. Splits the text into chunks up to `--chunk-size` bytes.
3. Sends each chunk to Google Translate sequentially.
4. Retries a failed chunk up to 5 times.
5. Waits 2 seconds between failed attempts.
6. Combines the translated chunks.
7. Writes the result to the requested output path.

Progress is printed to the terminal while translation is running, for example:

```text
Translated chunk 1/4 of 'input.txt'
Translated chunk 2/4 of 'input.txt'
Translated chunk 3/4 of 'input.txt'
Translated chunk 4/4 of 'input.txt'
Translated 'input.txt'
```

## Important behavior

### Existing output is removed first

Before translation starts, the application removes the path specified by `--out` if it already exists.

For a file output, the existing file is deleted. For directory mode, the existing output directory and all of its contents are deleted recursively.

**Make sure `--out` does not point to anything you want to keep.**

For example:

```bash
cargo run -- -i ./texts --out ./translated --dir
```

will remove the existing `./translated` directory before creating the new translated output.

### Input must be text

Files are read using Rust's `read_to_string`, so they must contain valid UTF-8 text. Binary files and non-UTF-8 files will fail to load.

Directory mode does not filter by file extension. Every regular file directly inside the input directory is treated as a text file.

### Empty lines are removed

During chunking, empty or whitespace-only lines are skipped. The translated output therefore does not necessarily preserve the exact original whitespace or formatting.

This tool is best suited for plain-text content where exact formatting preservation is not required.

## Language codes

Use language codes such as:

```text
en  English
de  German
fr  French
es  Spanish
it  Italian
ja  Japanese
ko  Korean
zh  Chinese
```

Example:

```bash
cargo run -- -i german.txt -o english.txt --src de --target en
```

Support for individual language codes depends on the translation backend.

## Error handling

A translation request is retried up to 5 times. After each failed attempt, the error is printed and the program waits 2 seconds before trying again.

If all 5 attempts fail, the program exits with an error similar to:

```text
Failed translating chunk after 5 retries
```

File-system errors, invalid paths, invalid UTF-8 input, and write failures are also returned as errors.

## Project structure

```text
src/
├── args.rs         CLI argument definitions and defaults
├── main.rs         Application entry point
├── save_helper.rs  Output cleanup and file writing
└── translate.rs    Chunking and translation logic
```

## Development

Run the application during development:

```bash
cargo run -- --input input.txt --out translated.txt
```

Check the project:

```bash
cargo check
```

Build an optimized release binary:

```bash
cargo build --release
```

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
