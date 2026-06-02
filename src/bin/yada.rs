use std::env;
use std::error::Error;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process;
use yada::builder::DoubleArrayBuilder;

fn main() {
    if let Err(error) = run() {
        eprintln!("yada: {}", error);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if args.len() == 1 && (args[0] == "-h" || args[0] == "--help") {
        print_usage(io::stdout())?;
        return Ok(());
    }
    if args.len() != 2 {
        print_usage(io::stderr())?;
        return Err("expected an input and an output path".into());
    }

    let stdin = io::stdin();
    let mut reader: Box<dyn BufRead> = if args[0] == OsStr::new("-") {
        Box::new(stdin.lock())
    } else {
        Box::new(BufReader::new(File::open(&args[0])?))
    };
    let dictionary = build_dictionary(&mut reader)?;

    let stdout = io::stdout();
    let mut writer: Box<dyn Write> = if args[1] == OsStr::new("-") {
        Box::new(stdout.lock())
    } else {
        Box::new(BufWriter::new(File::create(&args[1])?))
    };
    writer.write_all(&dictionary)?;
    writer.flush()?;
    Ok(())
}

fn print_usage<W: Write>(mut writer: W) -> io::Result<()> {
    writeln!(writer, "Usage: yada <word-list> <dictionary>")?;
    writeln!(writer)?;
    writeln!(
        writer,
        "Build a dictionary from a line-separated word list."
    )?;
    writeln!(writer, "Use - to read from stdin or write to stdout.")
}

fn build_dictionary<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut words = Vec::new();
    let mut line = Vec::new();

    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        }

        words.push((line.clone(), words.len() as u32));
    }

    if words.is_empty() {
        return Err("word list is empty".into());
    }

    words.sort_by(|left, right| left.0.cmp(&right.0));

    let keyset = words
        .iter()
        .map(|(word, value)| (word.as_slice(), *value))
        .collect::<Vec<_>>();
    DoubleArrayBuilder::build(&keyset).ok_or_else(|| "failed to build dictionary".into())
}

#[cfg(test)]
mod tests {
    use super::build_dictionary;
    use yada::DoubleArray;

    #[test]
    fn builds_dictionary_from_lines() {
        let dictionary = build_dictionary(&mut &b"banana\napple\napricot\n"[..]).unwrap();
        let da = DoubleArray::new(dictionary);

        assert_eq!(da.exact_match_search("banana"), Some(0));
        assert_eq!(da.exact_match_search("apple"), Some(1));
        assert_eq!(da.exact_match_search("apricot"), Some(2));
        assert_eq!(da.exact_match_search("orange"), None);
    }

    #[test]
    fn rejects_empty_word_list() {
        assert!(build_dictionary(&mut &b""[..]).is_err());
    }
}
