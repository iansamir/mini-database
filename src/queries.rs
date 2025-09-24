// queries.rs
// search through the database

use crate::database::Database;

impl Database {
    // return all keys currently stored
    pub fn keys(&self) -> Vec<&String> { 
        self.map.keys().collect() 
    } 
    
    // find all key-value pairs where key starts with a prefix 

    pub fn find_by_prefix(&self, prefix: &str) -> Vec<(&String, &String)>{
        self.map
            .iter()
            .filter(|(k, _)| k.starts_with(prefix)) 
            .collect() 
    }

    // Simple contains query over values 
    pub fn find_value_contains(&self, text: &str) -> Vec<(&String, &String)>{
        self.map
            .iter()
            .filter(|(_, v)| v.contains(text))
            .collect() 
    }
 
} 


