import { tabLabel } from "../lib/labels";
import type { EditorTab } from "./tab";

export function BrowserTabs({
  tabs,
  activeKey,
  canAdd,
  onSelect,
  onRename,
  onClose,
  onAdd,
}: {
  tabs: EditorTab[];
  activeKey: string | null;
  canAdd: boolean;
  onSelect: (key: string) => void;
  onRename: (name: string) => void;
  onClose: (key: string) => void;
  onAdd: () => void;
}) {
  return (
    <div className="browser-tabs">
      {tabs.map((tab) => (
        <div key={tab.key} className={`browser-tab ${tab.key === activeKey ? "active" : ""}`}>
          <div className="tab-main" onClick={() => onSelect(tab.key)}>
            <span className={`method method-${tab.draft.method}`}>{tab.draft.method.toUpperCase()}</span>
            {tab.key === activeKey ? (
              <input
                className="tab-name"
                value={tab.name}
                placeholder="Untitled"
                onChange={(e) => onRename(e.target.value)}
              />
            ) : (
              <span className="name">{tabLabel(tab)}</span>
            )}
          </div>
          <button type="button" className="tab-close" onClick={() => onClose(tab.key)}>
            ×
          </button>
        </div>
      ))}
      <button type="button" className="tab-add" title="New request" disabled={!canAdd} onClick={onAdd}>
        +
      </button>
    </div>
  );
}
