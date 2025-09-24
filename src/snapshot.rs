// snapshot.rs
// takes a snapshot of the database to avoid logging bloat

use crate::database::Database; 
use serde_json; 
use std::fs; 
use std::path::Path; 
use std::io::{BufRead, BufReader}; 
use std::collections::HashMap; 

impl Database {
    pub fn snapshot(&self, path: &str) -> std::io::Result<()> {
        let data = serde_json::to_string(&self.map).unwrap();
        fs::write(path, data)?; 
        Ok(())
    }

    pub fn open_with_snapshot(
        log_path: &str, 
        snapshot_path: &str
    ) -> std::io::Result<Self> {

        // 1. load snapshot
        // 2. open the log 
        // 3. replay the log entries 

        use std::fs::OpenOptions; 

        // load snapshot if it exists 
        let mut map: HashMap<String, String> = if Path::new(snapshot_path).exists() {
            let contents = fs::read_to_string(snapshot_path)?;
            serde_json::from_str(&contents).unwrap_or_default()
        } else {
            Default::default() 
        };
        
        // open the log 
        let log = OpenOptions::new()
            .create(true)
            .append(true) 
            .read(true)
            .open(log_path)?; 

        // replay the log entries 
        let reader = BufReader::new(&log); 
        for line in reader.lines() {
            let line = line?; 
            let parts: Vec<&str> = line.splitn(3, ' ').collect(); 
            match parts.as_slice() {
                ["SET", key, value] => {
                    map.insert(key.to_string(), value.to_string()); 
                }

                ["DEL", key] => {
                    map.remove(*key); 
                }

                _ => {}
            }
        }

        Ok(Database {map, log})
    }
} 
