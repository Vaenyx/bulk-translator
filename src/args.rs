use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Translates single files or directories of files"
)]
pub struct Args {
    #[arg(short, long, help = "Input directory or file")]
    pub input: String,

    #[arg(
        short,
        long,
        help = "Output directory or file",
        default_value_t = String::from("out")
    )]
    pub out: String,

    #[arg(
        short,
        long,
        help = "Source language (language code)",
        default_value_t = String::new()
    )]
    pub src: String,

    #[arg(
        short,
        long,
        help = "Target language (language code)",
        default_value_t = String::from("en")
    )]
    pub target: String,

    #[arg(
        short,
        long,
        help = "Chunk size in bytes (warn: high chunk sizes may result in api errors)",
        default_value_t = 4000
    )]
    pub chunk_size: usize,

    #[arg(
        long,
        help = "Treat input (and output) as directories",
        default_value_t = false
    )]
    pub dir: bool,
}
