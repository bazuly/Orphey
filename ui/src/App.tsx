import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import * as api from "./api";
import { BrowserTabs } from "./editor/BrowserTabs";
import { RequestBar } from "./editor/RequestBar";
import { RequestPane } from "./editor/RequestPane";
import { ResponsePane } from "./editor/ResponsePane";
import type { EditorTab, EditorTabName, ResponseTabName } from "./editor/tab";
import type { ProfileKind } from "./editor/LoadBar";
import { NO_AUTH } from "./lib/auth";
import {
  defaultDraft,
  isReplaceableBody,
  methodBodyTemplate,
  normalizeDraft,
  syncDraftForMethod,
} from "./lib/draft";
import { displayName } from "./lib/labels";
import { joinUrl, splitUrl } from "./lib/url";
import { keepWindowInFront, releaseFocus } from "./lib/window";
import { Sidebar } from "./sidebar/Sidebar";
import type { HttpMethod, RequestAuth, RequestDraft, Room, SavedRequest } from "./types";
import { Crumb } from "./workspace/Crumb";

export default function App() {
  const [rooms, setRooms] = useState<Room[]>([]);
  const [requests, setRequests] = useState<SavedRequest[]>([]);
  const [currentRoomId, setCurrentRoomId] = useState("");
  const [openRooms, setOpenRooms] = useState<string[]>([]);
  const [tabs, setTabs] = useState<EditorTab[]>([]);
  const [activeKey, setActiveKey] = useState<string | null>(null);

  const [roomNameDraft, setRoomNameDraft] = useState("");
  const [creatingRoom, setCreatingRoom] = useState(false);
  const [query, setQuery] = useState("");
  const [roomBaseUrl, setRoomBaseUrl] = useState("");

  const [status, setStatus] = useState("");
  const [sending, setSending] = useState(false);
  const sendingRef = useRef(false);
  const [loading, setLoading] = useState(false);
  const [profileKind, setProfileKind] = useState<ProfileKind>("fixed");
  const [concurrency, setConcurrency] = useState(10);
  const [rampStart, setRampStart] = useState(1);
  const [rampSeconds, setRampSeconds] = useState(10);
  const [peakUp, setPeakUp] = useState(5);
  const [peakHold, setPeakHold] = useState(10);
  const [peakDown, setPeakDown] = useState(5);
  const [spikeBase, setSpikeBase] = useState(2);
  const [spikeAt, setSpikeAt] = useState(5);
  const [spikeFor, setSpikeFor] = useState(2);
  const [loadTotal, setLoadTotal] = useState(100);
  const [booting, setBooting] = useState(true);
  const [bootError, setBootError] = useState<string | null>(null);
  const [editorTab, setEditorTab] = useState<EditorTabName>("params");
  const [responseTab, setResponseTab] = useState<ResponseTabName>("body");

  const currentRoom = useMemo(
    () => rooms.find((room) => room.id === currentRoomId),
    [rooms, currentRoomId],
  );
  const roomTabs = tabs.filter((tab) => tab.roomId === currentRoomId);
  const active = roomTabs.find((tab) => tab.key === activeKey) ?? null;

  const updateActive = (patch: (tab: EditorTab) => EditorTab) => {
    if (!active) return;
    const key = active.key;
    setTabs((prev) => prev.map((tab) => (tab.key === key ? patch(tab) : tab)));
  };

  const setDraft = (next: RequestDraft | ((prev: RequestDraft) => RequestDraft)) => {
    updateActive((tab) => ({
      ...tab,
      draft: typeof next === "function" ? next(tab.draft) : next,
    }));
  };

  const loadRequests = useCallback(async (roomId: string) => {
    if (!roomId) {
      setRequests([]);
      return;
    }
    try {
      const list = await api.listRequests(roomId);
      setRequests(list);
    } catch (err) {
      setStatus(String(err));
    }
  }, []);

  const refreshBootstrap = useCallback(async () => {
    const data = await api.bootstrap();
    setRooms(data.rooms);
    setCurrentRoomId(data.current_room_id);
    setRequests(data.requests);
    if (data.error) setStatus(data.error);
    const room = data.rooms.find((item) => item.id === data.current_room_id);
    if (room) {
      setRoomBaseUrl(room.base_url);
      setOpenRooms([room.id]);
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    refreshBootstrap()
      .then(() => {
        if (!cancelled) {
          setBootError(null);
          setBooting(false);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          const message = String(err);
          setBootError(message);
          setStatus(message);
          setBooting(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [refreshBootstrap]);

  const focusRoomTab = (roomId: string) => {
    setActiveKey((key) => {
      const current = tabs.find((tab) => tab.key === key);
      if (current?.roomId === roomId) return key;
      const last = [...tabs].reverse().find((tab) => tab.roomId === roomId);
      return last?.key ?? null;
    });
  };

  const selectRoom = async (room: Room) => {
    if (room.id === currentRoomId) {
      setOpenRooms((prev) =>
        prev.includes(room.id) ? prev.filter((id) => id !== room.id) : [...prev, room.id],
      );
      return;
    }
    setCurrentRoomId(room.id);
    setRoomBaseUrl(room.base_url);
    setOpenRooms((prev) => (prev.includes(room.id) ? prev : [...prev, room.id]));
    focusRoomTab(room.id);
    await loadRequests(room.id);
  };

  const addRoom = async () => {
    const name = roomNameDraft.trim();
    if (!name) return;
    try {
      const room = await api.createRoom(name, "");
      setRooms((prev) => [...prev, room]);
      setRoomNameDraft("");
      setCreatingRoom(false);
      setCurrentRoomId(room.id);
      setRoomBaseUrl("");
      setOpenRooms((prev) => [...prev, room.id]);
      setRequests([]);
      setActiveKey(null);
    } catch (err) {
      setStatus(String(err));
    }
  };

  const removeRoom = async (roomId: string) => {
    try {
      await api.deleteRoom(roomId);
      const next = rooms.filter((room) => room.id !== roomId);
      setRooms(next);
      setTabs((prev) => prev.filter((tab) => tab.roomId !== roomId));
      setOpenRooms((prev) => prev.filter((id) => id !== roomId));
      if (currentRoomId === roomId) {
        const first = next[0];
        if (first) await selectRoom(first);
        else {
          setCurrentRoomId("");
          setRoomBaseUrl("");
          setRequests([]);
          setActiveKey(null);
        }
      }
    } catch (err) {
      setStatus(String(err));
    }
  };

  const saveBaseUrl = async () => {
    if (!currentRoomId) return;
    const base = roomBaseUrl.trim();
    if (currentRoom && currentRoom.base_url === base) return;
    try {
      await api.setRoomBaseUrl(currentRoomId, base);
      setRooms((prev) =>
        prev.map((room) => (room.id === currentRoomId ? { ...room, base_url: base } : room)),
      );
      setRoomBaseUrl(base);
    } catch (err) {
      setStatus(String(err));
    }
  };

  const openRequest = (saved: SavedRequest) => {
    const found = tabs.find((tab) => tab.savedId === saved.id);
    if (found) {
      setTabs((prev) =>
        prev.map((tab) =>
          tab.key === found.key
            ? { ...tab, draft: syncDraftForMethod(normalizeDraft(tab.draft)) }
            : tab,
        ),
      );
      setActiveKey(found.key);
      return;
    }
    const key = crypto.randomUUID();
    setTabs((prev) => [
      ...prev,
      {
        key,
        savedId: saved.id,
        roomId: saved.room_id,
        name: displayName(saved.name, saved.draft),
        draft: syncDraftForMethod(normalizeDraft(saved.draft)),
        auth: NO_AUTH,
        response: saved.response,
        loadReport: null,
        loadProgress: null,
      },
    ]);
    setActiveKey(key);
  };

  const newRequest = () => {
    if (!currentRoomId) return;
    const key = crypto.randomUUID();
    setTabs((prev) => [
      ...prev,
      {
        key,
        savedId: null,
        roomId: currentRoomId,
        name: "",
        draft: defaultDraft(),
        auth: NO_AUTH,
        response: null,
        loadReport: null,
        loadProgress: null,
      },
    ]);
    setActiveKey(key);
    setEditorTab("params");
  };

  const closeTab = (key: string) => {
    setTabs((prev) => {
      const roomOnes = prev.filter((tab) => tab.roomId === currentRoomId);
      const idx = roomOnes.findIndex((tab) => tab.key === key);
      const next = prev.filter((tab) => tab.key !== key);
      if (key === activeKey) {
        const remaining = next.filter((tab) => tab.roomId === currentRoomId);
        const neighbor = remaining[idx - 1] ?? remaining[idx] ?? null;
        setActiveKey(neighbor?.key ?? null);
      }
      return next;
    });
  };

  const removeRequest = async (id: string) => {
    try {
      await api.deleteRequest(id);
      setRequests((prev) => prev.filter((saved) => saved.id !== id));
      setTabs((prev) => {
        const next = prev.filter((tab) => tab.savedId !== id);
        if (active?.savedId === id) {
          const remaining = next.filter((tab) => tab.roomId === currentRoomId);
          setActiveKey(remaining[remaining.length - 1]?.key ?? null);
        }
        return next;
      });
    } catch (err) {
      setStatus(String(err));
    }
  };

  const onMethodChange = (method: HttpMethod) => {
    setDraft((prev) => {
      const next = { ...prev, method };
      if (isReplaceableBody(prev.method, prev.body)) {
        next.body = methodBodyTemplate(method);
      }
      return syncDraftForMethod(next);
    });
  };

  const runLoad = async () => {
    if (!currentRoomId || !active || sending || loading) return;
    const auth = active.auth;
    const max = Math.min(50, Math.max(1, concurrency));
    const start = Math.min(max, Math.max(1, rampStart));
    const seconds = Math.min(60, Math.max(1, rampSeconds));
    const upSeconds = Math.min(60, Math.max(1, peakUp));
    const holdSeconds = Math.min(60, Math.max(0, peakHold));
    const downSeconds = Math.min(60, Math.max(0, peakDown));
    const base = Math.min(max, Math.max(1, spikeBase));
    const atSeconds = Math.min(60, Math.max(0, spikeAt));
    const forSeconds = Math.min(60, Math.max(1, spikeFor));
    const total = Math.min(2000, Math.max(1, loadTotal));
    const profile: api.LoadProfile =
      profileKind === "fixed"
        ? { kind: "fixed", concurrency: max }
        : profileKind === "ramp_up"
          ? { kind: "ramp_up", start, max, ramp_ms: seconds * 1000 }
          : profileKind === "spike"
            ? { kind: "spike", base, spike: max, at_ms: atSeconds * 1000, for_ms: forSeconds * 1000 }
            : {
                kind: "pike",
                start,
                max,
                ramp_up_ms: upSeconds * 1000,
                hold_ms: holdSeconds * 1000,
                ramp_down_ms: downSeconds * 1000,
              };
    setConcurrency(max);
    setRampStart(start);
    setRampSeconds(seconds);
    setPeakUp(upSeconds);
    setPeakHold(holdSeconds);
    setPeakDown(downSeconds);
    setSpikeBase(base);
    setSpikeAt(atSeconds);
    setSpikeFor(forSeconds);
    setLoadTotal(total);
    releaseFocus();
    setLoading(true);
    setStatus("");
    setResponseTab("load");
    const tabKey = active.key;
    const roomBase = roomBaseUrl.trim();
    const blank: api.LoadProgress = { total, sent: 0, ok: 0, failed: 0, inflight: 0 };
    setTabs((prev) =>
      prev.map((tab) => (tab.key === tabKey ? { ...tab, loadProgress: blank } : tab)),
    );
    await new Promise<void>((resolve) => {
      requestAnimationFrame(() => resolve());
    });
    let live = true;
    let unlisten: (() => void) | undefined;
    try {
      unlisten = await listen<api.LoadProgress>("load-progress", (event) => {
        setTabs((prev) => {
          if (!live) return prev;
          return prev.map((tab) =>
            tab.key === tabKey ? { ...tab, loadProgress: event.payload } : tab,
          );
        });
      });
      if (!currentRoom || currentRoom.base_url !== roomBase) {
        await api.setRoomBaseUrl(currentRoomId, roomBase);
        setRooms((prev) =>
          prev.map((room) => (room.id === currentRoomId ? { ...room, base_url: roomBase } : room)),
        );
      }
      const report = await api.runLoad({
        baseUrl: roomBase,
        total,
        profile,
        draft: normalizeDraft(active.draft),
        auth,
      });
      live = false;
      setTabs((prev) =>
        prev.map((tab) =>
          tab.key === tabKey ? { ...tab, loadReport: report, loadProgress: null } : tab,
        ),
      );
    } catch (err) {
      setStatus(String(err));
    } finally {
      live = false;
      unlisten?.();
      setTabs((prev) =>
        prev.map((tab) => (tab.key === tabKey ? { ...tab, loadProgress: null } : tab)),
      );
      setLoading(false);
      keepWindowInFront();
    }
  };

  const send = async () => {
    if (!currentRoomId || !active || sendingRef.current) return;
    releaseFocus();
    sendingRef.current = true;
    setSending(true);
    setStatus("");
    const base = roomBaseUrl.trim();
    const tabKey = active.key;
    const auth = active.auth;
    try {
      if (!currentRoom || currentRoom.base_url !== base) {
        await api.setRoomBaseUrl(currentRoomId, base);
        setRooms((prev) =>
          prev.map((room) => (room.id === currentRoomId ? { ...room, base_url: base } : room)),
        );
      }
      const result = await api.sendRequest({
        roomId: currentRoomId,
        selectedId: active.savedId,
        name: active.name,
        baseUrl: base,
        draft: normalizeDraft(active.draft),
        auth,
      });
      setResponseTab("body");
      setTabs((prev) =>
        prev.map((tab) =>
          tab.key === tabKey
            ? {
                ...tab,
                savedId: result.saved.id,
                name: result.saved.name,
                draft: normalizeDraft(result.saved.draft),
                response: result.snapshot,
              }
            : tab,
        ),
      );
      setRequests((prev) => {
        const exists = prev.some((saved) => saved.id === result.saved.id);
        if (exists) return prev.map((saved) => (saved.id === result.saved.id ? result.saved : saved));
        return [result.saved, ...prev];
      });
    } catch (err) {
      setStatus(String(err));
    } finally {
      sendingRef.current = false;
      setSending(false);
    }
  };

  const draft = normalizeDraft(active?.draft ?? defaultDraft());
  const { path, params } = splitUrl(draft.url);
  const showBase = Boolean(roomBaseUrl.trim()) && !draft.url.includes("://");

  if (booting) {
    return (
      <div className="boot">
        <p>Loading…</p>
      </div>
    );
  }

  if (bootError) {
    return (
      <div className="boot">
        <h2>Could not reach the backend</h2>
        <p>{bootError}</p>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <div className="app-main">
        <Sidebar
          rooms={rooms}
          requests={requests}
          currentRoomId={currentRoomId}
          openRooms={openRooms}
          activeSavedId={active?.savedId ?? null}
          query={query}
          creating={creatingRoom}
          roomName={roomNameDraft}
          onQuery={setQuery}
          onToggleCreate={() => setCreatingRoom((open) => !open)}
          onRoomName={setRoomNameDraft}
          onCreate={() => void addRoom()}
          onCancelCreate={() => {
            setCreatingRoom(false);
            setRoomNameDraft("");
          }}
          onSelectRoom={(room) => void selectRoom(room)}
          onDeleteRoom={(id) => void removeRoom(id)}
          onOpenRequest={openRequest}
          onDeleteRequest={(id) => void removeRequest(id)}
        />

        <section className="workspace">
          <Crumb
            name={currentRoom?.name ?? ""}
            baseUrl={roomBaseUrl}
            disabled={!currentRoomId}
            onBaseUrl={setRoomBaseUrl}
            onCommit={() => void saveBaseUrl()}
          />
          <BrowserTabs
            tabs={roomTabs}
            activeKey={activeKey}
            canAdd={Boolean(currentRoomId)}
            onSelect={setActiveKey}
            onRename={(name) => updateActive((tab) => ({ ...tab, name }))}
            onClose={closeTab}
            onAdd={newRequest}
          />
          <RequestBar
            draft={draft}
            enabled={Boolean(active)}
            showBase={showBase}
            sending={sending}
            loading={loading}
            status={status}
            profileKind={profileKind}
            concurrency={concurrency}
            rampStart={rampStart}
            rampSeconds={rampSeconds}
            peakUp={peakUp}
            peakHold={peakHold}
            peakDown={peakDown}
            spikeBase={spikeBase}
            spikeAt={spikeAt}
            spikeFor={spikeFor}
            loadTotal={loadTotal}
            onMethod={onMethodChange}
            onUrl={(url) => setDraft({ ...draft, url })}
            onSend={() => void send()}
            onRun={() => void runLoad()}
            onStop={() => {
              void api.stopLoad().catch((err) => setStatus(String(err)));
            }}
            onProfileKind={setProfileKind}
            onConcurrency={setConcurrency}
            onRampStart={setRampStart}
            onRampSeconds={setRampSeconds}
            onPeakUp={setPeakUp}
            onPeakHold={setPeakHold}
            onPeakDown={setPeakDown}
            onSpikeBase={setSpikeBase}
            onSpikeAt={setSpikeAt}
            onSpikeFor={setSpikeFor}
            onLoadTotal={setLoadTotal}
          />
          <div className="work-split">
            <RequestPane
              open={Boolean(active)}
              tab={editorTab}
              draft={draft}
              auth={active?.auth ?? NO_AUTH}
              path={path}
              params={params}
              onTab={setEditorTab}
              onDraft={setDraft}
              onParams={(pathValue, nextParams) => setDraft({ ...draft, url: joinUrl(pathValue, nextParams) })}
              onAuth={(auth: RequestAuth) => updateActive((tab) => ({ ...tab, auth }))}
            />
            <ResponsePane
              tab={responseTab}
              response={active?.response ?? null}
              loadReport={active?.loadReport ?? null}
              loadProgress={active?.loadProgress ?? null}
              onTab={setResponseTab}
            />
          </div>
        </section>
      </div>
    </div>
  );
}
