use std::{
    fs::File,
    io::{Error, Read, Seek, SeekFrom},
};

fn main() {
    let buffer = read_file(10, 20);
    match buffer {
        Ok(val) => {
            let str = String::from_utf8(val);
            println!("{:?}", str);
        }
        Err(_) => {
            println!("Error: Doesn't work");
        }
    }
}

fn read_file(start: u64, count: usize) -> Result<Vec<u8>, Error> {
    let mut f = File::open("messages.txt")?;
    f.seek(SeekFrom::Start(start))?;
    let mut buf = vec![0; count];
    f.read_exact(&mut buf)?;
    Ok(buf)
}
