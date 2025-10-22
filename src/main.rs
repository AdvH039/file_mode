
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
#[derive(Copy, Debug, Clone)]
pub struct FdFlags(pub u32);

impl FdFlags {
    //#[inline]
    pub fn access_mode(self) -> u32 {
        self.0 & 0o3
    }
}

impl fmt::Display for FdFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self.access_mode() {
            0o0 => "r",
            0o1 => "w",
            0o2 => "rw",
            _   => "",
        };
        write!(f, "{s}")
    }
}

pub fn read_fd_flags_fast(pid: u32, fd: i32) -> io::Result<FdFlags> {
    let path = format!("/proc/{pid}/fdinfo/{fd}");
    let file = File::open(&path)?;
    let mut lines = BufReader::new(file).lines();

    
    let _first = lines
        .next()
        .expect("EOF before first line in fdinfo");
        

    let line = lines
        .next()
        .expect("EOF before flags line in fdinfo");
    let s = line.unwrap();
    let mut iter = s.split_whitespace();
    let _ = iter.next().expect("Expected 'flags:' key on flags line");
    let val  = iter.next().expect("Missing flags value on flags line");

    let flags = u32::from_str_radix(val, 8)
        .expect("Invalid octal flags value in fdinfo");
    Ok(FdFlags(flags))
}



fn main() -> io::Result<()> {
    // Usage: proc-fdinfo-flags <pid> <fd>
    let mut args = env::args().skip(1);
    let pid: u32 = args
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing <pid>"))?
        .parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("bad pid: {e}")))?;
    let fd: i32 = args
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing <fd>"))?
        .parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("bad fd: {e}")))?;

    let flags = read_fd_flags_fast(pid, fd)?;

    // Show different views
    println!("pid={pid} fd={fd}");
    println!("flags raw (octal):  0o{:o}", flags.0);
    println!("flags raw (decimal): {}", flags.0);
    println!("access (Display):   {}", flags); // prints r / w / rw / ""

    Ok(())
}
