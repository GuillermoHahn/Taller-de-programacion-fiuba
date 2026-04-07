use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

/// Estructura principal de la KVS
#[derive(Debug)] // Use unwrap() para los test
pub struct Kvs {
    /// Representa los datos de mi kvs
    data: HashMap<String, String>,
    /// Archivo para guardar las operaciones de escritura
    log_file: File,
    /// Ruta de la Snapshot
    data_path: String,
    /// Ruta del log
    log_path: String,
}

impl Kvs {
    /// Crea una nueva instancia de la KVS
    pub fn new() -> io::Result<Self> {
        Self::with_files(".minikv.data", ".minikv.log")
    }

    /// Crear una KVS con ruta de archivos especificos
    pub fn with_files(data_path: &str, log_path: &str) -> io::Result<Self> {
        let mut data: HashMap<String, String> = HashMap::new();

        Self::load_data(data_path, &mut data)?;
        Self::load_log(log_path, &mut data)?;

        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)?;

        Ok(Self {
            data,
            log_file,
            data_path: data_path.to_string(),
            log_path: log_path.to_string(),
        })
    }

    /// Remplazar comillas por \\" y envolver todo con comillas
    fn quote(s: &str) -> String {
        let mut out = String::new();
        out.push('"');
        for c in s.chars() {
            if c == '"' {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    }

    /// Funcion para extraer un string entre comillas
    fn parse_quoted(s: &str) -> Option<(String, String)> {
        // Agrupamos variables para ahorrar líneas
        let (mut result, mut rest) = (String::new(), String::new());
        let (mut started, mut closed, mut escaped) = (false, false, false);

        for c in s.trim_start().chars() {
            if !started {
                if c == '"' {
                    started = true;
                } else {
                    return None;
                }
            } else if !closed {
                if escaped {
                    result.push(c);
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    closed = true;
                } else {
                    result.push(c);
                }
            } else {
                rest.push(c);
            }
        }
        (started && closed).then_some((result, rest))
    }

    /// Devuelve un error de datos invalidos con el mensaje dado
    fn error_datos(mensaje: &str) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, mensaje)
    }

    /// Parsea una linea del archivo de snapshot y devuelve (clave, valor)
    fn parse_data_line(line: &str) -> io::Result<(String, String)> {
        let Some((key, rest)) = Self::parse_quoted(line) else {
            return Err(Self::error_datos("ERROR: INVALID DATA FILE"));
        };

        let Some((val, remainder)) = Self::parse_quoted(&rest) else {
            return Err(Self::error_datos("ERROR: INVALID DATA FILE"));
        };

        if !remainder.trim().is_empty() {
            return Err(Self::error_datos("ERROR: INVALID DATA FILE"));
        }

        Ok((key, val))
    }

    /// Carga el archivo de snapshot al hashmap, falla si una linea no tiene el formato esperado
    fn load_data(path: &str, data: &mut HashMap<String, String>) -> io::Result<()> {
        if !Path::new(path).exists() {
            return Ok(());
        }
        let file = File::open(path)?;
        for line in BufReader::new(file).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let (key, val) = Self::parse_data_line(&line)?;
            data.insert(key, val);
        }
        Ok(())
    }

    /// Parsea una linea del archivo de log y aplica la operacion al mapa
    fn parse_log_line(line: &str, data: &mut HashMap<String, String>) -> io::Result<()> {
        let Some(rest_line) = line.strip_prefix("set ") else {
            return Err(Self::error_datos("ERROR: INVALID LOG FILE"));
        };

        let Some((key, rest_parsed)) = Self::parse_quoted(rest_line) else {
            return Err(Self::error_datos("ERROR: INVALID LOG FILE"));
        };

        if rest_parsed.trim().is_empty() {
            data.remove(&key);
            return Ok(());
        }

        Self::insert_log_value(key, &rest_parsed, data)
    }

    /// Extrae el valor de la parte restante de la linea e inserta en el mapa
    fn insert_log_value(
        key: String,
        rest_parsed: &str,
        data: &mut HashMap<String, String>,
    ) -> io::Result<()> {
        let Some((val, remainder)) = Self::parse_quoted(rest_parsed) else {
            return Err(Self::error_datos("ERROR: INVALID LOG FILE"));
        };

        if !remainder.trim().is_empty() {
            return Err(Self::error_datos("ERROR: INVALID LOG FILE"));
        }

        data.insert(key, val);
        Ok(())
    }

    /// Aplica el archivo de log sobre el hashmap. Falla si alguna linea es invalida.
    fn load_log(path: &str, data: &mut HashMap<String, String>) -> io::Result<()> {
        if !Path::new(path).exists() {
            return Ok(());
        }
        let file = File::open(path)?;
        for line in BufReader::new(file).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            Self::parse_log_line(&line, data)?;
        }
        Ok(())
    }

    /// Asocia una clave a un valor y registra la operacion en el log
    pub fn set(&mut self, key: String, value: String) -> io::Result<()> {
        writeln!(
            self.log_file,
            "set {} {}",
            Self::quote(&key),
            Self::quote(&value)
        )?;
        self.data.insert(key, value);
        Ok(())
    }

    /// Elimina la clave del mapa y registra la operacion en el log
    pub fn remove(&mut self, key: &str) -> io::Result<()> {
        writeln!(self.log_file, "set {}", Self::quote(key))?;
        self.data.remove(key);
        Ok(())
    }

    /// Devuelve el valor asociado a la clave
    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    /// Devuelve la cantidad de claves almacenadas
    pub fn length(&self) -> usize {
        self.data.len()
    }

    /// Persiste el estado actual en el archivo de snapshot y limpia el log
    pub fn snapshot(&mut self) -> io::Result<()> {
        let mut data_file = File::create(&self.data_path)?;
        for (k, v) in &self.data {
            writeln!(data_file, "{} {}", Self::quote(k), Self::quote(v))?;
        }
        File::create(&self.log_path)?;
        self.log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_test_set_and_get() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_1");
        let _ = std::fs::remove_file("test_log_1");

        let mut kvs = Kvs::with_files("test_data_1", "test_log_1")?;
        kvs.set("clave".to_string(), "valor".to_string())?;

        assert_eq!(kvs.get("clave"), Some(&"valor".to_string()));

        let _ = std::fs::remove_file("test_data_1");
        let _ = std::fs::remove_file("test_log_1");
        Ok(())
    }

    #[test]
    fn storage_test_set_and_get_with_spaces() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_5");
        let _ = std::fs::remove_file("test_log_5");

        let mut kvs = Kvs::with_files("test_data_5", "test_log_5")?;
        kvs.set("hola mundo".to_string(), "chau mundo".to_string())?;

        assert_eq!(kvs.get("hola mundo"), Some(&"chau mundo".to_string()));

        let _ = std::fs::remove_file("test_data_5");
        let _ = std::fs::remove_file("test_log_5");
        Ok(())
    }

    #[test]
    fn storage_test_set_and_get_with_escaped_quotes() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_6");
        let _ = std::fs::remove_file("test_log_6");

        let mut kvs = Kvs::with_files("test_data_6", "test_log_6")?;
        kvs.set("hola \" mundo".to_string(), "chau \" mundo".to_string())?;

        assert_eq!(kvs.get("hola \" mundo"), Some(&"chau \" mundo".to_string()));

        let _ = std::fs::remove_file("test_data_6");
        let _ = std::fs::remove_file("test_log_6");
        Ok(())
    }

    #[test]
    fn storage_test_remove() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_2");
        let _ = std::fs::remove_file("test_log_2");

        let mut kvs = Kvs::with_files("test_data_2", "test_log_2")?;
        kvs.set("clave".to_string(), "valor".to_string())?;
        kvs.remove("clave")?;

        assert_eq!(kvs.get("clave"), None);

        let _ = std::fs::remove_file("test_data_2");
        let _ = std::fs::remove_file("test_log_2");
        Ok(())
    }

    #[test]
    fn storage_test_length() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_3");
        let _ = std::fs::remove_file("test_log_3");

        let mut kvs = Kvs::with_files("test_data_3", "test_log_3")?;
        kvs.set("a".to_string(), "1".to_string())?;
        kvs.set("b".to_string(), "2".to_string())?;
        assert_eq!(kvs.length(), 2);

        kvs.remove("a")?;
        assert_eq!(kvs.length(), 1);

        let _ = std::fs::remove_file("test_data_3");
        let _ = std::fs::remove_file("test_log_3");
        Ok(())
    }

    #[test]
    fn storage_test_log_persists_across_reload() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_4");
        let _ = std::fs::remove_file("test_log_4");

        {
            let mut kvs = Kvs::with_files("test_data_4", "test_log_4")?;
            kvs.set("hola mundo".to_string(), "chau mundo".to_string())?;
        }

        let kvs = Kvs::with_files("test_data_4", "test_log_4")?;
        assert_eq!(kvs.get("hola mundo"), Some(&"chau mundo".to_string()));

        let _ = std::fs::remove_file("test_data_4");
        let _ = std::fs::remove_file("test_log_4");
        Ok(())
    }

    #[test]
    fn storage_test_quote_roundtrip() -> io::Result<()> {
        let original = "hola \" mundo";
        let quoted = Kvs::quote(original);

        match Kvs::parse_quoted(&quoted) {
            Some((parsed, _)) => assert_eq!(parsed, original),
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "El parseo falló en el test",
                ));
            }
        }
        Ok(())
    }

    #[test]
    fn storage_test_invalid_data_file_missing_value() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_inv1");
        let _ = std::fs::remove_file("test_log_inv1");

        std::fs::write("test_data_inv1", "\"k\"\n")?;

        let result = Kvs::with_files("test_data_inv1", "test_log_inv1");

        match result {
            Err(e) => assert_eq!(e.to_string(), "ERROR: INVALID DATA FILE"),
            Ok(_) => return Err(io::Error::other("Debería haber fallado")),
        }

        let _ = std::fs::remove_file("test_data_inv1");
        let _ = std::fs::remove_file("test_log_inv1");
        Ok(())
    }

    #[test]
    fn storage_test_invalid_log_file_bad_entry() -> io::Result<()> {
        let _ = std::fs::remove_file("test_data_inv2");
        let _ = std::fs::remove_file("test_log_inv2");

        std::fs::write("test_log_inv2", "get \"k\"\n")?;

        let result = Kvs::with_files("test_data_inv2", "test_log_inv2");

        match result {
            Err(e) => assert_eq!(e.to_string(), "ERROR: INVALID LOG FILE"),
            Ok(_) => return Err(io::Error::other("Debería haber fallado")),
        }

        let _ = std::fs::remove_file("test_data_inv2");
        let _ = std::fs::remove_file("test_log_inv2");
        Ok(())
    }
}
