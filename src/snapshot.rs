// snapshot.rs
// takes a snapshot of the database to avoid logging bloat

use crate::database::Database; 
use serde_json; 
use std::fs; 
use std::path::Path; 
use std::io::{BufRead, BufReader}; 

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
        let mut map = 

        // open the log 
    }
} 
