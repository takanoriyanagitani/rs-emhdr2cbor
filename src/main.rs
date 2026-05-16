use std::io;
use std::process::ExitCode;

use rs_emhdr2cbor::stdin2mail2parsed2stdout;

fn sub() -> Result<(), io::Error> {
    let lmt: u64 = 1048576;
    let mut buf: Vec<u8> = Vec::with_capacity(1048576);
    stdin2mail2parsed2stdout(&mut buf, lmt)?;
    Ok(())
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
