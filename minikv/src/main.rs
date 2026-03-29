mod commands;
mod executor;
mod storage;

use commands::Command;
use std::env;
use storage::Kvs;

/// Punto de entrada de la aplicacion
fn main() {
    let mut kvs = match Kvs::new() {
        Ok(store) => store,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let input: Vec<String> = env::args().skip(1).collect();

    if input.is_empty() {
        return;
    }
    let cmd = Command::translator(input);
    executor::execute(cmd, &mut kvs);
}
