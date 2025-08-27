// Imports the gzip encoder type that writes compressed bytes to something implementing Write
use flate2::write::GzEncoder;
// Compression enum for choosing compression level.
use flate2::Compression;
// gives an iterator over CLI args.
//use std::env::args;
use std::env;
// opens/creates files.
use std::fs::File;
// efficiently copies all bytes from a reader to a writer.
//use std::io::copy;
// adds buffering around a reader (improves I/O performance).
//use std::io::BufReader;
use std::io::{copy, BufReader};
// is a monotonic timer for measuring elapsed time.
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // collect argument once 
    let args = env::args().collect::<Vec<_>>();

    // Checks there are exactly 3 arguments total: program name + source + target.
    // in rust Because the program expects exactly 2 arguments (source and target), but since the program name is always there, the length must be 3.
    if args.len() != 3 {
        eprintln!("Usage: {} <source> <target>", args[0]);
        std::process::exit(1);
    }

    let source = &args[1];
    let target: &String = &args[2];

    // Opens the source file given as the 1st CLI arg (nth(1))
    // Wraps it in a BufReader for faster reading.
    let mut input = BufReader::new(File::open(source)?);

    // Creates the target file from the 2nd CLI arg (nth(2)).
    let output = File::create(format!("{}.gz", target))?;

    // Builds a gzip encoder that writes compressed bytes into output.
    // Compression::default() gives a balanced level. You could use Compression::fast() or Compression::best().
    let mut encoder = GzEncoder::new(output, Compression::default());

    // starts a timer
    let start = Instant::now();

    // Reads all bytes from input and writes them (compressed) to encoder.
    // Returns the number of bytes copied (u64)
    copy(&mut input, &mut encoder).unwrap();

    // Flushes the encoder and returns the inner writer (the File) so you can query metadata
    let output = encoder.finish()?;

    println!(
        "Source len: {:?}",
        // input.get_ref() gets &File inside BufReader.
        // metadata().len() returns the file size in bytes of the source.
        input.get_ref().metadata()?.len()
    );

    // Gets the size of the compressed file.
    println!("Target len: {:?}", output.metadata()?.len());

    //Prints the total time taken.
    println!("Elapsed: {:?}", start.elapsed());
    Ok(())
}
