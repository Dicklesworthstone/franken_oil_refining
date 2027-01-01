//! Check RFC 3161 time stamps over the bytes of a file (BD-049).
//!
//! ```text
//! time_stamps LIST   for each line `ROOT<TAB>BODY<TAB>TOKEN` of LIST, a line `ISSUED<TAB>ACCURACY` or `-<TAB>REASON`
//! ```
//!
//! ROOT is the SHA-256 digest of the public key at which the authority's certificates have to end, in hexadecimal. ISSUED and
//! ACCURACY are in nanoseconds; an accuracy that the token does not say is `-`. Exit: 0 once every line has its answer, 1
//! if a file cannot be read. `scripts/forecast/compare_time_stamp_verifiers.py` holds the answers to those of `openssl ts`.

use forl_ingest::check_time_stamp;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let list = std::env::args().nth(1).ok_or("time_stamps LIST")?;
    for line in fs::read_to_string(list)?.lines() {
        let [root, body, token] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!("not ROOT, BODY and TOKEN: {line}").into());
        };
        match check_time_stamp(&fs::read(token)?, &fs::read(body)?, root.parse()?) {
            Ok(stamp) => {
                let accuracy = stamp.accuracy.map_or("-".to_owned(), |ns| ns.0.to_string());
                println!("{}\t{accuracy}", stamp.issued.0);
            }
            Err(no) => println!("-\t{no}"),
        }
    }
    Ok(())
}
