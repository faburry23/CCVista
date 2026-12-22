import React from "react";
import ReactDOM from "react-dom/client";

import App from "./App";
import { toClipboard } from "./lib/notice";
import { BoardContext, type BoardApi } from "./shell/context";
import { useUi } from "./store/ui";
import { attach } from "./transport/connect";
import { requestHistory } from "./transport/history";
import { windowLabel } from "./lib/window";
import { inApp, openingSubscribe, takeSession } from "./transport/live";
import { WsTransport, takeToken, wsUrl } from "./transport/ws";

const transport = new WsTransport({
  url: wsUrl(),
  token: takeToken(),
  // a browser tab: its project; the app's window: nothing until the strip knows what to
  // follow (note 30). The pin is a setting, not known yet: the strip puts it back
  subscribe: openingSubscribe(),
  // web page panes' webviews left from before (a reload, a lost connection): gone; the
  // panes on the board show theirs again once the connection is open (step 4.3)
  then: inApp()
    ? [
        {
          type: "shell",
          action: "page",
          // this window's page webviews only (owner's note 10)
          args: { id: `${windowLabel()}/all`, op: "close_all" },
        },
      ]
    : [],
});
attach(transport);
transport.connect();

const api: BoardApi = {
  send: (frame) => transport.send(frame),
  copy: toClipboard,
  history: (turn, sub) => requestHistory(transport, turn, sub),
};

// no pane until the saved layout is known (Shell; the owner, 2026-12-03); a window opened
// on a session starts there (note 10)
useUi.setState({ layoutWait: true, startSession: takeSession() });

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <BoardContext.Provider value={api}>
      <App />
    </BoardContext.Provider>
  </React.StrictMode>,
);
