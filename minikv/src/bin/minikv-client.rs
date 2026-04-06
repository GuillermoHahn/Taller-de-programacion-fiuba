use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

const TIMEOUT_SECS: u64 = 5;

/// Punto de entrada del cliente
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("ERROR \"INVALID ARGS\"");
        return;
    }

    if let Err(e) = run_client(&args[1]) {
        println!("{}", e);
    }
}

/// Establece la conexion y comienza a procesar comandos
fn run_client(addr: &str) -> Result<(), String> {
    let stream = match TcpStream::connect(addr) {
        Ok(s) => s,
        Err(_) => return Err("ERROR \"CLIENT SOCKET BINDING\"".to_string()),
    };

    configure_timeouts(&stream)?;

    // Le pasamos la propiedad completa de 'stream'
    process_stdin(stream)
}

/// Configura los tiempos de espera del socket para evitar bloqueos
fn configure_timeouts(stream: &TcpStream) -> Result<(), String> {
    let timeout = Some(Duration::from_secs(TIMEOUT_SECS));
    if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
        return Err("ERROR \"CLIENT SOCKET BINDING\"".to_string());
    }
    Ok(())
}

/// Lee comandos de la consola de forma interactiva
fn process_stdin(stream: TcpStream) -> Result<(), String> {
    let stdin = io::stdin();
    let mut input_reader = stdin.lock().lines();

    // El BufReader ahora es el dueño absoluto del socket
    let mut server_reader = BufReader::new(stream);

    while let Some(Ok(line)) = input_reader.next() {
        if line.trim().is_empty() {
            continue;
        }
        send_receive(&mut server_reader, &line)?;
    }
    Ok(())
}

/// Envia el comando al servidor y espera su respuesta
fn send_receive(server_reader: &mut BufReader<TcpStream>, line: &str) -> Result<(), String> {
    let request = format!("{}\n", line);

    // Accedemos temporalmente al socket subyacente para enviar los bytes
    if server_reader
        .get_mut()
        .write_all(request.as_bytes())
        .is_err()
    {
        return Err("ERROR \"CONNECTION CLOSED\"".to_string());
    }

    let mut response = String::new();
    match server_reader.read_line(&mut response) {
        Ok(0) => Err("ERROR \"CONNECTION CLOSED\"".to_string()),
        Ok(_) => {
            print!("{}", response);
            Ok(())
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::TimedOut || e.kind() == io::ErrorKind::WouldBlock {
                Err("ERROR \"TIMEOUT\"".to_string())
            } else {
                Err("ERROR \"CONNECTION CLOSED\"".to_string())
            }
        }
    }
}
