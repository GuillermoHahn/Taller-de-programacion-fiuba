use crate::{commands::Command, storage::Kvs};

/// Ejecuta el comando real en la KVS y devuelve el resultado en texto
pub fn execute(cmd: Command, kvs: &mut Kvs) -> String {
    match cmd {
        Command::Set(k, Some(v)) => exec_set(kvs, k, v),
        Command::Set(k, None) => exec_remove(kvs, &k),
        Command::Get(k) => exec_get(kvs, &k),
        Command::Length => format!("{}\n", kvs.length()),
        Command::Snapshot => exec_snap(kvs),
        Command::Unknown => "ERROR \"UNKNOWN COMMAND\"\n".to_string(),
        Command::MissingArgument => "ERROR \"MISSING ARGUMENT\"\n".to_string(),
        Command::ExtraArgument => "ERROR \"EXTRA ARGUMENT\"\n".to_string(),
    }
}

fn exec_set(kvs: &mut Kvs, k: String, v: String) -> String {
    if kvs.set(k, v).is_ok() {
        "OK\n".to_string()
    } else {
        "ERROR \"INTERNAL\"\n".to_string()
    }
}

fn exec_remove(kvs: &mut Kvs, k: &str) -> String {
    if kvs.remove(k).is_ok() {
        "OK\n".to_string()
    } else {
        "ERROR \"INTERNAL\"\n".to_string()
    }
}

fn exec_get(kvs: &Kvs, k: &str) -> String {
    if let Some(v) = kvs.get(k) {
        format!("{}\n", v)
    } else {
        "ERROR \"NOT FOUND\"\n".to_string()
    }
}

fn exec_snap(kvs: &mut Kvs) -> String {
    if kvs.snapshot().is_err() {
        "ERROR \"INTERNAL\"\n".to_string()
    } else {
        "OK\n".to_string()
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
