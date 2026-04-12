use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

const TIMEOUT_SECS: u64 = 5;

/// Punto de entrada
fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(addr) = args.get(1) else {
        println!("ERROR \"INVALID ARGS\"");
        return;
    };

    if let Err(e) = run_client(addr) {
        println!("{}", e);
    }
}

/// Establece la conexion y delega el control a process_stdin
fn run_client(addr: &str) -> Result<(), String> {
    let Ok(stream) = TcpStream::connect(addr) else {
        return Err("ERROR \"CLIENT SOCKET BINDING\"".to_string());
    };

    configure_timeouts(&stream)?;
    process_stdin(stream)
}

/// Configurar los timeout del socket a nivel SO
fn configure_timeouts(stream: &TcpStream) -> Result<(), String> {
    let timeout = Some(Duration::from_secs(TIMEOUT_SECS));
    if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
        return Err("ERROR \"CLIENT SOCKET BINDING\"".to_string());
    }
    Ok(())
}

/// Conecta al usario con el servidor
fn process_stdin(stream: TcpStream) -> Result<(), String> {
    let stdin = io::stdin();
    let mut input_reader = stdin.lock().lines();
    let mut server_reader = BufReader::new(stream);

    // Bucle de eventos
    while let Some(Ok(line)) = input_reader.next() {
        if line.trim().is_empty() {
            continue;
        }
        send_request(server_reader.get_mut(), &line)?;
        receive_response(&mut server_reader)?;
    }
    Ok(())
}

/// La linea del usuario se envia por el canal al servidor
fn send_request(stream: &mut TcpStream, line: &str) -> Result<(), String> {
    let request = format!("{}\n", line);
    if stream.write_all(request.as_bytes()).is_err() {
        return Err("ERROR \"CONNECTION CLOSED\"".to_string());
    }
    Ok(())
}

/// Escucha el canal y muestra el resultado por pantalla
fn receive_response(reader: &mut BufReader<TcpStream>) -> Result<(), String> {
    let mut response = String::new();
    match reader.read_line(&mut response) {
        Ok(0) => Err("ERROR \"CONNECTION CLOSED\"".to_string()),
        Ok(_) => {
            print!("{}", response);
            Ok(())
        }
        Err(e) => Err(format_read_error(e)),
    }
}

/// Traduce los errores a los errores de la minikv
fn format_read_error(e: io::Error) -> String {
    if e.kind() == io::ErrorKind::TimedOut || e.kind() == io::ErrorKind::WouldBlock {
        "ERROR \"TIMEOUT\"".to_string()
    } else {
        "ERROR \"CONNECTION CLOSED\"".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn test_format_timeout_error() {
        let err = Error::new(ErrorKind::TimedOut, "socket timeout");
        assert_eq!(format_read_error(err), "ERROR \"TIMEOUT\"");
    }

    #[test]
    fn test_format_connection_reset_error() {
        let err = Error::new(ErrorKind::ConnectionReset, "connection reset by peer");
        assert_eq!(format_read_error(err), "ERROR \"CONNECTION CLOSED\"");
    }
}
