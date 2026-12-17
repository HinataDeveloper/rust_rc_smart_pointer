// main.rs
// Date: Thu Dec 17 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Rc Smart Pointer
// Goal: Try to share Cons list by Box smart pointer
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

use crate::List::{Cons, Nil};

fn main() {
    println!("\n");

    let share_list = Box::new(Cons(5, Box::new(Cons(6, Box::new(Nil)))));

    // share_list was moved to the a
    let a = Cons(1, share_list);

    // encounter with compile time error
    let b = Cons(3, share_list);

    // encounter with compile time error
    let c = Cons(5, share_list);

    
    println!("\nThe End ...\n");
}

#[derive(Debug)]
enum List {
    Cons(i32, Box<Self>),
    Nil,
}
