// main.rs
// Date: Thu Dec 17 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Rc Smart Pointer
// Goal: Using Rc smart pointer for creating numbers
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (09a4ad6b6 2026-12-16)
// binary: rustc
// commit-hash: 09a4ad6b65feb4e363c5625faf96a1e53db026b5
// commit-date: 2026-12-16
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.8

// cargo 1.102.0-nightly (7eba9fe95 2026-12-11)
// release: 1.102.0-nightly
// commit-hash: 7eba9fe95aa9abbde5f1b15cdb27cc7e7e8d6e4e
// commit-date: 2026-12-11
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::rc::Rc;

fn main() {
    println!("\n");

    let x: i32 = 71;
    let y: i32 = 93;
    let z: i32 = 79;

    let number_one: Rc<i32> = Rc::new(x);
    let number_two: Rc<i32> = Rc::new(y);
    let number_three: Rc<i32> = Rc::new(z);

    let result_one = *number_one + *number_two - *number_three;
    println!("value of result_one is: {result_one}");
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    let number_four: Rc<i32> = Rc::new(*number_one + 13);
    let number_five: Rc<i32> = Rc::new(*number_two + 17);
    let number_six: Rc<i32> = Rc::new(*number_three + 19);

    let result_two =
        *number_one + *number_two - *number_three + *number_four + *number_five - *number_six;
    println!("value of result_two is: {result_two}");
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    println!("\nThe End ...\n");
}
