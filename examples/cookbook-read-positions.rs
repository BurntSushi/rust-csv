use std::{error::Error, io, process};

fn example() -> Result<(), Box<dyn Error>> {
    let mut reader = csv::Reader::from_reader(io::stdin());
    for result in reader.records() {
        let record = result?;
        let position = record.position().expect("a record position");
        println!(
            "{}: record {}, reader line {}, byte {}",
            &record[0],
            position.record(),
            position.line(),
            position.byte(),
        );
    }
    Ok(())
}

fn main() {
    if let Err(err) = example() {
        eprintln!("error running example: {}", err);
        process::exit(1);
    }
}
