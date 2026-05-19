use anyhow::Result;
use clap::Parser;
use translators::GoogleTranslator;

mod args;
mod save_helper;
mod translate;

#[tokio::main]
async fn main() -> Result<()> {
    let args = args::Args::parse();

    let translator = GoogleTranslator::default();

    save_helper::remove_path(&args.out)?;

    if args.dir {
        let map = translate::translate_dir(
            &translator,
            &args.input,
            &args.target,
            &args.src,
            args.chunk_size,
        )
        .await?;
        save_helper::save_dir(&map, &args.out)?;
    } else {
        let content = translate::translate_file(
            &translator,
            &args.input,
            &args.target,
            &args.src,
            args.chunk_size,
        )
        .await?;
        save_helper::save_singlefile(&content, &args.out)?;
    }

    return Ok(());
}
