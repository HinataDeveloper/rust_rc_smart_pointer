// main.rs
// Date: Thu Dec 24 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Rc smart pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.10-300.fc45.x86_64

// rustc 1.103.0-nightly (7e1da703d 2026-12-22)
// binary: rustc
// commit-hash: 7e1da703d5746375a7ec01669c778dc0e2246c35
// commit-date: 2026-12-22
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8

// cargo 1.103.0-nightly (27b02cce6 2026-12-18)
// release: 1.103.0-nightly
// commit-hash: 27b02cce6f8ff92dbf8656e555562a9f7af4c850
// commit-date: 2026-12-18
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::rc::Rc;

fn main() {
    println!("\n");

    let mut val_one = 55;
    let rc_one = Rc::new(val_one);
    let rc_two = Rc::clone(&rc_one);
    let rc_three = Rc::clone(&rc_one);

    println!("value of val_one is: {val_one}\n");

    println!("value of rc_one is: {rc_one}");
    println!("value of rc_two is: {rc_two}");
    println!("value of rc_three is: {rc_three}");

    println!("\nAdd 10 to val_one: ");
    val_one += 10;

    println!("value of val_one is: {val_one}\n");

    println!("value of rc_one is: {rc_one}");
    println!("value of rc_two is: {rc_two}");
    println!("value of rc_three is: {rc_three}");

    println!("\nThe End ...\n");
}
