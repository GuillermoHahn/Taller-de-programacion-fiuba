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
/// Punto de entrada
fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(addr) = args.get(1) else {
        println!("ERROR \"INVALID ARGS\"");
        return;
    };
    // inicia la kvs y arranca el server
    match init_db() {
        Ok(db) => {
            let shared_kvs = Arc::new(Mutex::new(db));
            if let Err(e) = run_server(addr, shared_kvs) {
                println!("{}", e);
            }
        }
        Err(e) => println!("{}", e),
    }
}

/// Crea la base de datos compartida
fn init_db() -> Result<Kvs, String> {
    match Kvs::new() {
        Ok(db) => Ok(db),
        Err(e) => {
            if e.to_string().contains("DATA") {
                Err("ERROR \"INVALID DATA FILE\"".to_string())
            } else {
                Err("ERROR \"INVALID LOG FILE\"".to_string())
            }
        }
    }
}

/// Habilita un socket y crea un hilo para cada cliente
fn run_server(addr: &str, shared_kvs: Arc<Mutex<Kvs>>) -> Result<(), String> {
    let Ok(listener) = TcpListener::bind(addr) else {
        return Err("ERROR \"SERVER SOCKET BINDING\"".to_string());
    };

    for stream in listener.incoming().flatten() {
        let kvs_clone = Arc::clone(&shared_kvs);
        thread::spawn(move || {
            handle_client(stream, kvs_clone);
        });
    }
    Ok(())
}

/// Bucle para gestionar a un cliente
fn handle_client(stream: TcpStream, kvs: Arc<Mutex<Kvs>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(TIMEOUT)));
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
                handle_read_err(e);
                break;
            }
        }
    }
}

/// Traduce el error I/O a los errores de nuestra minikvs
fn handle_read_err(e: std::io::Error) {
    let is_timeout = e.kind() == std::io::ErrorKind::TimedOut;
    let msg = if is_timeout {
        "TIMEOUT"
    } else {
        "CONNECTION CLOSED"
    };
    println!("ERROR \"{}\"", msg);
}

/// Lee una linea del cliente y la separa en palabras(respeta comillas y escapes)
fn parse_input(line: &str) -> Vec<String> {
    let (mut result, mut current) = (Vec::new(), String::new());
    let (mut in_quotes, mut escaped, mut has_chars) = (false, false, false);

    for c in line.trim().chars() {
        if escaped {
            current.push(c);
            has_chars = true;
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            in_quotes = !in_quotes;
            has_chars = true;
        } else if c.is_whitespace() && !in_quotes {
            if has_chars {
                result.push(current.clone());
                current.clear();
                has_chars = false;
            }
        } else {
            current.push(c);
            has_chars = true;
        }
    }
    if has_chars {
        result.push(current);
    }
    result
}

/// Traduce el comando, bloque la kvs(pide el lock) y responde al cliente
fn process_resp(
    line: &str,
    kvs: &Arc<Mutex<Kvs>>,
    reader: &mut BufReader<TcpStream>,
) -> Result<(), String> {
    let input = parse_input(line);
    if input.is_empty() {
        return Ok(());
    }

    let cmd = Command::translator(input);
    let Ok(mut lock) = kvs.lock() else {
        return Err("ERROR \"CONNECTION CLOSED\"".to_string());
    };

    let response = executor::execute(cmd, &mut lock);
    if reader.get_mut().write_all(response.as_bytes()).is_err() {
        return Err("ERROR \"CONNECTION CLOSED\"".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_command() {
        let res = parse_input("set clave valor");
        assert_eq!(res, vec!["set", "clave", "valor"]);
    }

    #[test]
    fn test_parse_with_quotes_and_spaces() {
        let res = parse_input("set \"mi clave\" \"mi valor\"");
        assert_eq!(res, vec!["set", "mi clave", "mi valor"]);
    }

    #[test]
    fn test_parse_with_escaped_quotes() {
        let res = parse_input("set clave \"valor \\\"adentro\\\"\"");
        assert_eq!(res, vec!["set", "clave", "valor \"adentro\""]);
    }

    #[test]
    fn test_parse_empty_string() {
        let res = parse_input("set clave \"\"");
        assert_eq!(res, vec!["set", "clave", ""]);
    }
}
