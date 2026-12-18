// main.rs
// Date: Fri Dec 18 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Rc Smart Pointer
// Goal: Getting reference count from Rc smart pointer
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

    let val = Rc::new(5);

    let val_one = Rc::clone(&val);
    let val_two = Rc::clone(&val);
    let val_three = Rc::clone(&val);

    println!(
        "reference count (val_one)   is: {}",
        Rc::strong_count(&val_one)
    );
    println!(
        "reference count (val_two)   is: {}",
        Rc::strong_count(&val_two)
    );
    println!(
        "reference count (val_three) is: {}",
        Rc::strong_count(&val_three)
    );

    println!("reference count (val)       is: {}", Rc::strong_count(&val));

    println!("\nThe End ...\n");
}
