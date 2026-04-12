/// Representa los comandos que puede recibir el KVS
#[derive(Debug, PartialEq)]
pub enum Command {
    /// Asocia un valor a una clave. Si el valor es None, desasocia la clave
    Set(String, Option<String>),
    /// Obtiene el valor asociado a una clave
    Get(String),
    /// Devuelve la cantidad de claves con valor almacenadas
    Length,
    /// Persiste el estado actual y compacta el log
    Snapshot,
    /// Comando no reconocido
    Unknown,
    /// Faltan argumentos
    MissingArgument,
    /// Hay mas argumentos de los esperados
    ExtraArgument,
}

/// Toma el vector de argumentos y lo traduce a una comando valido
impl Command {
    pub fn translator(parts: Vec<String>) -> Self {
        let mut it = parts.into_iter();

        if let Some(cmd) = it.next() {
            match cmd.as_str() {
                "set" => Self::parse_set(&mut it),
                "get" => Self::parse_get(&mut it),
                "length" => {
                    if it.next().is_none() {
                        Command::Length
                    } else {
                        Command::ExtraArgument
                    }
                }
                "snapshot" => {
                    if it.next().is_none() {
                        Command::Snapshot
                    } else {
                        Command::ExtraArgument
                    }
                }
                _ => Command::Unknown,
            }
        } else {
            Command::MissingArgument
        }
    }

    fn parse_set(it: &mut impl Iterator<Item = String>) -> Self {
        match (it.next(), it.next(), it.next()) {
            (Some(k), Some(v), None) => Command::Set(k, Some(v)),
            (Some(k), None, _) => Command::Set(k, None),
            (None, _, _) => Command::MissingArgument,
            _ => Command::ExtraArgument,
        }
    }

    fn parse_get(it: &mut impl Iterator<Item = String>) -> Self {
        match (it.next(), it.next()) {
            (Some(k), None) => Command::Get(k),
            (None, _) => Command::MissingArgument,
            _ => Command::ExtraArgument,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        let mut result = Vec::new();
        for s in v {
            result.push(s.to_string());
        }
        result
    }

    #[test]
    fn translator_test_set_with_values() {
        let cmd = Command::translator(args(&["set", "user", "123"]));
        assert_eq!(
            cmd,
            Command::Set("user".to_string(), Some("123".to_string()))
        );
    }

    #[test]
    fn translator_test_set_with_spaces() {
        let cmd = Command::translator(args(&["set", "hola mundo", "chau mundo"]));
        assert_eq!(
            cmd,
            Command::Set("hola mundo".to_string(), Some("chau mundo".to_string()))
        );
    }

    #[test]
    fn translator_test_set_without_value() {
        let cmd = Command::translator(args(&["set", "user"]));
        assert_eq!(cmd, Command::Set("user".to_string(), None));
    }

    #[test]
    fn translator_test_get() {
        let cmd = Command::translator(args(&["get", "user"]));
        assert_eq!(cmd, Command::Get("user".to_string()));
    }

    #[test]
    fn translator_test_get_value_with_spaces() {
        let cmd = Command::translator(args(&["get", "hola mundo"]));
        assert_eq!(cmd, Command::Get("hola mundo".to_string()));
    }

    #[test]
    fn translator_test_length() {
        let cmd = Command::translator(args(&["length"]));
        assert_eq!(cmd, Command::Length);
    }

    #[test]
    fn translator_test_snapshot() {
        let cmd = Command::translator(args(&["snapshot"]));
        assert_eq!(cmd, Command::Snapshot);
    }

    #[test]
    fn translator_test_missing_argument_get() {
        let cmd = Command::translator(args(&["get"]));
        assert_eq!(cmd, Command::MissingArgument);
    }

    #[test]
    fn translator_test_missing_argument_set() {
        let cmd = Command::translator(args(&["set"]));
        assert_eq!(cmd, Command::MissingArgument);
    }

    #[test]
    fn translator_test_extra_argument_get() {
        let cmd = Command::translator(args(&["get", "a", "extra"]));
        assert_eq!(cmd, Command::ExtraArgument);
    }

    #[test]
    fn translator_test_extra_argument_set() {
        let cmd = Command::translator(args(&["set", "a", "b", "extra"]));
        assert_eq!(cmd, Command::ExtraArgument);
    }

    #[test]
    fn translator_test_extra_argument_length() {
        let cmd = Command::translator(args(&["length", "extra"]));
        assert_eq!(cmd, Command::ExtraArgument);
    }

    #[test]
    fn translator_test_extra_argument_snapshot() {
        let cmd = Command::translator(args(&["snapshot", "extra"]));
        assert_eq!(cmd, Command::ExtraArgument);
    }

    #[test]
    fn translator_test_unknown_command() {
        let cmd = Command::translator(args(&["delete", "user"]));
        assert_eq!(cmd, Command::Unknown);
    }
}
