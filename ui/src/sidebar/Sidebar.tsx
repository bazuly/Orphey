import { requestLabel } from "../lib/labels";
import type { Room, SavedRequest } from "../types";

export function Sidebar({
  rooms,
  requests,
  currentRoomId,
  openRooms,
  activeSavedId,
  query,
  creating,
  roomName,
  onQuery,
  onToggleCreate,
  onRoomName,
  onCreate,
  onCancelCreate,
  onSelectRoom,
  onDeleteRoom,
  onOpenRequest,
  onDeleteRequest,
}: {
  rooms: Room[];
  requests: SavedRequest[];
  currentRoomId: string;
  openRooms: string[];
  activeSavedId: string | null;
  query: string;
  creating: boolean;
  roomName: string;
  onQuery: (value: string) => void;
  onToggleCreate: () => void;
  onRoomName: (value: string) => void;
  onCreate: () => void;
  onCancelCreate: () => void;
  onSelectRoom: (room: Room) => void;
  onDeleteRoom: (roomId: string) => void;
  onOpenRequest: (saved: SavedRequest) => void;
  onDeleteRequest: (id: string) => void;
}) {
  const needle = query.trim().toLowerCase();
  const visibleRooms = rooms.filter((room) => {
    if (!needle) return true;
    if (room.name.toLowerCase().includes(needle)) return true;
    if (room.id !== currentRoomId) return false;
    return requests.some(
      (saved) =>
        requestLabel(saved).toLowerCase().includes(needle) || saved.draft.method.includes(needle),
    );
  });
  const visibleRequests = requests.filter((saved) => {
    if (!needle) return true;
    const room = rooms.find((item) => item.id === currentRoomId);
    return (
      requestLabel(saved).toLowerCase().includes(needle) ||
      saved.draft.method.includes(needle) ||
      (room?.name.toLowerCase().includes(needle) ?? false)
    );
  });

  return (
    <aside className="sidebar">
      <div className="side-title">
        <span>Collections</span>
        <span className="side-actions">
          <button type="button" className="icon-btn" title="New collection" onClick={onToggleCreate}>
            +
          </button>
        </span>
      </div>
      <input
        className="side-search"
        placeholder="Search"
        value={query}
        onChange={(e) => onQuery(e.target.value)}
      />
      {creating && (
        <input
          className="ghost-input"
          autoFocus
          placeholder="Collection name"
          value={roomName}
          onChange={(e) => onRoomName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") onCreate();
            if (e.key === "Escape") onCancelCreate();
          }}
        />
      )}

      <div className="tree">
        {visibleRooms.map((room) => {
          const open = openRooms.includes(room.id) && room.id === currentRoomId;
          return (
            <div className="collection" key={room.id}>
              <div className={`tree-row ${room.id === currentRoomId ? "active" : ""}`}>
                <button type="button" className="tree-main" onClick={() => onSelectRoom(room)}>
                  <span className="chevron">{open ? "▾" : "▸"}</span>
                  <span className="name">{room.name || "Untitled"}</span>
                </button>
                <button
                  type="button"
                  className="icon-btn danger"
                  title="Delete collection"
                  onClick={() => onDeleteRoom(room.id)}
                >
                  ×
                </button>
              </div>
              {open && (
                <div className="requests">
                  {visibleRequests.map((saved) => (
                    <div
                      key={saved.id}
                      className={`tree-row request ${activeSavedId === saved.id ? "active" : ""}`}
                    >
                      <button type="button" className="tree-main" onClick={() => onOpenRequest(saved)}>
                        <span className={`method method-${saved.draft.method}`}>
                          {saved.draft.method.toUpperCase()}
                        </span>
                        <span className="name">{requestLabel(saved)}</span>
                      </button>
                      <button
                        type="button"
                        className="icon-btn danger"
                        title="Delete request"
                        onClick={() => onDeleteRequest(saved.id)}
                      >
                        ×
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </div>
          );
        })}
        {visibleRooms.length === 0 && <p className="empty">Nothing found</p>}
      </div>
    </aside>
  );
}
