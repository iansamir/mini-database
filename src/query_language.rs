// query_language.rs
// defines an sql like language to query database

use crate::database::Database; 

pub enum QueryResult {
    Value(Option<String>), 
    List(Vec<String>), 
    Ack, 
    Error(String), 
} 

impl Database {
    pub fn execute(&mut self, query: &str) -> QueryResult {
        let parts: Vec<&str> = query.trim().split_whitespace().collect(); 
        if parts.is_empty() {
            return QueryResult::Error("Empty query".to_string()); 
        } 
        
        match parts[0].to_uppercase().as_str() {
            "SET" if parts.len() == 3 => {
                if let Err(e) = self.set(parts[1], parts[2]) {
                    QueryResult::Error(e.to_string())
                } else {
                    QueryResult::Ack 
                }
            }

            "GET" if parts.len() == 2 => {
                QueryResult::Value(self.get(parts[1]).cloned()) 
            }
            "DEL" if parts.len() == 2 => {
                if let Err(e) = self.delete(parts[1]) {
                   QueryResult::Error(e.to_string())
                } else {
                    QueryResult::Ack
                }
            }
            "KEYS" => {
                QueryResult::List(self.map.keys().cloned().collect()) 
            }
            _ => QueryResult::Error("Unknown or invalid command".to_string()),
        }
    }
} 
