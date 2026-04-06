use crate::{commands::Command, storage::Kvs};

/// Ejecuta el comando y devuelve la respuesta en formato texto
pub fn execute(cmd: Command, kvs: &mut Kvs) -> String {
    match cmd {
        Command::Set(k, Some(v)) => exec_set(k, v, kvs),
        Command::Set(k, None) => exec_remove(k, kvs),
        Command::Get(k) => exec_get(k, kvs),
        Command::Length => format!("{}\n", kvs.length()),
        Command::Snapshot => exec_snapshot(kvs),
        Command::Unknown => "ERROR \"UNKNOWN COMMAND\"\n".to_string(),
        Command::MissingArgument => "ERROR \"MISSING ARGUMENT\"\n".to_string(),
        Command::ExtraArgument => "ERROR \"EXTRA ARGUMENT\"\n".to_string(),
    }
}

/// Maneja la ejecucion del comando Set
fn exec_set(k: String, v: String, kvs: &mut Kvs) -> String {
    match kvs.set(k, v) {
        Ok(_) => "OK\n".to_string(),
        Err(_) => "ERROR \"INTERNAL\"\n".to_string(),
    }
}

/// Maneja la ejecucion de eliminar un valor
fn exec_remove(k: String, kvs: &mut Kvs) -> String {
    match kvs.remove(&k) {
        Ok(_) => "OK\n".to_string(),
        Err(_) => "ERROR \"INTERNAL\"\n".to_string(),
    }
}

/// Maneja la ejecucion del comando Get
fn exec_get(k: String, kvs: &mut Kvs) -> String {
    match kvs.get(&k) {
        Some(value) => format!("{}\n", value),
        None => "ERROR \"NOT FOUND\"\n".to_string(),
    }
}

/// Maneja la ejecucion del comando Snapshot
fn exec_snapshot(kvs: &mut Kvs) -> String {
    match kvs.snapshot() {
        Ok(_) => "OK\n".to_string(),
        Err(_) => "ERROR \"INTERNAL\"\n".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execute_test_set_with_value() -> std::io::Result<()> {
        let _ = std::fs::remove_file("exec_data_1");
        let _ = std::fs::remove_file("exec_log_1");

        let mut kvs = Kvs::with_files("exec_data_1", "exec_log_1")?;
        let cmd = Command::Set("key".to_string(), Some("val".to_string()));
        execute(cmd, &mut kvs);

        assert_eq!(kvs.get("key"), Some(&"val".to_string()));

        let _ = std::fs::remove_file("exec_data_1");
        let _ = std::fs::remove_file("exec_log_1");
        Ok(())
    }

    #[test]
    fn execute_test_set_with_spaces() -> std::io::Result<()> {
        let _ = std::fs::remove_file("exec_data_5");
        let _ = std::fs::remove_file("exec_log_5");

        let mut kvs = Kvs::with_files("exec_data_5", "exec_log_5")?;
        let cmd = Command::Set("hola mundo".to_string(), Some("chau mundo".to_string()));
        execute(cmd, &mut kvs);

        assert_eq!(kvs.get("hola mundo"), Some(&"chau mundo".to_string()));

        let _ = std::fs::remove_file("exec_data_5");
        let _ = std::fs::remove_file("exec_log_5");
        Ok(())
    }

    #[test]
    fn execute_test_set_without_value() -> std::io::Result<()> {
        let _ = std::fs::remove_file("exec_data_2");
        let _ = std::fs::remove_file("exec_log_2");

        let mut kvs = Kvs::with_files("exec_data_2", "exec_log_2")?;
        kvs.set("key".to_string(), "val".to_string())?;

        let cmd = Command::Set("key".to_string(), None);
        execute(cmd, &mut kvs);

        assert_eq!(kvs.get("key"), None);

        let _ = std::fs::remove_file("exec_data_2");
        let _ = std::fs::remove_file("exec_log_2");
        Ok(())
    }

    #[test]
    fn execute_test_get_not_found() -> std::io::Result<()> {
        let _ = std::fs::remove_file("exec_data_3");
        let _ = std::fs::remove_file("exec_log_3");

        let mut kvs = Kvs::with_files("exec_data_3", "exec_log_3")?;
        let cmd = Command::Get("nope".to_string());
        execute(cmd, &mut kvs);

        assert_eq!(kvs.get("nope"), None);

        let _ = std::fs::remove_file("exec_data_3");
        let _ = std::fs::remove_file("exec_log_3");
        Ok(())
    }

    #[test]
    fn execute_test_snapshot() -> std::io::Result<()> {
        let _ = std::fs::remove_file("exec_data_4");
        let _ = std::fs::remove_file("exec_log_4");

        let mut kvs = Kvs::with_files("exec_data_4", "exec_log_4")?;
        kvs.set("k".to_string(), "v".to_string())?;

        let cmd = Command::Snapshot;
        execute(cmd, &mut kvs);

        assert_eq!(kvs.get("k"), Some(&"v".to_string()));

        let _ = std::fs::remove_file("exec_data_4");
        let _ = std::fs::remove_file("exec_log_4");
        Ok(())
    }
}
