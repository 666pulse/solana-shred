use clap::Parser;
mod shred;

#[derive(Parser, Debug)]
#[clap(name = "solana-shred-decode")]
struct Args {
    /// Input file containing raw shreds (e.g. dump from blockstore)
    #[clap(short, long)]
    input: String,
}

fn main() {
    let args = Args::parse();
    match shred::decode_file(&args.input) {
        Ok(_) => (),
        Err(e) => eprintln!("Error: {e}"),
    }
}
