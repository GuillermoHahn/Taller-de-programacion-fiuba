use crate::{commands::Command, storage::Kvs};

/// Ejucata el comando real en la KVS e imprime el resultado/error de la operacion
pub fn execute(cmd: Command, kvs: &mut Kvs) {
    match cmd {
        Command::Set(k, Some(v)) => {
            if kvs.set(k, v).is_ok() {
                println!("OK");
            }
        }
        Command::Set(k, None) => {
            if kvs.remove(&k).is_ok() {
                println!("OK");
            }
        }
        Command::Get(k) => match kvs.get(&k) {
            Some(value) => println!("{}", value),
            None => println!("ERROR: NOT FOUND"),
        },
        Command::Length => {
            println!("{}", kvs.length());
        }
        Command::Snapshot => {
            if let Err(e) = kvs.snapshot() {
                eprintln!("Error al crear la snapshot: {}", e);
            } else {
                println!("OK");
            }
        }
        Command::Unknown => println!("ERROR: UNKNOWN COMMAND"),
        Command::MissingArgument => println!("ERROR: MISSING ARGUMENT"),
        Command::ExtraArgument => println!("ERROR: EXTRA ARGUMENT"),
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
