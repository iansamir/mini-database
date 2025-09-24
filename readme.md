## Mini database in Rust with SQL like language

A lightweight key–value store written in Rust.  
Supports basic commands (`SET`, `GET`, `KEYS`, `DEL`) and features  
like write-ahead logging and snapshots for persistence.  
Includes a simple SQL-like query interface for practice.

```
cargo run
```


Project Structure 

``` 
src
├── database.rs
├── db.log
├── db.snapshot
├── main.rs
├── queries.rs
├── query_language.rs
└── snapshot.rs
```
