use std::sync::{Arc, Mutex};

use orphey::repository::db::Db;
use orphey::repository::sql;
use rusqlite::Connection;

pub fn memory_db() -> Db {
    let conn = Connection::open_in_memory().expect("memory db");
    conn.execute_batch(sql::STORE_CREATE).expect("schema");
    conn.execute_batch(sql::HISTORY_ADD_ROOM).expect("room_id");
    Arc::new(Mutex::new(conn))
}
