// main.rs
// tests database and functions

mod database;
mod queries;
mod snapshot; 

use database::Database;

fn main() -> std::io::Result<()> {
    let mut db = Database::open("db.log")?;
    db.set("Karthik", "150")?; 
    db.set("Nomir", "400")?; 
    db.set("Nora", "200")?; 

    println!("All keys = {:?}", db.keys());
    println!("Prefix 'No' = {:?}", db.find_by_prefix("No")); 
    println!("Values containing '5' = {:?}", db.find_value_contains("5")); 

    println!("Before snapshot = {:?}", db.keys()); 
    
    db.snapshot("db.snapshot"); 
    println!("snapshot saved.");  

    Ok(())
}
