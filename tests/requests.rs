#[path = "common/mod.rs"]
mod common;

use orphey::models::request::{RequestDraft, ResponseSnapshot, SavedRequest};
use orphey::models::room::Room;
use orphey::repository::requests::RequestRepository;
use orphey::service::requests::RequestService;

fn service() -> RequestService {
    let db = common::memory_db();
    let req_service = RequestService::new(Some(RequestRepository::new(db)));
    req_service
}

fn draft(url: &str) -> RequestDraft {
    RequestDraft {
        url: url.into(),
        ..RequestDraft::default()
    }
}

fn snapshot(status: u16) -> ResponseSnapshot {
    ResponseSnapshot {
        status: status,
        headers: vec![],
        body: String::new(),
        elapsed_ms: 1,
    }
}

#[test]
fn create_trims_name_and_lists_the_requests() {
    let service = service();
    let room_id = Room::new("shop").id;
    let second_room = Room::new("shop").id;

    let saved: SavedRequest = service
        .create(
            room_id,
            None,
            "  items  ",
            draft("/items"),
            snapshot(200),
            &[],
        )
        .expect("create");
    let listed: Vec<SavedRequest> = service.list(room_id).expect("room_id");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, saved.id);
    assert_eq!(listed[0].name, "items");
    assert_eq!(listed[0].room_id, room_id);
    assert_eq!(listed[0].draft.url, "/items");
    assert_eq!(listed[0].response.status, 200);
    assert!(service.list(second_room).unwrap().is_empty());
}

#[test]
fn empty_name_uses_the_url() {
    let service = service();
    let room_id = Room::new("shop").id;

    let saved: SavedRequest = service
        .create(room_id, None, "   ", draft("/test_url"), snapshot(200), &[])
        .expect("create");

    assert_eq!(saved.name, "/test_url");
}

#[test]
fn list_returns_newest_first() {
    let repo = RequestRepository::new(common::memory_db());
    let room_id = Room::new("shop").id;
    let old_one = SavedRequest {
        id: Room::new("older").id,
        room_id,
        name: "older".into(),
        draft: draft("/old"),
        response: snapshot(200),
        ms: 1,
    };
    let new_one = SavedRequest {
        id: Room::new("newest").id,
        room_id,
        name: "new_one".into(),
        draft: draft("/new"),
        response: snapshot(200),
        ms: 2,
    };

    repo.insert(&old_one).unwrap();
    repo.insert(&new_one).unwrap();

    let request_names: Vec<_> = repo
        .list(room_id)
        .unwrap()
        .into_iter()
        .map(|request| request.name)
        .collect();

    assert_eq!(request_names, ["new_one", "older"]);
}

#[test]
fn resave_updates_the_same_request() {
    let service = service();
    let room_id = Room::new("shop").id;

    let created = service
        .create(
            room_id,
            None,
            "  items  ",
            draft("/items"),
            snapshot(200),
            &[],
        )
        .expect("create");

    let current = service.list(room_id).unwrap();

    let updated = service
        .create(
            room_id,
            Some(created.id),
            "items renamed",
            draft("/items/1"),
            snapshot(201),
            &current,
        )
        .unwrap();
    let listed = service.list(room_id).unwrap();

    assert_eq!(listed[0].name, updated.name);
    assert_eq!(listed[0].draft.url, updated.draft.url);
}

#[test]
fn blank_name_on_resave_keeps_the_old_name() {
    let service = service();
    let room_id = Room::new("shop").id;
    let created = service
        .create(room_id, None, "items", draft("/items"), snapshot(200), &[])
        .unwrap();
    let current = service.list(room_id).unwrap();

    let updated = service
        .create(
            room_id,
            Some(created.id),
            "   ",
            draft("/next"),
            snapshot(204),
            &current,
        )
        .unwrap();

    assert_eq!(updated.id, created.id);
    assert_eq!(updated.name, "items");
    assert_eq!(updated.draft.url, "/next");
}

#[test]
fn missing_selection_does_not_insert() {
    let service = service();
    let room_id = Room::new("shop").id;
    let missing = Room::new("gone").id;

    let err = service
        .create(
            room_id,
            Some(missing),
            "items",
            draft("/items"),
            snapshot(200),
            &[],
        )
        .unwrap_err();

    assert_eq!(err.to_string(), "Selected data not found");
    assert!(service.list(room_id).unwrap().is_empty());
}

#[test]
fn delete_remove_only_that_request() {
    let service = service();
    let room_id = Room::new("test_room").id;
    let first = service
        .create(room_id, None, "first", draft("/a"), snapshot(200), &[])
        .unwrap();
    let second = service
        .create(room_id, None, "second", draft("/b"), snapshot(200), &[])
        .unwrap();

    service.delete(first.id).unwrap();
    let listed = service.list(room_id).unwrap();

    assert_eq!(listed[0].name, second.name);
    assert_eq!(listed.len(), 1);
}
