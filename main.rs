use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        panic!("Expected 3 arguments: email, port, host");
    }
    let (email, port, host) = (&args[1], &args[2], &args[3]);

    let mut sock = TcpStream::connect((host.as_str(), port.parse::<u16>().unwrap())).unwrap();
    let mut reader = BufReader::new(sock.try_clone().unwrap());

    sock.write_all(format!("cs230 HELLO {}\n", email).as_bytes()).unwrap();

    let mut rl = String::new();
    reader.read_line(&mut rl).unwrap();
    print!("{}", rl);
}
