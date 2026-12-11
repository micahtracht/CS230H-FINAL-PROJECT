use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz";

fn shift(letter: char, s: i32) -> char {
    let pos = ALPHABET.find(letter).unwrap() as i32;
    ALPHABET.as_bytes()[(pos - s).rem_euclid(26) as usize] as char
}

fn solve_caesar(msg: &str, k: &str) -> String {
    let s: i32 = k.parse().unwrap();
    let mut res = String::new();

    for c in msg.chars() {
        if ALPHABET.contains(c) {
            res.push(shift(c, s));
        } else {
            res.push(c);
        }
    }
    res
}

fn solve_viginere(msg: &str, k: &str) -> String {
    let mut res = String::new();
    let mut kidx = 0;

    for c in msg.chars() {
        if ALPHABET.contains(c) {
            let s = ALPHABET.find(k.as_bytes()[kidx] as char).unwrap() as i32;
            let pos = ALPHABET.find(c).unwrap() as i32;
            res.push(ALPHABET.as_bytes()[(pos - s).rem_euclid(26) as usize] as char);
            kidx += 1;
        } else {
            res.push(c);
        }
    }

    res
}

fn solve_substitution(msg: &str, k: &str) -> String {
    let mut res = String::new();

    for c in msg.chars() {
        if ALPHABET.contains(c) {
            let pos = k.find(c).unwrap();
            res.push(ALPHABET.as_bytes()[pos] as char);
        } else {
            res.push(c);
        }
    }
    res
}

fn decode(cipher: &str, key: &str, msg: &str) -> String {
    if cipher == "caesar" {
        return solve_caesar(msg, key);
    }
    if ["vignere", "vigenere"].contains(&cipher) {
        return solve_viginere(msg, key);
    }
    if cipher == "substitution" {
        return solve_substitution(msg, key);
    }
    panic!("Invalid cipher");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        panic!("Expected 3 arguments: email, port, host");
    }
    let (email, port, host) = (&args[1], &args[2], &args[3]);

    let mut sock = TcpStream::connect((host.as_str(), port.parse::<u16>().unwrap())).unwrap();
    let mut reader = BufReader::new(sock.try_clone().unwrap());

    sock.write_all(format!("cs230 HELLO {}\n", email).as_bytes()).unwrap();

    loop {
        let mut rl = String::new();
        reader.read_line(&mut rl).unwrap();
        if rl == "" {
            panic!("Server disconnected before sending the flag.");
        }

        let line = rl.trim_end_matches(['\r', '\n']);
        let toks: Vec<&str> = line.splitn(5, ' ').collect();
        if toks.len() == 3 && toks[0] == "cs230" && toks[2] == "BYE" {
            println!("{}", line);
            return; // toks[1] is the flag
        }

        if toks.len() != 5 || toks[0] != "cs230" || toks[1] != "STATUS" {
            panic!("Got an unexpected server message.");
        }

        let (c, k, msg) = (toks[2], toks[3], toks[4]);
        let ans = decode(c, k, msg);

        sock.write_all(format!("cs230 {}\n", ans).as_bytes()).unwrap();
    }
}