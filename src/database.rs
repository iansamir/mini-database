// database.rs
// simple key value store database in Rust 

use std::collections::HashMap; 
use std::fs::{OpenOptions, File}; 
use std::io::{BufRead, BufReader, Write}; 
use std::path::Path; 

pub struct Database {
    pub(crate) map: HashMap<String, String>, 
    pub(crate) log: File, 
}

impl Database { 
    pub fn open(path: &str) -> std::io::Result<Self> {
        let log_path = Path::new(path); 
        // open log file, create it if it doesn't exist 
        let log = OpenOptions::new() 
            .create(true)
            .append(true) 
            .read(true) 
            .open(log_path)?; 

        let mut db = Database { 
            map: HashMap::new(), 
            log, 
        }; 

        // replay existing log into memory 

        let reader = BufReader::new(&db.log);  
        for line in reader.lines() {
            let line = line?; 
            let parts: Vec<&str> = line.splitn(3, ' ').collect(); 
            match parts.as_slice() {
                ["SET", key, value] => {
                    db.map.insert(key.to_string(), value.to_string()); 
                } 

                ["DEL", key] => {
                    db.map.remove(*key); 

                }
                _ => {} 
            } 

        }  
        Ok(db) 
    }


    pub fn set(&mut self, key: &str, value: &str) -> std::io::Result<()>{
        self.map.insert(key.to_string(), value.to_string());
        writeln!(self.log, "SET {} {}", key, value)?; 
        self.log.flush() 
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key) 
    }

    pub fn delete(&mut self, key: &str) -> std::io::Result<()> {
        self.map.remove(key); 
        writeln!(self.log, "DEL {}", key)?; 
        self.log.flush()
    }

} 


