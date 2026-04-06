use minikv::commands::Command;
use minikv::executor;
use minikv::storage::Kvs;
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const TIMEOUT: u64 = 30;

/// Punto de entrada del servidor
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("ERROR \"INVALID ARGS\"");
        return;
    }

    match init_db() {
        Ok(db) => {
            let shared_kvs = Arc::new(Mutex::new(db));
            if let Err(e) = run_server(&args[1], shared_kvs) {
                println!("{}", e);
            }
        }
        Err(e) => println!("{}", e),
    }
}

/// Inicializa la base de datos controlando los errores especificos
fn init_db() -> Result<Kvs, String> {
    match Kvs::new() {
        Ok(db) => Ok(db),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("DATA") {
                Err("ERROR \"INVALID DATA FILE\"".to_string())
            } else {
                Err("ERROR \"INVALID LOG FILE\"".to_string())
            }
        }
    }
}

/// Corre el loop de aceptacion de clientes
fn run_server(addr: &str, shared_kvs: Arc<Mutex<Kvs>>) -> Result<(), String> {
    let listener = match TcpListener::bind(addr) {
        Ok(l) => l,
        Err(_) => return Err("ERROR \"SERVER SOCKET BINDING\"".to_string()),
    };

    for stream in listener.incoming().flatten() {
        let kvs_clone = Arc::clone(&shared_kvs);
        thread::spawn(move || {
            handle_client(stream, kvs_clone);
        });
    }
    Ok(())
}

/// Maneja la conexion individual de un cliente
fn handle_client(stream: TcpStream, kvs: Arc<Mutex<Kvs>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(TIMEOUT)));

    // Le cedemos la propiedad del stream al BufReader directamente
    let mut reader = BufReader::new(stream);
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!("ERROR \"CONNECTION CLOSED\"");
                break;
            }
            Ok(_) => {
                if let Err(e) = process_resp(&line, &kvs, &mut reader) {
                    println!("{}", e);
                    break;
                }
            }
            Err(e) => {
                let is_timeout = e.kind() == std::io::ErrorKind::TimedOut;
                let msg = if is_timeout {
                    "TIMEOUT"
                } else {
                    "CONNECTION CLOSED"
                };
                println!("ERROR \"{}\"", msg);
                break;
            }
        }
    }
}

/// Procesa una linea, bloquea el Mutex y responde al socket
fn process_resp(
    line: &str,
    kvs: &Arc<Mutex<Kvs>>,
    reader: &mut BufReader<TcpStream>,
) -> Result<(), String> {
    let input: Vec<String> = line.split_whitespace().map(String::from).collect();
    if input.is_empty() {
        return Ok(());
    }

    let cmd = Command::translator(input);
    let response = match kvs.lock() {
        Ok(mut lock) => executor::execute(cmd, &mut lock),
        Err(_) => return Err("ERROR \"CONNECTION CLOSED\"".to_string()),
    };

    // Extraemos el stream mutable interno del BufReader para escribir
    if reader.get_mut().write_all(response.as_bytes()).is_err() {
        return Err("ERROR \"CONNECTION CLOSED\"".to_string());
    }
    Ok(())
}
