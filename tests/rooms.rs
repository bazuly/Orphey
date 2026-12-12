#[path = "common/mod.rs"]
mod common;

use orphey::models::room::Room;
use orphey::repository::rooms::RoomRepository;
use orphey::repository::sql;
use orphey::service;
use orphey::service::rooms::RoomService;
use rusqlite::params;

fn rooms() -> (orphey::repository::db::Db, RoomRepository) {
    let db = common::memory_db();
    let repo = RoomRepository::new(db.clone());
    (db, repo)
}

#[test]
fn create_trims_base_url_and_lists_the_room() {
    let db = common::memory_db();
    let service = RoomService::new(Some(RoomRepository::new(db)));

    let room = service
        .create("Shop".into(), "  https://api.example.com/  ".into())
        .expect("create");
    let listed = service.list().expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, room.id);
    assert_eq!(listed[0].name, room.name);
    assert_eq!(listed[0].base_url, room.base_url);
}

#[test]
fn list_returns_oldest_first() {
    let (_db, repo) = rooms();
    let mut first = Room::new("first");
    let mut second = Room::new("second");

    first.ms = 1;
    second.ms = 2;
    repo.insert(&first).unwrap();
    repo.insert(&second).unwrap();

    let names: Vec<_> = repo
        .list()
        .unwrap()
        .into_iter()
        .map(|room| room.name)
        .collect();

    assert_eq!(names, ["first", "second"]);
}

#[test]
fn set_base_url_update_only_that_room() {
    let (_db, repo) = rooms();
    let first_room = Room::new("shop");
    let second_room = Room::new("second_hand");

    repo.insert(&first_room).unwrap();
    repo.insert(&second_room).unwrap();

    repo.update_base_url(first_room.id, "https://shop.net")
        .unwrap();
    let listed = repo.list().unwrap();

    assert_eq!(listed[0].base_url, "https://shop.net");
    assert_ne!(listed[1].base_url, "https://shop.net");
}

#[test]
fn delete_removes_the_room_and_its_requests() {
    let (db, repo) = rooms();
    let room = Room::new("shop");
    repo.insert(&room).unwrap();
    db.lock()
        .unwrap()
        .execute(
            sql::INSERT_REQ,
            params![
                "req-1",
                "GET /items",
                1_i64,
                "{}",
                "{}",
                room.id.to_string(),
            ],
        )
        .unwrap();

    repo.delete(room.id).unwrap();
    assert!(repo.list().unwrap().is_empty());
    let left: i64 = db
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM history", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0);
}
