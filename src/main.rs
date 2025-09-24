// main.rs
// tests database and functions

mod database;
mod queries;
mod snapshot; 
mod query_language; 

use std::io::{self, Write}; 
use query_language::QueryResult; 
use database::Database;

fn main() -> std::io::Result<()> {
    let mut db = Database::open_with_snapshot("db.log", "db.snapshot")?; 

    println!("Welcome to MyDB. Type a command, or EXIT to quit.");
    
    loop {
        print!("mydb> "); 
        io::stdout().flush()?; // flush prompt 
        let mut input = String::new(); 
        io::stdin().read_line(&mut input)?; 

        let input = input.trim(); 
        if input.eq_ignore_ascii_case("EXIT") {
            break;
        }

        match db.execute(input) {
            QueryResult::Value(v) => println!("-> {:?}", v),
            QueryResult::List(l) => println!("-> {:?}", l),
            QueryResult::Ack => println!("-> OK"),
            QueryResult::Error(e) => println!("-> ERR: {:?}", e),       
        }
    }

    Ok(())
}
